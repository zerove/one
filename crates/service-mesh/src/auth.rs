//! 登录页与认证状态管理（契约第 10 条）。
//!
//! token 通过 `platform::remember_session` / `recall_session` / `forget_session`
//! 持久化；启动时自动 `me()` 恢复；401 自动登出；`demo` 下用内置
//! `admin` / `admin-demo-pass` 跳过网络。

#[cfg(not(feature = "demo"))]
use api_client::ApiError;
use api_client::HttpApiClient;
use app_shell::LoginScreen;
#[cfg(not(feature = "demo"))]
use app_state::sign_in;
use app_state::Session;
use dioxus::prelude::*;
use dioxus::router::Navigator;
use platform::{forget_session, remember_session, PlatformHandle};
use shared_types::LoginResponse;
#[cfg(feature = "demo")]
use shared_types::{Role, User};
use ui_components::{Field, Notice};

/// 登录页。
#[component]
pub fn Login() -> Element {
    rsx! { LoginForm {} }
}

/// 登录表单。
#[component]
pub fn LoginForm() -> Element {
    let session = use_context::<Signal<Session>>();
    let client = use_context::<Signal<HttpApiClient>>();
    let platform = use_context::<PlatformHandle>();
    let navigator = use_navigator();

    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| Option::<String>::None);
    let mut submitting = use_signal(|| false);

    // demo 模式预填内置管理员 admin / admin-demo-pass。
    #[cfg(feature = "demo")]
    {
        if username.read().is_empty() {
            username.set("admin".to_string());
        }
        if password.read().is_empty() {
            password.set("admin-demo-pass".to_string());
        }
    }

    let notice = error.read().clone();

    rsx! {
        LoginScreen {
            title: "登录".to_string(),
            subtitle: "使用账号登录统一服务网格控制台".to_string(),
            form {
                class: "login-form",
                onsubmit: move |event| {
                    event.prevent_default();
                    if submitting() {
                        return;
                    }
                    submitting.set(true);
                    error.set(None);
                    let username_value = username.read().clone();
                    let password_value = password.read().clone();
                    let mut session = session;
                    let mut client = client;
                    let platform = platform.clone();
                    let navigator = navigator;
                    spawn(async move {
                        let result = do_login(
                            &mut session,
                            &mut client,
                            &platform,
                            &username_value,
                            &password_value,
                        )
                        .await;
                        match result {
                            Ok(()) => {
                                error.set(None);
                                navigator.replace(crate::Route::Services {});
                            }
                            Err(message) => error.set(Some(message)),
                        }
                        submitting.set(false);
                    });
                },
                if let Some(message) = notice {
                    Notice { message: "登录失败".to_string(), detail: message, is_error: true }
                }
                Field {
                    label: "用户名".to_string(),
                    value: username.read().clone(),
                    placeholder: "请输入用户名".to_string(),
                    oninput: move |value: String| username.set(value),
                    input_type: Some("text".to_string()),
                    autocomplete: Some("username".to_string()),
                }
                Field {
                    label: "密码".to_string(),
                    value: password.read().clone(),
                    placeholder: "请输入密码".to_string(),
                    oninput: move |value: String| password.set(value),
                    input_type: Some("password".to_string()),
                    autocomplete: Some("current-password".to_string()),
                }
                div { class: "login-actions",
                    button { class: "btn-primary", r#type: "submit", disabled: submitting(),
                        if submitting() { "登录中…" } else { "登录" }
                    }
                }
            }
        }
    }
}

/// 执行登录。`demo` feature 下使用内置管理员并跳过网络。
#[cfg(feature = "demo")]
async fn do_login(
    session: &mut Signal<Session>,
    client: &mut Signal<HttpApiClient>,
    platform: &PlatformHandle,
    username: &str,
    password: &str,
) -> Result<(), String> {
    // demo：内置 admin / admin-demo-pass，跳过网络。
    if username == "admin" && password == "admin-demo-pass" {
        let token = "demo-admin-token".to_string();
        let user = User {
            id: "demo-admin".into(),
            username: "admin".into(),
            role: Role::Admin,
            created_at: String::new(),
        };
        session.write().sign_in(LoginResponse {
            token: token.clone(),
            user,
            expires_at: String::new(),
        });
        remember_session(platform, &token);
        set_client_token(client, &token);
        Ok(())
    } else {
        Err("demo 模式下请使用 admin / admin-demo-pass".to_string())
    }
}

