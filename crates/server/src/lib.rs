//! server 启动逻辑（从 `main` 抽出以便集成测试在进程内起真实服务）。
//!
//! `main` 只负责 tracing 初始化与 graceful shutdown；配置读取、
//! seed_admin、建路由、bind 全部收敛到 [`prepare_server`]，测试可传入
//! 临时 DB 路径与 `127.0.0.1:0` 临时端口，拿到真实 `TcpListener` 后
//! `axum::serve` 起服断言。

use api_server::{create_router, AppState, AuthConfig};
use axum::Router;
use core_engine::{hash_password, CoreEngine};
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
    /// 只读 SQLite 连接池大小（仅影响读接口并发）。默认 4，范围 1..=16。
    pub read_pool_size: usize,
    /// 后台过期 token 清理周期（秒）。默认 900，范围 60..=86400。
    pub token_purge_interval_secs: u64,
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
            read_pool_size: read_pool_size_from_env(),
            token_purge_interval_secs: token_purge_interval_secs_from_env(),
        }
    }
}

/// 建 engine（临时/真实 DB 路径由 `config.database_path` 决定）、幂等 seed、
/// 建路由并 bind `config.bind_addr`，返回可直接配合
/// `into_make_service_with_connect_info::<SocketAddr>()` 的监听器与路由。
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

    // 启动时回收会话语义中已过期的 token，避免数据库长期堆积。
    let purged_tokens = engine.purge_expired_tokens()?;
    if purged_tokens > 0 {
        tracing::info!(purged_tokens, "purged expired sessions");
    }

    // 可选植入 admin：同时设置 SEED_ADMIN_USERNAME + SEED_ADMIN_PASSWORD 时幂等执行。
    // 慢速 PBKDF2 放到 blocking 线程池，避免阻塞异步启动线程；已有用户不重复哈希。
    if let Some((username, password)) = &config.seed_admin {
        let created = if engine.validate_seed_admin(username, password)?.is_some() {
            let password_for_hash = password.clone();
            let password_hash =
                tokio::task::spawn_blocking(move || hash_password(&password_for_hash))
                    .await
                    .map_err(|error| Box::new(error) as Box<dyn Error>)?;
            engine.seed_admin_with_password_hash(username, password, &password_hash)?
        } else {
            false
        };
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
    let mut read_engines = Vec::with_capacity(config.read_pool_size);
    for _ in 0..config.read_pool_size {
        read_engines.push(CoreEngine::new(&config.database_path)?);
    }
    let app = create_router(AppState::with_auth(engine, auth).with_read_engines(read_engines));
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

fn read_pool_size_from_env() -> usize {
    const DEFAULT: usize = 4;
    const MAX: usize = 16;
    match std::env::var("READ_POOL_SIZE") {
        Ok(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return DEFAULT;
            }
            match trimmed.parse::<usize>() {
                Ok(0) => DEFAULT,
                Ok(n) => n.min(MAX),
                Err(_) => DEFAULT,
            }
        }
        Err(_) => DEFAULT,
    }
}

fn token_purge_interval_secs_from_env() -> u64 {
    const DEFAULT: u64 = 15 * 60;
    const MIN: u64 = 60;
    const MAX: u64 = 86_400;
    match std::env::var("TOKEN_PURGE_INTERVAL_SECS") {
        Ok(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return DEFAULT;
            }
            match trimmed.parse::<u64>() {
                Ok(n) => n.clamp(MIN, MAX),
                Err(_) => DEFAULT,
            }
        }
        Err(_) => DEFAULT,
    }
}

#[cfg(test)]
mod tests;
