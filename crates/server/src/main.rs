use api_server::{create_router, AppState, AuthConfig};
use core_engine::CoreEngine;
use std::error::Error;
use tokio::net::TcpListener;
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

    let database_path = env_or_default("DATABASE_PATH", "services.db");
    let bind_address = env_or_default("BIND_ADDR", "127.0.0.1:3000");

    let mut engine = CoreEngine::new(&database_path)?;

    // 可选植入 admin：同时设置 SEED_ADMIN_USERNAME + SEED_ADMIN_PASSWORD 时幂等执行。
    if let (Ok(username), Ok(password)) = (
        std::env::var("SEED_ADMIN_USERNAME"),
        std::env::var("SEED_ADMIN_PASSWORD"),
    ) {
        if !username.trim().is_empty() && !password.is_empty() {
            let created = engine.seed_admin(&username, &password)?;
            tracing::info!(created, "seed admin processed");
        }
    }

    // 鉴权：AUTH_ENABLED=0 关闭，否则开启（默认开启）。
    let auth = AuthConfig::default();
    tracing::info!(auth_enabled = auth.enabled, "auth configuration");
    if !auth.enabled {
        tracing::warn!(
            "AUTH_ENABLED=0: authentication disabled - all requests allowed, including user management endpoints without auth; local development only"
        );
    }
    let app = create_router(AppState::with_auth(engine, auth));
    let listener = TcpListener::bind(&bind_address).await?;

    tracing::info!(
        address = %bind_address,
        database = %database_path,
        "service mesh API listening"
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

fn env_or_default(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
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

#[cfg(test)]
mod tests {
    use super::env_or_default;

    #[test]
    fn env_or_default_returns_default_when_unset() {
        let key = "ONE_SERVER_TEST_UNSET_9F3A";
        std::env::remove_var(key);
        assert_eq!(env_or_default(key, "fallback"), "fallback");
        assert_eq!(env_or_default(key, ""), "");
    }

    #[test]
    fn env_or_default_returns_value_when_set() {
        // 每条用例独立 key，避免并行测试间共用同一 env 变量竞态。
        let key = "ONE_SERVER_TEST_SET_9F3A";
        std::env::set_var(key, "127.0.0.1:9999");
        assert_eq!(env_or_default(key, "127.0.0.1:3000"), "127.0.0.1:9999");
        std::env::remove_var(key);
    }

    #[test]
    fn env_or_default_returns_empty_string_when_set_empty() {
        let key = "ONE_SERVER_TEST_EMPTY_9F3A";
        std::env::set_var(key, "");
        // 关键语义：已设置的空串不走 default（unwrap_or_else 只对 Err 生效）。
        assert_eq!(env_or_default(key, "services.db"), "");
        std::env::remove_var(key);
    }
}
