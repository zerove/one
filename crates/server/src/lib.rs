//! server 启动逻辑（从 `main` 抽出以便集成测试在进程内起真实服务）。
//!
//! `main` 只负责 tracing 初始化与 graceful shutdown；配置读取、
//! seed_admin、建路由、bind 全部收敛到 [`prepare_server`]，测试可传入
//! 临时 DB 路径与 `127.0.0.1:0` 临时端口，拿到真实 `TcpListener` 后
//! `axum::serve` 起服断言。

use api_server::{create_router, AppState, AuthConfig};
use axum::Router;
use core_engine::CoreEngine;
use std::error::Error;
use tokio::net::TcpListener;

/// 启动配置：对应 `main` 原先直读的 env（见 [`ServerConfig::from_env`]）。
#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub database_path: String,
    pub bind_addr: String,
    /// `(username, password)`；两个 env 同时设置且非空时才 seed。
    pub seed_admin: Option<(String, String)>,
    pub auth: AuthConfig,
}

impl ServerConfig {
    /// 与原 `main` 完全一致的 env 读取语义（默认值不回退到空串等细节保留）。
    pub fn from_env() -> Self {
        let seed_admin = match (
            std::env::var("SEED_ADMIN_USERNAME"),
            std::env::var("SEED_ADMIN_PASSWORD"),
        ) {
            (Ok(username), Ok(password)) if !username.trim().is_empty() && !password.is_empty() => {
                Some((username, password))
            }
            _ => None,
        };
        Self {
            database_path: trimmed_env_or_default("DATABASE_PATH", "services.db"),
            bind_addr: trimmed_env_or_default("BIND_ADDR", "127.0.0.1:3000"),
            seed_admin,
            auth: AuthConfig::default(),
        }
    }
}

/// 建 engine（临时/真实 DB 路径由 `config.database_path` 决定）、幂等 seed、
/// 建路由并 bind `config.bind_addr`，返回可直接 `axum::serve` 的监听器与路由。
/// bind 在返回前已完成，调用方 `listener.local_addr()` 即可得真实端口
/// （`bind_addr` 为 `:0` 时即 OS 分配的临时端口）。
pub async fn prepare_server(
    config: &ServerConfig,
) -> Result<(TcpListener, Router), Box<dyn Error>> {
    if config.database_path.trim().is_empty() {
        return Err(Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "DATABASE_PATH must not be empty",
        )));
    }
    if config.bind_addr.trim().is_empty() {
        return Err(Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "BIND_ADDR must not be empty",
        )));
    }
    let mut engine = CoreEngine::new(&config.database_path)?;

    // 可选植入 admin：同时设置 SEED_ADMIN_USERNAME + SEED_ADMIN_PASSWORD 时幂等执行。
    if let Some((username, password)) = &config.seed_admin {
        let created = engine.seed_admin(username, password)?;
        tracing::info!(created, "seed admin processed");
    }

    // 鉴权：AUTH_ENABLED=0 关闭，否则开启（默认开启）。
    let auth = config.auth.clone();
    tracing::info!(auth_enabled = auth.enabled, "auth configuration");
    if !auth.enabled {
        tracing::warn!(
            "AUTH_ENABLED=0: authentication disabled - all requests allowed, including user management endpoints without auth; local development only"
        );
    }
    let app = create_router(AppState::with_auth(engine, auth));
    let listener = TcpListener::bind(&config.bind_addr).await?;

    tracing::info!(
        address = %config.bind_addr,
        database = %config.database_path,
        "service mesh API listening"
    );

    Ok((listener, app))
}

