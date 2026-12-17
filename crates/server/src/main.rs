use server::{prepare_server, ServerConfig};
use std::error::Error;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::sync::watch;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,tower_http=info")),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = ServerConfig::from_env();
    let (listener, app) = prepare_server(&config).await?;

    // Bounded graceful drain. axum's graceful shutdown waits indefinitely
    // for already-accepted connections to finish, so a client that opens a
    // TCP connection and never sends a complete request (verified locally:
    // >10s hang, exit only after the socket closed) would block SIGTERM
    // exit forever. The watch channel lets main start a drain deadline the
    // moment the signal fires; connections still open after the deadline
    // are aborted and the process exits.
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);
    tokio::spawn(async move {
        shutdown_signal().await;
        let _ = shutdown_tx.send(true);
    });
    let mut graceful_rx = shutdown_rx.clone();
    let mut serve = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async move {
            let _ = graceful_rx.wait_for(|signalled| *signalled).await;
        })
        .await
    });

    tokio::select! {
        result = &mut serve => {
            result??;
        }
        signalled = shutdown_rx.wait_for(|signalled| *signalled) => {
            if signalled.is_ok() {
                match tokio::time::timeout(Duration::from_secs(10), &mut serve).await {
                    Ok(result) => {
                        result??;
                    }
                    Err(_) => {
                        tracing::warn!(
                            "graceful drain timed out after 10s; aborting open connections"
                        );
                        serve.abort();
                        let _ = serve.await;
                    }
                }
            }
        }
    }

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.ok();
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "failed to install SIGTERM handler");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("shutdown signal received");
}
