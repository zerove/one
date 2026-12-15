use api_client::HttpApiClient;
use api_client::{ApiError, PageClient};
use shared_types::{
    LoginResponse, Page, Role, ServiceItem, ServiceTicket, User, DEFAULT_PAGE_LIMIT,
};
use std::future::Future;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadState {
    #[default]
    Idle,
    Loading,
    Loaded,
    Failed,
}

impl LoadState {
    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }
    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading)
    }
    pub fn is_loaded(&self) -> bool {
        matches!(self, Self::Loaded)
    }
    pub fn is_failed(&self) -> bool {
        matches!(self, Self::Failed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListState<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
    pub state: LoadState,
    pub warning: Option<String>,
    pub error: Option<ApiError>,
}

impl<T> Default for ListState<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            total: 0,
            limit: DEFAULT_PAGE_LIMIT,
            offset: 0,
            state: LoadState::Idle,
            warning: None,
            error: None,
        }
    }
}

impl<T> ListState<T> {
    pub fn begin(&mut self, limit: u32, offset: u32) {
        // Clear stale error/warning for the new attempt; items/total are
        // intentionally retained (stale content stays visible while loading).
        self.error = None;
        self.warning = None;
        self.limit = limit;
        self.offset = offset;
        self.state = LoadState::Loading;
    }

    pub fn apply_page(&mut self, page: Page<T>) {
        self.items = page.items;
        self.total = page.total;
        self.limit = page.limit;
        self.offset = page.offset;
        self.state = LoadState::Loaded;
        self.warning = None;
        self.error = None;
    }

    pub fn fail(&mut self, error: ApiError) {
        self.warning = Some(error.to_string());
        self.error = Some(error);
        self.state = LoadState::Failed;
    }

    pub fn page_number(&self) -> u32 {
        if self.limit == 0 {
            return 0;
        }
        let raw = self
            .offset
            .checked_div(self.limit)
            .map_or(0, |page| page.saturating_add(1));
        raw.min(self.page_count())
    }

    pub fn page_count(&self) -> u32 {
        if self.total == 0 || self.limit == 0 {
            1
        } else {
            // div_ceil avoids the (total + limit - 1) overflow at total == u64::MAX;
            // saturate to u32::MAX when the true count exceeds the return type.
            let count = self.total.div_ceil(u64::from(self.limit));
            u32::try_from(count).unwrap_or(u32::MAX)
        }
    }

    pub fn has_previous(&self) -> bool {
        self.offset > 0
    }

    pub fn has_next(&self) -> bool {
        self.total > 0 && u64::from(self.offset) + u64::from(self.limit) < self.total
    }
}

pub async fn load_services<C: PageClient>(
    client: &C,
    limit: u32,
    offset: u32,
) -> ListState<ServiceItem> {
    let mut state = ListState::default();
    state.begin(limit, offset);
    match client.list_services(limit, offset).await {
        Ok(page) => {
            state.apply_page(page);
            state
        }
        Err(error) => {
            state.fail(error);
            state
        }
    }
}

pub async fn load_tickets<C: PageClient>(
    client: &C,
    limit: u32,
    offset: u32,
) -> ListState<ServiceTicket> {
    let mut state = ListState::default();
    state.begin(limit, offset);
    match client.list_tickets(limit, offset).await {
        Ok(page) => {
            state.apply_page(page);
            state
        }
        Err(error) => {
            state.fail(error);
            state
        }
    }
}

// ---- 认证会话（契约第 6 条）----

/// 会话状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SessionState {
    /// 未登录。
    #[default]
    SignedOut,
    /// 正在登录。
    SigningIn,
    /// 已登录。
    SignedIn,
    /// 登录失败。
    Failed,
}

/// 一次登录会话。`SignedOut` 时 `user` 为占位空用户、`token` 为空。
///
/// 过期语义：`expires_at` 为服务器签发的 ISO8601 UTC 过期时刻（空串表示
/// 未知/无过期信息）。本类型不记录时钟、不自动变 `SignedOut`；调用方应在
/// 发请求前用 [`Session::is_signed_in_at`]（传入当前时刻的 ISO8601 字符串）
/// 决定是否需要重新登录，过期后的处置（如转 `SignedOut`）由 UI 层决定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub user: User,
    pub token: String,
    /// token 过期时刻（ISO8601 UTC 字符串，与 `LoginResponse.expires_at`
    /// 同形）；空串=未知/无过期信息。
    pub expires_at: String,
    pub state: SessionState,
    pub error: Option<ApiError>,
}