pub fn env_or_default(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn trimmed_env_or_default(key: &str, default: &str) -> String {
    std::env::var(key)
        .map(|value| value.trim().to_string())
        .unwrap_or_else(|_| default.to_string())
}

#[cfg(test)]
mod tests {
    use super::env_or_default;
    use std::sync::{Mutex, MutexGuard};

    // from_env 读固定 env 名（SEED_ADMIN_* / DATABASE_PATH / BIND_ADDR /
    // AUTH_ENABLED），无法像 env_or_default 那样独立 key 避竞态；故用
    // 静态锁串行化本测试内的 from_env 用例，EnvGuard 保存/恢复原值。
    static FROM_ENV_LOCK: Mutex<()> = Mutex::new(());

    fn lock_from_env() -> MutexGuard<'static, ()> {
        FROM_ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner())
    }

    struct EnvGuard {
        vars: Vec<(&'static str, Option<String>)>,
    }

    impl EnvGuard {
        fn new(keys: &[&'static str]) -> Self {
            Self {
                vars: keys.iter().map(|k| (*k, std::env::var(k).ok())).collect(),
            }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            for (key, saved) in &self.vars {
                match saved {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
            }
        }
    }

    const SEED_KEYS: [&str; 4] = [
        "SEED_ADMIN_USERNAME",
        "SEED_ADMIN_PASSWORD",
        "DATABASE_PATH",
        "BIND_ADDR",
    ];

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

    // round21: ServerConfig::from_env 边界。env 为进程全局状态，并行下
    // 涉及的每个 key 只由本测试使用且在断言后清理；AuthConfig::default
    // 读取 AUTH_ENABLED，同样只在本测试内设置/清除。
    #[test]
    fn from_env_seed_admin_requires_both_nonblank() {
        let _lock = lock_from_env();
        let _guard = EnvGuard::new(&SEED_KEYS);
        let u = "SEED_ADMIN_USERNAME";
        let p = "SEED_ADMIN_PASSWORD";
        let orig_u = std::env::var_os(u);
        let orig_p = std::env::var_os(p);
        let cleanup = |orig_u: &Option<std::ffi::OsString>, orig_p: &Option<std::ffi::OsString>| {
            match orig_u {
                Some(v) => std::env::set_var(u, v),
                None => std::env::remove_var(u),
            }
            match orig_p {
                Some(v) => std::env::set_var(p, v),
                None => std::env::remove_var(p),
            }
        };
        // 都缺失 -> None
        std::env::remove_var(u);
        std::env::remove_var(p);
        assert_eq!(super::ServerConfig::from_env().seed_admin, None);
        // 仅用户名 -> None
        std::env::set_var(u, "root");
        assert_eq!(super::ServerConfig::from_env().seed_admin, None);
        // 仅密码 -> None
        std::env::remove_var(u);
        std::env::set_var(p, "pw");
        assert_eq!(super::ServerConfig::from_env().seed_admin, None);
        // 用户名空白（trim 后空）-> None（密码非空也不算）
        std::env::set_var(u, "   ");
        assert_eq!(super::ServerConfig::from_env().seed_admin, None);
        // 密码为空 -> None（源码只判 !password.is_empty()，空格密码视为非空）
        std::env::set_var(u, "root");
        std::env::set_var(p, "");
        assert_eq!(super::ServerConfig::from_env().seed_admin, None);
        // 两者齐全：用户名原样保留（不 trim），空格密码保留 -> Some((" root ", " "))
        std::env::set_var(u, " root ");
        std::env::set_var(p, " ");
        assert_eq!(
            super::ServerConfig::from_env().seed_admin,
            Some((" root ".to_string(), " ".to_string()))
        );
        cleanup(&orig_u, &orig_p);
    }

    #[test]
    fn from_env_defaults_and_explicit_values() {
        let _lock = lock_from_env();
        let _guard = EnvGuard::new(&["DATABASE_PATH", "BIND_ADDR", "AUTH_ENABLED"]);
        let db = "DATABASE_PATH";
        let bind = "BIND_ADDR";
        let auth = "AUTH_ENABLED";
        let orig = (
            std::env::var_os(db),
            std::env::var_os(bind),
            std::env::var_os(auth),
        );
        let restore = |key: &str, v: &Option<std::ffi::OsString>| match v {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        };
        std::env::remove_var(db);
        std::env::remove_var(bind);
        std::env::remove_var(auth);
        let cfg = super::ServerConfig::from_env();
        assert_eq!(cfg.database_path, "services.db");
        assert_eq!(cfg.bind_addr, "127.0.0.1:3000");
        assert!(cfg.auth.enabled, "AUTH_ENABLED 未设置默认开启");
        // 显式值原样透传（含空串不回退默认）
        std::env::set_var(db, "");
        std::env::set_var(bind, "0.0.0.0:0");
        let cfg = super::ServerConfig::from_env();
        assert_eq!(cfg.database_path, "");
        assert_eq!(cfg.bind_addr, "0.0.0.0:0");
        // BIND_ADDR 已设空串同样不回退默认（与 DATABASE_PATH 同语义）。
        std::env::set_var(bind, "");
        assert_eq!(super::ServerConfig::from_env().bind_addr, "");
        // AuthConfig 默认语义：仅恰好 "0" 关闭，其余（含空串/大小写变体）开启
        for (val, enabled) in [
            ("0", false),
            ("00", true),
            ("false", true),
            ("", true),
            (" 0", true),
        ] {
            std::env::set_var(auth, val);
            assert_eq!(
                super::ServerConfig::from_env().auth.enabled,
                enabled,
                "AUTH_ENABLED={val:?}"
            );
        }
        restore(db, &orig.0);
        restore(bind, &orig.1);
        restore(auth, &orig.2);
    }
}
