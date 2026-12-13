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
        self.offset
            .checked_div(self.limit)
            .map_or(0, |page| page + 1)
    }

    pub fn page_count(&self) -> u32 {
        if self.total == 0 || self.limit == 0 {
            1
        } else {
            ((self.total + u64::from(self.limit) - 1) / u64::from(self.limit)) as u32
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub user: User,
    pub token: String,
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
            state: SessionState::SignedOut,
            error: None,
        }
    }

    /// 开始登录：进入 `SigningIn`，清空错误。
    pub fn begin(&mut self) {
        self.state = SessionState::SigningIn;
        self.error = None;
    }

    /// 登录成功：写入 token 与用户，进入 `SignedIn`，清空错误。
    pub fn sign_in(&mut self, response: LoginResponse) {
        self.token = response.token;
        self.user = response.user;
        self.state = SessionState::SignedIn;
        self.error = None;
    }

    /// 登出：清空 token 与用户，回到 `SignedOut`，清空错误。
    pub fn sign_out(&mut self) {
        self.token.clear();
        self.user = empty_user();
        self.state = SessionState::SignedOut;
        self.error = None;
    }

    /// 失败：进入 `Failed`，记录错误。
    pub fn fail(&mut self, error: ApiError) {
        self.state = SessionState::Failed;
        self.error = Some(error);
    }

    /// 是否已登录。
    pub fn is_signed_in(&self) -> bool {
        self.state == SessionState::SignedIn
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
mod tests {
    use super::*;

    #[test]
    fn pagination_math_is_clamped() {
        let mut state = ListState::<ServiceItem>::default();
        assert_eq!(state.page_number(), 1);
        assert_eq!(state.page_count(), 1);

        state.apply_page(Page {
            items: Vec::new(),
            total: 0,
            limit: 9,
            offset: 0,
        });
        assert_eq!(state.page_count(), 1);

        state.apply_page(Page {
            items: Vec::new(),
            total: 25,
            limit: 9,
            offset: 0,
        });
        assert_eq!(state.page_number(), 1);
        assert_eq!(state.page_count(), 3);
        assert!(state.has_next());
        assert!(!state.has_previous());

        state.apply_page(Page {
            items: Vec::new(),
            total: 25,
            limit: 9,
            offset: 18,
        });
        assert_eq!(state.page_number(), 3);
        assert!(!state.has_next());
        assert!(state.has_previous());
    }

    #[test]
    fn load_state_transitions_are_explicit() {
        let mut state = ListState::<ServiceItem>::default();
        assert!(state.state.is_idle());

        state.begin(9, 0);
        assert!(state.state.is_loading());

        state.apply_page(Page {
            items: Vec::new(),
            total: 0,
            limit: 9,
            offset: 0,
        });
        assert!(state.state.is_loaded());

        state.fail(ApiError::Transport("offline".into()));
        assert!(state.state.is_failed());
        assert_eq!(state.warning.as_deref(), Some("connection failed: offline"));
    }

    // ---- 认证会话测试 ----

    fn sample_login() -> LoginResponse {
        LoginResponse {
            token: "tok-123".into(),
            user: User {
                id: "u-1".into(),
                username: "alice".into(),
                role: Role::Operator,
                created_at: "2026-01-01T00:00:00.000Z".into(),
            },
            expires_at: "2026-01-01T08:00:00.000Z".into(),
        }
    }

    #[derive(Clone)]
    struct FakeLoginClient {
        ok: bool,
    }

    impl LoginClient for FakeLoginClient {
        fn login(
            &self,
            _username: &str,
            _password: &str,
        ) -> impl Future<Output = Result<LoginResponse, ApiError>> {
            let ok = self.ok;
            async move {
                if ok {
                    Ok(sample_login())
                } else {
                    Err(ApiError::Transport("offline".into()))
                }
            }
        }
    }

    #[test]
    fn session_state_transitions() {
        let mut session = Session::signed_out();
        assert_eq!(session.state, SessionState::SignedOut);
        assert!(!session.is_signed_in());

        // SignedOut -> SigningIn
        session.begin();
        assert_eq!(session.state, SessionState::SigningIn);
        assert!(!session.is_signed_in());

        // SigningIn -> SignedIn
        session.sign_in(sample_login());
        assert_eq!(session.state, SessionState::SignedIn);
        assert!(session.is_signed_in());
        assert_eq!(session.token, "tok-123");
        assert_eq!(session.user.username, "alice");
        assert_eq!(session.user.role, Role::Operator);

        // -> Failed
        session.fail(ApiError::Transport("boom".into()));
        assert_eq!(session.state, SessionState::Failed);
        assert!(!session.is_signed_in());
        assert!(session.error.is_some());

        // Failed -> SignedIn
        session.sign_in(sample_login());
        assert!(session.is_signed_in());
        assert!(session.error.is_none());

        // SignedIn -> SignedOut
        session.sign_out();
        assert_eq!(session.state, SessionState::SignedOut);
        assert!(!session.is_signed_in());
        assert!(session.token.is_empty());
        assert!(session.user.username.is_empty());
        assert!(session.error.is_none());
    }

    #[tokio::test]
    async fn sign_in_with_fake_client_success() {
        let session = sign_in(&FakeLoginClient { ok: true }, "alice", "password123").await;
        assert_eq!(session.state, SessionState::SignedIn);
        assert!(session.is_signed_in());
        assert_eq!(session.token, "tok-123");
        assert!(session.error.is_none());
    }

    #[tokio::test]
    async fn sign_in_with_fake_client_failure() {
        let session = sign_in(&FakeLoginClient { ok: false }, "alice", "bad").await;
        assert_eq!(session.state, SessionState::Failed);
        assert!(!session.is_signed_in());
        assert!(session.error.is_some());
        assert!(session.token.is_empty());
    }

    #[test]
    fn list_state_default_values_are_exact() {
        let state = ListState::<ServiceItem>::default();
        assert!(state.items.is_empty());
        assert_eq!(state.total, 0);
        assert_eq!(state.limit, DEFAULT_PAGE_LIMIT);
        assert_eq!(state.limit, 50);
        assert_eq!(state.offset, 0);
        assert_eq!(state.state, LoadState::Idle);
        assert!(state.warning.is_none());
        assert!(state.error.is_none());
        assert_eq!(LoadState::default(), LoadState::Idle);
        assert!(!state.has_previous());
        assert!(!state.has_next());
    }

    #[test]
    fn list_state_zero_limit_and_apply_page_clears_error() {
        let mut state = ListState::<ServiceItem>::default();
        state.fail(ApiError::Transport("offline".into()));
        assert!(state.state.is_failed());
        assert!(state.error.is_some());
        // apply_page must overwrite paging fields and clear warning/error.
        state.apply_page(Page {
            items: Vec::new(),
            total: 25,
            limit: 0,
            offset: 0,
        });
        assert!(state.state.is_loaded());
        assert!(state.warning.is_none());
        assert!(state.error.is_none());
        // limit == 0 boundary: checked_div yields None -> page 0, count clamped to 1.
        assert_eq!(state.page_number(), 0);
        assert_eq!(state.page_count(), 1);
        assert!(!state.has_previous());
        assert!(state.has_next()); // 0 + 0 < 25
                                   // Mid-page navigation.
        state.apply_page(Page {
            items: Vec::new(),
            total: 25,
            limit: 9,
            offset: 9,
        });
        assert_eq!(state.page_number(), 2);
        assert_eq!(state.page_count(), 3);
        assert!(state.has_previous());
        assert!(state.has_next());
    }

    #[test]
    fn session_default_and_sign_out_restores_placeholder() {
        let session = Session::default();
        assert_eq!(session.state, SessionState::SignedOut);
        assert_eq!(session.state, SessionState::default());
        assert!(!session.is_signed_in());
        assert!(session.token.is_empty());
        assert!(session.user.id.is_empty());
        assert!(session.user.username.is_empty());
        assert_eq!(session.user.role, Role::Viewer);
        assert_eq!(session.user.role, Role::default());
        assert!(session.user.created_at.is_empty());
        assert!(session.error.is_none());

        // begin() after a failure clears the error but only touches state/error.
        let mut session = Session::signed_out();
        session.fail(ApiError::Transport("boom".into()));
        session.begin();
        assert_eq!(session.state, SessionState::SigningIn);
        assert!(session.error.is_none());

        // sign_out() restores exactly the default placeholder.
        session.sign_in(sample_login());
        session.sign_out();
        assert_eq!(session, Session::default());
    }
}