impl Default for Session {
    fn default() -> Self {
        Self::signed_out()
    }
}

impl Session {
    /// 未登录初始态。
    pub fn signed_out() -> Self {
        Self {
            user: empty_user(),
            token: String::new(),
            expires_at: String::new(),
            state: SessionState::SignedOut,
            error: None,
        }
    }

    /// 开始登录：进入 `SigningIn`，清空错误与旧凭据（与 `is_signed_in() == false` 一致）。
    pub fn begin(&mut self) {
        self.token.clear();
        self.expires_at.clear();
        self.user = empty_user();
        self.state = SessionState::SigningIn;
        self.error = None;
    }

    /// 登录成功：写入 token、用户与过期时刻，进入 `SignedIn`，清空错误。
    pub fn sign_in(&mut self, response: LoginResponse) {
        self.token = response.token;
        self.user = response.user;
        self.expires_at = response.expires_at;
        self.state = SessionState::SignedIn;
        self.error = None;
    }

    /// 登出：清空 token 与用户，回到 `SignedOut`，清空错误。
    pub fn sign_out(&mut self) {
        self.token.clear();
        self.expires_at.clear();
        self.user = empty_user();
        self.state = SessionState::SignedOut;
        self.error = None;
    }

    /// 失败：进入 `Failed`，记录错误，清空凭据（不再保留旧 token/user）。
    pub fn fail(&mut self, error: ApiError) {
        self.token.clear();
        self.expires_at.clear();
        self.user = empty_user();
        self.state = SessionState::Failed;
        self.error = Some(error);
    }

    /// 是否已登录。
    pub fn is_signed_in(&self) -> bool {
        self.state == SessionState::SignedIn
    }

    /// 在 `now_iso` 时刻是否已过期。纯字符串字典序比较：ISO8601 定宽
    /// UTC `Z` 格式下字典序即时间序（与 core-engine 的契约一致）。
    ///
    /// 等值语义：`now_iso == expires_at` 视为已过期（`now_iso >= expires_at`），
    /// 与服务器 `authenticate` 的判定对齐（token 在 `expires_at` 时刻失效，
    /// 服务器以 `expires_at <= now` 拒绝）。
    /// `expires_at` 为空（未知过期）或 `now_iso` 为空串（无时钟信息）时恒为 `false`，
    /// 不误杀。
    pub fn is_expired_at(&self, now_iso: &str) -> bool {
        !self.expires_at.is_empty() && !now_iso.is_empty() && now_iso >= self.expires_at.as_str()
    }

    /// 在 `now_iso` 时刻是否仍有效登录：已登录且未过期。
    /// 不修改会话状态；过期后的处置由调用方决定。
    pub fn is_signed_in_at(&self, now_iso: &str) -> bool {
        self.is_signed_in() && !self.is_expired_at(now_iso)
    }
}

fn empty_user() -> User {
    User {
        id: String::new(),
        username: String::new(),
        role: Role::default(),
        created_at: String::new(),
    }
}

/// 可登录的客户端。`app-state` 自己不实现网络，交给 `api-client`。
pub trait LoginClient: Clone + 'static {
    fn login(
        &self,
        username: &str,
        password: &str,
    ) -> impl Future<Output = Result<LoginResponse, ApiError>>;
}

impl LoginClient for HttpApiClient {
    fn login(
        &self,
        username: &str,
        password: &str,
    ) -> impl Future<Output = Result<LoginResponse, ApiError>> {
        let request = shared_types::LoginRequest {
            username: username.to_string(),
            password: password.to_string(),
        };
        async move { HttpApiClient::login(self, &request).await }
    }
}

/// 用客户端登录，返回一个 `Session`：成功 `SignedIn`，失败 `Failed`。
pub async fn sign_in<C>(client: &C, username: &str, password: &str) -> Session
where
    C: LoginClient,
{
    let mut session = Session::signed_out();
    session.begin();
    match client.login(username, password).await {
        Ok(response) => session.sign_in(response),
        Err(error) => session.fail(error),
    }
    session
}

#[cfg(test)]
mod tests;