/// 执行登录（真实网络）。
#[cfg(not(feature = "demo"))]
async fn do_login(
    session: &mut Signal<Session>,
    client: &mut Signal<HttpApiClient>,
    platform: &PlatformHandle,
    username: &str,
    password: &str,
) -> Result<(), String> {
    let snapshot = client.read().clone();
    match sign_in(&snapshot, username, password).await {
        s if s.is_signed_in() => {
            let token = s.token.clone();
            session.write().sign_in(LoginResponse {
                token: token.clone(),
                user: s.user.clone(),
                expires_at: String::new(),
            });
            remember_session(platform, &token);
            set_client_token(client, &token);
            Ok(())
        }
        s => Err(error_message(s.error.as_ref())),
    }
}

/// 把 token 写入 `HttpApiClient`。
fn set_client_token(client: &mut Signal<HttpApiClient>, token: &str) {
    let updated = client.read().clone().with_token(token.to_string());
    *client.write() = updated;
}

/// 清空 `HttpApiClient` 的 token。
fn clear_client_token(client: &mut Signal<HttpApiClient>) {
    let updated = client.read().clone().with_token(String::new());
    *client.write() = updated;
}

#[cfg(not(feature = "demo"))]
fn error_message(error: Option<&ApiError>) -> String {
    match error {
        Some(ApiError::Status { message, .. }) => message.clone(),
        Some(other) => other.to_string(),
        None => "登录失败".to_string(),
    }
}

/// 启动时从 `platform` 恢复 token 并 `me()`。`demo` 跳过网络恢复。
#[cfg(feature = "demo")]
pub async fn restore_session(
    platform: PlatformHandle,
    session: Signal<Session>,
    client: Signal<HttpApiClient>,
    mut restored: Signal<bool>,
) {
    let _ = (platform, session, client);
    restored.set(true);
}

/// 启动时从 `platform` 恢复 token 并 `me()`。
#[cfg(not(feature = "demo"))]
pub async fn restore_session(
    platform: PlatformHandle,
    mut session: Signal<Session>,
    mut client: Signal<HttpApiClient>,
    mut restored: Signal<bool>,
) {
    // 有存储 token 则带上；无 token 也尝试 `me()`（`AUTH_ENABLED=0` 时返回匿名用户）。
    let token = platform::recall_session(&platform).unwrap_or_default();
    let snapshot = client.read().clone().with_token(token.clone());
    *client.write() = snapshot.clone();
    match snapshot.me().await {
        Ok(user) => {
            session.write().sign_in(LoginResponse {
                token: token.clone(),
                user,
                expires_at: String::new(),
            });
        }
        Err(_) => {
            session.write().sign_out();
            clear_client_token(&mut client);
            forget_session(&platform);
        }
    }
    restored.set(true);
}

/// 登出：清理会话、移除持久化 token、撤销服务端 token、回到登录页。
pub fn do_logout(
    session: &mut Signal<Session>,
    client: &mut Signal<HttpApiClient>,
    platform: &PlatformHandle,
    navigator: &Navigator,
) {
    let token = session.read().token.clone();
    session.write().sign_out();
    clear_client_token(client);
    forget_session(platform);
    // 撤销服务端 token（失败不阻塞登出）。
    let snapshot = client.read().clone().with_token(token);
    spawn(async move {
        let _ = snapshot.logout().await;
    });
    navigator.replace(crate::Route::Login {});
}

/// 401 自动登出并回到登录页。`demo` 模式下不处理（离线）。
pub fn force_logout_on_unauthorized() {
    #[cfg(not(feature = "demo"))]
    {
        if let Some(mut session) = try_consume_context::<Signal<Session>>() {
            session.write().sign_out();
        }
        if let Some(mut client) = try_consume_context::<Signal<HttpApiClient>>() {
            clear_client_token(&mut client);
        }
        if let Some(platform) = try_consume_context::<PlatformHandle>() {
            forget_session(&platform);
        }
        dioxus::router::navigator().replace(crate::Route::Login {});
    }
}
