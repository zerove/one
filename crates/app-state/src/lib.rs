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

    // ---- load_services / load_tickets (FakePageClient) ----

    fn sample_service() -> ServiceItem {
        ServiceItem {
            id: "svc-1".into(),
            name: "Auth".into(),
            category: "Security".into(),
            platforms: vec!["web".into()],
            status: shared_types::ServiceStatus::Healthy,
            latency_ms: 12,
            description: "Authentication".into(),
        }
    }

    fn sample_ticket() -> ServiceTicket {
        ServiceTicket {
            ticket_id: "t-1".into(),
            service_id: "svc-1".into(),
            status: shared_types::TicketStatus::Open,
            payload: "{}".into(),
            created_at: "2026-01-01T00:00:00.000Z".into(),
        }
    }

    // Clone wraps shared state so tests can inspect recorded calls after &client use.
    #[derive(Clone)]
    struct FakePageClient {
        services: Result<Page<ServiceItem>, ApiError>,
        tickets: Result<Page<ServiceTicket>, ApiError>,
        calls: std::sync::Arc<std::sync::Mutex<Vec<(u32, u32)>>>,
    }
    impl FakePageClient {
        fn ok_services() -> Self {
            Self {
                services: Ok(Page {
                    items: vec![sample_service()],
                    total: 10,
                    limit: 9,
                    offset: 18,
                }),
                tickets: Err(ApiError::Transport("not used".into())),
                calls: Default::default(),
            }
        }
        fn ok_tickets() -> Self {
            Self {
                services: Err(ApiError::Transport("not used".into())),
                tickets: Ok(Page {
                    items: vec![sample_ticket()],
                    total: 1,
                    limit: 9,
                    offset: 0,
                }),
                calls: Default::default(),
            }
        }
        fn failing() -> Self {
            Self {
                services: Err(ApiError::Status {
                    status: 503,
                    code: Some("UNAVAILABLE".into()),
                    message: "down".into(),
                }),
                tickets: Err(ApiError::Decode("bad json".into())),
                calls: Default::default(),
            }
        }
        fn recorded(&self) -> Vec<(u32, u32)> {
            self.calls.lock().unwrap().clone()
        }
    }
    impl PageClient for FakePageClient {
        fn list_services(
            &self,
            limit: u32,
            offset: u32,
        ) -> impl Future<Output = Result<Page<ServiceItem>, ApiError>> {
            self.calls.lock().unwrap().push((limit, offset));
            let r = self.services.clone();
            async move { r }
        }
        fn list_tickets(
            &self,
            limit: u32,
            offset: u32,
        ) -> impl Future<Output = Result<Page<ServiceTicket>, ApiError>> {
            self.calls.lock().unwrap().push((limit, offset));
            let r = self.tickets.clone();
            async move { r }
        }
    }

    #[tokio::test]
    async fn load_services_success_applies_page() {
        let client = FakePageClient::ok_services();
        // Request paging (9,0) vs page reporting (9,18): apply_page wins.
        let state = load_services(&client, 9, 0).await;
        assert_eq!(client.recorded(), vec![(9, 0)]);
        assert_eq!(state.state, LoadState::Loaded);
        assert_eq!(state.items, vec![sample_service()]);
        assert_eq!(state.total, 10);
        assert_eq!(state.limit, 9);
        assert_eq!(state.offset, 18);
        assert!(state.error.is_none() && state.warning.is_none());
        // offset=18 -> raw page 3, but total=10/limit=9 -> page_count 2, so clamped to 2.
        assert_eq!(state.page_number(), 2);
        assert_eq!(state.page_count(), 2);
        assert!(state.has_previous() && !state.has_next());
    }

    #[tokio::test]
    async fn load_tickets_success_applies_page() {
        let client = FakePageClient::ok_tickets();
        let state = load_tickets(&client, 9, 0).await;
        assert_eq!(client.recorded(), vec![(9, 0)]);
        assert_eq!(state.state, LoadState::Loaded);
        assert_eq!(state.items, vec![sample_ticket()]);
        assert_eq!((state.total, state.limit, state.offset), (1, 9, 0));
        assert!(state.error.is_none() && state.warning.is_none());
        assert_eq!(state.page_number(), 1);
        assert_eq!(state.page_count(), 1);
        assert!(!state.has_previous() && !state.has_next());
    }

    #[tokio::test]
    async fn load_services_failure_marks_failed() {
        let client = FakePageClient::failing();
        let state = load_services(&client, 9, 0).await;
        assert_eq!(state.state, LoadState::Failed);
        assert_eq!(
            state.error,
            Some(ApiError::Status {
                status: 503,
                code: Some("UNAVAILABLE".into()),
                message: "down".into()
            })
        );
        assert_eq!(
            state.warning.as_deref(),
            Some("server returned HTTP 503 (Some(\"UNAVAILABLE\")): down")
        );
        // fail() retains begin() paging, total stays default 0, items empty.
        assert!(state.items.is_empty());
        assert_eq!((state.total, state.limit, state.offset), (0, 9, 0));
    }

    #[tokio::test]
    async fn load_tickets_failure_marks_failed() {
        let client = FakePageClient::failing();
        let state = load_tickets(&client, 5, 10).await;
        assert_eq!(client.recorded(), vec![(5, 10)]);
        assert_eq!(state.state, LoadState::Failed);
        assert_eq!(state.error, Some(ApiError::Decode("bad json".into())));
        assert_eq!(state.warning.as_deref(), Some("invalid response: bad json"));
        assert!(state.items.is_empty());
        assert_eq!((state.total, state.limit, state.offset), (0, 5, 10));
        // total=0 -> page_count=1, so page_number clamped to 1 (was unclamped 3 on failed state).
        assert_eq!(state.page_number(), 1);
    }

    #[test]
    fn list_state_exact_division_last_page_has_no_next() {
        let mut s = ListState::<ServiceItem>::default();
        s.apply_page(Page {
            items: vec![],
            total: 18,
            limit: 9,
            offset: 9,
        });
        assert_eq!(s.page_count(), 2);
        assert_eq!(s.page_number(), 2);
        assert!(!s.has_next()); // 9+9 == 18 -> false
        assert!(s.has_previous());
        s.apply_page(Page {
            items: vec![],
            total: 18,
            limit: 9,
            offset: 0,
        });
        assert!(s.has_next());
        assert!(!s.has_previous());
    }

    #[test]
    fn list_state_offset_beyond_total_clamped() {
        let mut s = ListState::<ServiceItem>::default();
        s.apply_page(Page {
            items: vec![],
            total: 5,
            limit: 9,
            offset: 99,
        });
        assert_eq!(s.page_number(), 1); // raw 99/9+1=12, clamped to page_count=1
        assert_eq!(s.page_count(), 1);
        assert!(s.has_previous());
        assert!(!s.has_next());
        // Non-multiple offset truncates.
        s.apply_page(Page {
            items: vec![],
            total: 100,
            limit: 9,
            offset: 10,
        });
        assert_eq!(s.page_number(), 2);
    }

    #[test]
    fn list_state_apply_page_replaces_items_and_begin_keeps_data() {
        let mut s = ListState::<ServiceItem>::default();
        s.apply_page(Page {
            items: vec![sample_service(), sample_service()],
            total: 20,
            limit: 9,
            offset: 0,
        });
        assert_eq!(s.items.len(), 2);
        s.begin(9, 9);
        // begin() sets limit/offset/state and clears error/warning; items/total kept.
        assert_eq!(s.state, LoadState::Loading);
        assert_eq!(s.items.len(), 2);
        assert_eq!(s.total, 20);
        // apply_page replaces, not appends.
        s.apply_page(Page {
            items: vec![sample_service()],
            total: 20,
            limit: 9,
            offset: 9,
        });
        assert_eq!(s.items.len(), 1);
        assert_eq!(s.offset, 9);
        // fail then begin: error/warning cleared, items/total still retained.
        s.fail(ApiError::Transport("offline".into()));
        s.begin(9, 0);
        assert_eq!(s.state, LoadState::Loading);
        assert_eq!(s.error, None);
        assert_eq!(s.warning, None);
        assert_eq!(s.items.len(), 1);
        assert_eq!(s.total, 20);
    }

    #[test]
    fn session_begin_after_sign_in_clears_token_and_user() {
        let mut s = Session::signed_out();
        s.sign_in(sample_login());
        s.begin();
        assert_eq!(s.state, SessionState::SigningIn);
        assert!(!s.is_signed_in());
        // begin() clears token/user (empty placeholder) consistent with !is_signed_in().
        assert!(s.token.is_empty());
        assert!(s.user.id.is_empty() && s.user.username.is_empty());
        assert_eq!(s.user.role, Role::default());
        assert!(s.error.is_none());
    }

    // Regression: page_count() at total == u64::MAX must not overflow-panic;
    // result saturates (u64::MAX.div_ceil(50) exceeds u32::MAX).
    #[test]
    fn page_count_extreme_total_saturates_without_panic() {
        let mut s = ListState::<ServiceItem>::default();
        s.apply_page(Page {
            items: vec![],
            total: u64::MAX,
            limit: 50,
            offset: 0,
        });
        assert_eq!(s.page_count(), u32::MAX);
        assert_eq!(s.page_number(), 1);
        // A total whose true count fits u32 stays exact even near the top.
        s.apply_page(Page {
            items: vec![],
            total: 42_949_672_950, // 10 * u32::MAX
            limit: 10,
            offset: 0,
        });
        assert_eq!(s.page_count(), u32::MAX);
    }

    #[test]
    fn page_number_extreme_offset_saturates_and_clamps_without_panic() {
        let mut s = ListState::<ServiceItem>::default();
        // offset=u32::MAX, limit=1, total=1: raw page saturates, clamped to page_count=1.
        s.apply_page(Page {
            items: vec![],
            total: 1,
            limit: 1,
            offset: u32::MAX,
        });
        assert_eq!(s.page_number(), 1);
        assert_eq!(s.page_count(), 1);
        // Huge total: page_count saturates to u32::MAX and page_number clamps to it.
        s.apply_page(Page {
            items: vec![],
            total: u64::MAX,
            limit: 1,
            offset: u32::MAX,
        });
        assert_eq!(s.page_count(), u32::MAX);
        assert_eq!(s.page_number(), u32::MAX);
    }

    #[test]
    fn list_state_begin_clears_error_and_warning_but_keeps_items_and_total() {
        let mut s = ListState::<ServiceItem>::default();
        s.apply_page(Page {
            items: vec![sample_service()],
            total: 20,
            limit: 9,
            offset: 0,
        });
        s.fail(ApiError::Transport("offline".into()));
        assert!(s.error.is_some() && s.warning.is_some());
        s.begin(9, 9);
        assert_eq!(s.state, LoadState::Loading);
        assert_eq!(s.error, None);
        assert_eq!(s.warning, None);
        // items/total intentionally retained while loading (existing semantics).
        assert_eq!(s.items, vec![sample_service()]);
        assert_eq!(s.total, 20);
        assert_eq!((s.limit, s.offset), (9, 9));
    }

    #[test]
    fn session_fail_clears_token_and_user() {
        let mut s = Session::signed_out();
        s.sign_in(sample_login());
        s.fail(ApiError::Transport("boom".into()));
        assert_eq!(s.state, SessionState::Failed);
        assert!(s.token.is_empty());
        assert!(s.user.id.is_empty() && s.user.username.is_empty());
        assert_eq!(s.user.role, Role::default());
        assert!(!s.is_signed_in());
        assert!(s.error.is_some());
        // sign_out from Failed still returns to the default placeholder.
        s.sign_out();
        assert_eq!(s, Session::default());
    }

    #[tokio::test]
    async fn load_services_and_tickets_request_params_pass_through() {
        // 假客户端记录请求参数应已由成功用例间接证明 total/items 映射；
        // 此条补 tickets 失败时 begin 的 limit/offset 保留在 state 上。
        let state = load_tickets(&FakePageClient::failing(), 7, 14).await;
        assert_eq!(state.state, LoadState::Failed);
        assert_eq!(state.limit, 7);
        assert_eq!(state.offset, 14);
        assert!(state.items.is_empty());
        assert_eq!(state.total, 0);
        // total=0 -> page_count=1, so page_number clamped from raw 3 to 1.
        assert_eq!(state.page_number(), 1); // 14/7+1, clamped
        let state2 = load_services(&FakePageClient::failing(), 0, 0).await;
        assert_eq!(state2.page_number(), 0);
        assert_eq!(state2.page_count(), 1);
    }

    // ---- Round 26: 未覆盖不变量组合精确锁定 ----

    fn assert_empty_user(user: &User) {
        assert_eq!(*user, Session::default().user);
        assert!(user.id.is_empty());
        assert!(user.username.is_empty());
        assert_eq!(user.role, Role::default());
        assert!(user.created_at.is_empty());
    }

    fn sample_login_bob() -> LoginResponse {
        LoginResponse {
            token: "tok-456".into(),
            user: User {
                id: "u-2".into(),
                username: "bob".into(),
                role: Role::Viewer,
                created_at: "2026-02-02T00:00:00.000Z".into(),
            },
            expires_at: "2026-02-02T08:00:00.000Z".into(),
        }
    }

    fn page(total: u64, limit: u32, offset: u32) -> Page<ServiceItem> {
        Page {
            items: Vec::new(),
            total,
            limit,
            offset,
        }
    }

    #[test]
    fn load_state_predicates_are_exclusive_matrix() {
        // Each LoadState satisfies exactly its own predicate and no other.
        let cases = [
            (LoadState::Idle, true, false, false, false),
            (LoadState::Loading, false, true, false, false),
            (LoadState::Loaded, false, false, true, false),
            (LoadState::Failed, false, false, false, true),
        ];
        for (state, idle, loading, loaded, failed) in cases {
            assert_eq!(state.is_idle(), idle);
            assert_eq!(state.is_loading(), loading);
            assert_eq!(state.is_loaded(), loaded);
            assert_eq!(state.is_failed(), failed);
        }
        assert_eq!(LoadState::default(), LoadState::Idle);
    }

    #[test]
    fn list_state_limit_one_boundaries_exact() {
        let mut s = ListState::<ServiceItem>::default();
        s.apply_page(page(1, 1, 0));
        assert_eq!((s.page_number(), s.page_count()), (1, 1));
        assert!(!s.has_previous());
        assert!(!s.has_next()); // 0+1 == total
        s.apply_page(page(2, 1, 0));
        assert_eq!((s.page_number(), s.page_count()), (1, 2));
        assert!(s.has_next()); // 0+1 < 2
        s.apply_page(page(2, 1, 1));
        assert_eq!((s.page_number(), s.page_count()), (2, 2));
        assert!(s.has_previous());
        assert!(!s.has_next()); // 1+1 == 2
                                // offset==total with limit=1: raw=2+1=3 clamped to count=2.
        s.apply_page(page(2, 1, 2));
        assert_eq!(s.page_number(), 2);
        assert!(!s.has_next());
    }

    #[test]
    fn list_state_limit_zero_with_offset_exact() {
        let mut s = ListState::<ServiceItem>::default();
        s.apply_page(page(25, 0, 5));
        assert_eq!(s.page_number(), 0);
        assert_eq!(s.page_count(), 1);
        assert!(s.has_previous()); // offset>0 regardless of limit
        assert!(s.has_next()); // 5+0 < 25
        s.apply_page(page(25, 0, 25));
        assert_eq!(s.page_number(), 0);
        assert!(!s.has_next()); // 25+0 == total
        assert!(s.has_previous());
        // total==0 guard dominates even when offset+limit < hypothetical total.
        s.apply_page(page(0, 0, 0));
        assert!(!s.has_next() && !s.has_previous());
        s.apply_page(page(0, 9, 10));
        assert_eq!((s.page_number(), s.page_count()), (1, 1));
        assert!(s.has_previous());
        assert!(!s.has_next());
    }

    #[test]
    fn list_state_non_multiple_offset_and_offset_eq_total_exact() {
        let mut s = ListState::<ServiceItem>::default();
        // offset=10, limit=9, total=100: truncating division -> page 2 of 12.
        s.apply_page(page(100, 9, 10));
        assert_eq!((s.page_number(), s.page_count()), (2, 12));
        assert!(s.has_previous() && s.has_next()); // 10+9 < 100
                                                   // offset=17 still page 2; offset=18 exactly page 3.
        s.apply_page(page(100, 9, 17));
        assert_eq!(s.page_number(), 2);
        s.apply_page(page(100, 9, 18));
        assert_eq!(s.page_number(), 3);
        // offset == total == 20: raw 20/9+1=3, count=ceil(20/9)=3.
        s.apply_page(page(20, 9, 20));
        assert_eq!((s.page_number(), s.page_count()), (3, 3));
        assert!(!s.has_next()); // 20+9 > 20
        assert!(s.has_previous());
        // offset=19 (inside last page) also page 3, still no next (19+9>20).
        s.apply_page(page(20, 9, 19));
        assert_eq!(s.page_number(), 3);
        assert!(!s.has_next());
        // offset=11: 11+9==20 -> no next, page_number 11/9+1=2.
        s.apply_page(page(20, 9, 11));
        assert_eq!(s.page_number(), 2);
        assert!(!s.has_next());
    }

    #[test]
    fn list_state_u32_max_combinations_do_not_overflow() {
        let mut s = ListState::<ServiceItem>::default();
        // limit=offset=u32::MAX, total=u64::MAX: count=(2^64-1)/(2^32-1)=4294967297 -> saturates.
        s.apply_page(page(u64::MAX, u32::MAX, u32::MAX));
        assert_eq!(s.page_count(), u32::MAX);
        assert_eq!(s.page_number(), 2); // MAX/MAX+1, clamped to saturated count
        assert!(s.has_previous());
        assert!(s.has_next()); // u64 sum 8589934590 < u64::MAX (u32 sum would overflow)
                               // limit=u32::MAX, offset=0, total=u64::MAX.
        s.apply_page(page(u64::MAX, u32::MAX, 0));
        assert_eq!(s.page_count(), u32::MAX);
        assert_eq!(s.page_number(), 1);
        assert!(!s.has_previous());
        assert!(s.has_next());
        // Exact fit: total=u32::MAX as u64, limit=1 -> count==u32::MAX exactly, not beyond.
        s.apply_page(page(u64::from(u32::MAX), 1, 0));
        assert_eq!(s.page_count(), u32::MAX);
        assert_eq!(s.page_number(), 1);
        assert!(s.has_next());
        // total=u32::MAX+1, limit=1, offset=u32::MAX: count saturates, raw saturates,
        // and offset+limit as u64 == total exactly -> no next.
        s.apply_page(page(u64::from(u32::MAX) + 1, 1, u32::MAX));
        assert_eq!(s.page_count(), u32::MAX);
        assert_eq!(s.page_number(), u32::MAX);
        assert!(s.has_previous());
        assert!(!s.has_next());
        // Huge limit/offset but tiny total: clamped to the single page.
        s.apply_page(page(10, u32::MAX, u32::MAX));
        assert_eq!((s.page_number(), s.page_count()), (1, 1));
        assert!(!s.has_next());
    }

    #[test]
    fn list_state_begin_apply_begin_field_by_field() {
        let mut s = ListState::<ServiceItem>::default();
        s.begin(9, 0);
        assert_eq!(s.state, LoadState::Loading);
        assert!(s.items.is_empty());
        assert_eq!((s.total, s.limit, s.offset), (0, 9, 0));
        assert!(s.warning.is_none() && s.error.is_none());
        s.apply_page(Page {
            items: vec![sample_service(), sample_service()],
            total: 100,
            limit: 9,
            offset: 0,
        });
        assert_eq!(s.state, LoadState::Loaded);
        assert_eq!(s.items.len(), 2);
        assert_eq!((s.total, s.limit, s.offset), (100, 9, 0));
        assert!(s.has_next());
        // Second begin: items/total retained verbatim, limit/offset/state replaced.
        s.begin(5, 10);
        assert_eq!(s.state, LoadState::Loading);
        assert_eq!(s.items, vec![sample_service(), sample_service()]);
        assert_eq!((s.total, s.limit, s.offset), (100, 5, 10));
        assert!(s.warning.is_none() && s.error.is_none());
        // fail after begin: paging/items/total retained, error+warning set exactly.
        s.fail(ApiError::Transport("offline".into()));
        assert_eq!(s.state, LoadState::Failed);
        assert_eq!(s.error, Some(ApiError::Transport("offline".into())));
        assert_eq!(s.warning.as_deref(), Some("connection failed: offline"));
        assert_eq!(s.items.len(), 2);
        assert_eq!((s.total, s.limit, s.offset), (100, 5, 10));
        // Second fail replaces error/warning, still does not touch data/paging.
        s.fail(ApiError::Decode("bad json".into()));
        assert_eq!(s.error, Some(ApiError::Decode("bad json".into())));
        assert_eq!(s.warning.as_deref(), Some("invalid response: bad json"));
        assert_eq!((s.total, s.limit, s.offset), (100, 5, 10));
        // begin after fail clears error/warning only (plus limit/offset/state).
        s.begin(0, 7);
        assert_eq!(s.state, LoadState::Loading);
        assert!(s.error.is_none() && s.warning.is_none());
        assert_eq!(s.items.len(), 2);
        assert_eq!((s.total, s.limit, s.offset), (100, 0, 7));
        assert_eq!(s.page_number(), 0);
        assert!(s.has_previous() && s.has_next()); // 7+0 < 100
    }

    #[test]
    fn list_state_double_begin_and_apply_total_change() {
        let mut s = ListState::<ServiceItem>::default();
        // Double begin without apply: only the last limit/offset survives.
        s.begin(9, 0);
        s.begin(5, 10);
        assert_eq!(s.state, LoadState::Loading);
        assert_eq!((s.limit, s.offset, s.total), (5, 10, 0));
        assert!(s.items.is_empty());
        s.apply_page(page(100, 9, 0));
        assert!(s.has_next());
        // total shrinks via apply_page: pagination derives from the new total.
        s.apply_page(page(9, 9, 0));
        assert_eq!((s.page_number(), s.page_count()), (1, 1));
        assert!(!s.has_next()); // 0+9 == 9
                                // total grows again; items replaced (empty page), error/warning stay None.
        s.fail(ApiError::Transport("x".into()));
        s.apply_page(Page {
            items: vec![sample_service()],
            total: 1000,
            limit: 9,
            offset: 990,
        });
        assert_eq!(s.state, LoadState::Loaded);
        assert!(s.error.is_none() && s.warning.is_none());
        assert_eq!(s.items, vec![sample_service()]);
        assert_eq!(s.page_number(), 111); // 990/9+1, count=ceil(1000/9)=112
        assert_eq!(s.page_count(), 112);
        assert!(s.has_next()); // 990+9=999 < 1000
                               // One row later the window crosses total: no next, still page 112.
        s.apply_page(page(1000, 9, 999));
        assert_eq!((s.page_number(), s.page_count()), (112, 112));
        assert!(!s.has_next()); // 999+9 > 1000
        assert!(s.has_previous());
    }

    #[test]
    fn session_full_lifecycle_field_by_field() {
        let mut s = Session::signed_out();
        // signed_out: exact placeholder.
        assert_eq!(s.state, SessionState::SignedOut);
        assert!(s.token.is_empty());
        assert_empty_user(&s.user);
        assert!(s.error.is_none());
        assert!(!s.is_signed_in());
        // begin from SignedOut.
        s.begin();
        assert_eq!(s.state, SessionState::SigningIn);
        assert!(s.token.is_empty());
        assert_empty_user(&s.user);
        assert!(s.error.is_none());
        // sign_in: exact token/user, error cleared.
        s.sign_in(sample_login());
        assert_eq!(s.state, SessionState::SignedIn);
        assert_eq!(s.token, "tok-123");
        assert_eq!(s.user, sample_login().user);
        assert!(s.error.is_none() && s.is_signed_in());
        // begin from SignedIn clears credentials.
        s.begin();
        assert_eq!(s.state, SessionState::SigningIn);
        assert!(s.token.is_empty());
        assert_empty_user(&s.user);
        assert!(s.error.is_none());
        // fail from SigningIn: exact error stored, credentials stay empty.
        s.fail(ApiError::Status {
            status: 401,
            code: Some("UNAUTHORIZED".into()),
            message: "bad credentials".into(),
        });
        assert_eq!(s.state, SessionState::Failed);
        assert!(s.token.is_empty());
        assert_empty_user(&s.user);
        assert_eq!(
            s.error,
            Some(ApiError::Status {
                status: 401,
                code: Some("UNAUTHORIZED".into()),
                message: "bad credentials".into()
            })
        );
        assert!(!s.is_signed_in());
        // sign_in from Failed with a different user replaces everything.
        s.sign_in(sample_login_bob());
        assert_eq!(s.state, SessionState::SignedIn);
        assert_eq!(s.token, "tok-456");
        assert_eq!(s.user, sample_login_bob().user);
        assert!(s.error.is_none());
        // sign_out: back to exact default placeholder.
        s.sign_out();
        assert_eq!(s, Session::default());
        assert_eq!(s.state, SessionState::SignedOut);
    }

    #[test]
    fn session_relogin_and_idempotent_transitions() {
        let mut s = Session::signed_out();
        // sign_out from SignedOut is idempotent.
        s.sign_out();
        assert_eq!(s, Session::default());
        // fail from SignedOut.
        s.fail(ApiError::Transport("boom".into()));
        assert_eq!(s.state, SessionState::Failed);
        assert_eq!(s.error, Some(ApiError::Transport("boom".into())));
        assert_empty_user(&s.user);
        // double begin from Failed keeps SigningIn + cleared error.
        s.begin();
        s.begin();
        assert_eq!(s.state, SessionState::SigningIn);
        assert!(s.error.is_none() && s.token.is_empty());
        // sign_out from SigningIn.
        s.sign_out();
        assert_eq!(s, Session::default());
        // Direct re-login from SignedIn (no begin) replaces token/user.
        s.sign_in(sample_login());
        s.sign_in(sample_login_bob());
        assert_eq!(s.token, "tok-456");
        assert_eq!(s.user.username, "bob");
        assert_eq!(s.user.role, Role::Viewer);
        assert!(s.is_signed_in());
        // fail from SignedIn clears the new credentials too.
        s.fail(ApiError::Decode("bad json".into()));
        assert_eq!(s.state, SessionState::Failed);
        assert!(s.token.is_empty());
        assert_empty_user(&s.user);
        assert_eq!(s.error, Some(ApiError::Decode("bad json".into())));
    }

    #[test]
    fn session_is_signed_in_only_in_signed_in_state() {
        let mut s = Session::signed_out();
        assert!(!s.is_signed_in()); // SignedOut
        s.begin();
        assert!(!s.is_signed_in()); // SigningIn
        s.sign_in(sample_login());
        assert!(s.is_signed_in()); // SignedIn
        s.fail(ApiError::Transport("x".into()));
        assert!(!s.is_signed_in()); // Failed
        assert_eq!(SessionState::default(), SessionState::SignedOut);
    }

    #[test]
    fn session_expires_at_is_saved_and_participates_in_equality() {
        // Round 27 semantics (replaces Round 26 discard-lock): sign_in saves
        // expires_at verbatim, so two responses differing only in expires_at
        // yield unequal Sessions. Saving is unconditional (past/empty values
        // still sign in); expiry is a pure query, never a sign_in rejection.
        let mut past = sample_login();
        past.expires_at = "1970-01-01T00:00:00.000Z".into();
        let mut empty_expiry = sample_login();
        empty_expiry.expires_at = String::new();
        let mut a = Session::signed_out();
        a.sign_in(past);
        let mut b = Session::signed_out();
        b.sign_in(empty_expiry);
        let mut c = Session::signed_out();
        c.sign_in(sample_login());
        assert_ne!(a, b);
        assert_ne!(a, c);
        assert_ne!(b, c);
        assert_eq!(a.expires_at, "1970-01-01T00:00:00.000Z");
        assert_eq!(b.expires_at, "");
        assert_eq!(c.expires_at, "2026-01-01T08:00:00.000Z");
        assert!(a.is_signed_in());
        assert_eq!(a.token, "tok-123");
        assert_eq!(a.user.username, "alice");
    }

    // ---- Round 27: 过期判定精确锁定 ----

    #[test]
    fn session_expiry_boundaries_exact() {
        // sample_login expires_at == 2026-01-01T08:00:00.000Z.
        let mut s = Session::signed_out();
        s.sign_in(sample_login());
        let exp = "2026-01-01T08:00:00.000Z";
        // now < exp: not expired, still validly signed in.
        assert!(!s.is_expired_at("2026-01-01T07:59:59.999Z"));
        assert!(s.is_signed_in_at("2026-01-01T07:59:59.999Z"));
        assert!(s.is_signed_in_at("2026-01-01T00:00:00.000Z"));
        // now == exp: expired (equality verdict, aligned with server
        // authenticate rejecting expires_at <= now); plain is_signed_in()
        // is clock-free and stays true.
        assert!(s.is_expired_at(exp));
        assert!(!s.is_signed_in_at(exp));
        assert!(s.is_signed_in());
        // now > exp: expired.
        assert!(s.is_expired_at("2026-01-01T08:00:00.001Z"));
        assert!(s.is_expired_at("2027-01-01T00:00:00.000Z"));
        assert!(!s.is_signed_in_at("2026-01-01T08:00:00.001Z"));
        // Queries are pure: state/token/expires_at untouched.
        assert_eq!(s.state, SessionState::SignedIn);
        assert_eq!(s.token, "tok-123");
        assert_eq!(s.expires_at, exp);
    }

    #[test]
    fn session_expiry_empty_guards_never_expire() {
        // Empty expires_at (unknown expiry): never expired at any now.
        let mut no_expiry = sample_login();
        no_expiry.expires_at = String::new();
        let mut s = Session::signed_out();
        s.sign_in(no_expiry);
        assert!(!s.is_expired_at("9999-12-31T23:59:59.999Z"));
        assert!(s.is_signed_in_at("9999-12-31T23:59:59.999Z"));
        // Empty now (no clock information): never expired, does not kill.
        s.sign_in(sample_login());
        assert!(!s.is_expired_at(""));
        assert!(s.is_signed_in_at(""));
        // Both empty: false.
        let out = Session::signed_out();
        assert!(!out.is_expired_at(""));
        assert!(!out.is_expired_at("2026-01-01T08:00:00.000Z"));
    }

    #[test]
    fn session_expires_at_cleared_on_begin_sign_out_and_fail() {
        let mut s = Session::signed_out();
        // signed_out()/Default: empty string.
        assert_eq!(s.expires_at, "");
        assert_eq!(Session::default().expires_at, "");
        // sign_in writes it; begin clears it.
        s.sign_in(sample_login());
        assert_eq!(s.expires_at, "2026-01-01T08:00:00.000Z");
        s.begin();
        assert_eq!(s.expires_at, "");
        // fail clears it.
        s.sign_in(sample_login());
        s.fail(ApiError::Transport("boom".into()));
        assert_eq!(s.expires_at, "");
        // sign_out clears it and restores the exact default placeholder.
        s.sign_in(sample_login());
        assert!(!s.expires_at.is_empty());
        s.sign_out();
        assert_eq!(s.expires_at, "");
        assert_eq!(s, Session::default());
    }

    #[test]
    fn session_re_sign_in_overwrites_expires_at() {
        let mut s = Session::signed_out();
        s.sign_in(sample_login());
        s.sign_in(sample_login_bob());
        assert_eq!(s.expires_at, "2026-02-02T08:00:00.000Z");
        // Overwriting with an empty-expiry response clears the old value.
        let mut no_expiry = sample_login();
        no_expiry.expires_at = String::new();
        s.sign_in(no_expiry);
        assert_eq!(s.expires_at, "");
        assert!(s.is_signed_in_at("9999-12-31T23:59:59.999Z"));
    }

    #[test]
    fn session_is_signed_in_at_false_outside_signed_in_state() {
        // SigningIn/Failed (and SignedOut) are never validly signed in,
        // even when not expired; a SignedIn session's expiry is lost on
        // begin/fail, so re-stamp a future expires_at to prove the state
        // (not expiry) is what forces false.
        let mut s = Session::signed_out();
        assert!(!s.is_signed_in_at("2026-01-01T00:00:00.000Z")); // SignedOut
        s.sign_in(sample_login());
        s.begin(); // SigningIn, expires_at cleared
        s.expires_at = "2026-01-01T08:00:00.000Z".into();
        assert!(!s.is_expired_at("2026-01-01T00:00:00.000Z"));
        assert!(!s.is_signed_in_at("2026-01-01T00:00:00.000Z"));
        s.fail(ApiError::Transport("boom".into())); // Failed, expires_at cleared
        s.expires_at = "2026-01-01T08:00:00.000Z".into();
        assert!(!s.is_expired_at("2026-01-01T00:00:00.000Z"));
        assert!(!s.is_signed_in_at("2026-01-01T00:00:00.000Z"));
        assert!(!s.is_signed_in_at(""));
    }
}
