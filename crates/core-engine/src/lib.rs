use shared_types::{
    CreateTicketRequest, CreateUserRequest, GenericResource, LoginRequest, LoginResponse, Page,
    Role, ServiceItem, ServiceTicket, TicketStatus, UpsertResourceRequest, User,
    DEFAULT_PAGE_LIMIT, MAX_PAGE_LIMIT, MAX_PASSWORD_CHARS, MAX_USERNAME_CHARS, MIN_PASSWORD_CHARS,
    MIN_USERNAME_CHARS, SESSION_TTL_SECONDS,
};
use std::collections::HashSet;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use storage_db::{Database, StorageError};

mod auth;
pub use auth::{
    hash_password, hash_password_with_iterations, password_hash_needs_rehash, verify_password,
    DUMMY_PASSWORD_HASH, MAX_PBKDF2_ITERATIONS, MIN_PBKDF2_ITERATIONS, PBKDF2_ITERATIONS,
};

const MAX_ID_CHARS: usize = 64;
const MAX_NAME_CHARS: usize = 120;
const MAX_CATEGORY_CHARS: usize = 60;
const MAX_DESCRIPTION_CHARS: usize = 2048;
const MAX_PLATFORMS: usize = 8;
const MAX_PLATFORM_CHARS: usize = 32;
const MAX_RESOURCE_KIND_CHARS: usize = 64;
const MAX_RESOURCE_DATA_CHARS: usize = 65_536;

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error("invalid service: {0}")]
    Validation(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error("forbidden: {0}")]
    Forbidden(String),
}

pub struct CoreEngine {
    db: Database,
}

impl CoreEngine {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, EngineError> {
        let db = Database::new(path)?;
        Ok(Self { db })
    }

    pub fn get_services(
        &self,
        category: Option<&str>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Page<ServiceItem>, EngineError> {
        let (limit, offset) = pagination(limit, offset)?;
        Ok(self.db.get_services(category, limit, offset)?)
    }

    pub fn register_service(&mut self, item: &ServiceItem) -> Result<bool, EngineError> {
        validate_service(item)?;
        let created = !self.db.service_exists(&item.id)?;
        self.db.upsert_service(item)?;
        Ok(created)
    }

    pub fn get_service(&self, service_id: &str) -> Result<ServiceItem, EngineError> {
        self.db
            .get_service(service_id)?
            .ok_or_else(|| EngineError::NotFound(format!("service not found: {service_id}")))
    }

    pub fn create_ticket(
        &mut self,
        request: &CreateTicketRequest,
    ) -> Result<ServiceTicket, EngineError> {
        validate_ticket_request(request)?;
        if !self.db.service_exists(&request.service_id)? {
            return Err(EngineError::NotFound(format!(
                "service not found: {}",
                request.service_id
            )));
        }

        let ticket = ServiceTicket {
            ticket_id: uuid::Uuid::new_v4().to_string(),
            service_id: request.service_id.clone(),
            status: TicketStatus::Open,
            payload: request.payload.clone(),
            created_at: String::new(),
        };
        self.db.insert_ticket(&ticket)?;
        self.db
            .get_ticket(&ticket.ticket_id)?
            .ok_or_else(|| EngineError::NotFound(format!("ticket not found: {}", ticket.ticket_id)))
    }

    pub fn get_ticket(&self, ticket_id: &str) -> Result<ServiceTicket, EngineError> {
        self.db
            .get_ticket(ticket_id)?
            .ok_or_else(|| EngineError::NotFound(format!("ticket not found: {ticket_id}")))
    }

    pub fn list_tickets(
        &self,
        service_id: Option<&str>,
        status: Option<TicketStatus>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Page<ServiceTicket>, EngineError> {
        let (limit, offset) = pagination(limit, offset)?;
        Ok(self.db.list_tickets(service_id, status, limit, offset)?)
    }

    pub fn update_ticket_status(
        &mut self,
        ticket_id: &str,
        status: TicketStatus,
    ) -> Result<ServiceTicket, EngineError> {
        let current = self.get_ticket(ticket_id)?;
        if current.status == status {
            return Ok(current);
        }
        if !current.status.can_transition_to(status) {
            return Err(EngineError::Conflict(format!(
                "cannot transition ticket {ticket_id} from {} to {status}",
                current.status
            )));
        }

        self.db.update_ticket_status(ticket_id, status)?;
        self.get_ticket(ticket_id)
    }

    pub fn upsert_resource(
        &mut self,
        request: &UpsertResourceRequest,
    ) -> Result<GenericResource, EngineError> {
        validate_resource_request(request)?;
        Ok(self.db.upsert_resource(request)?)
    }

    /// 全栈工作台同步示例：写入专用表 `workspace_sync_state` 并返回已同步实例数。
    /// 不再写 `generic_resources`（v8 迁移）；外部可见形状由 [`Self::get_resource`]
    /// 对 id="workspace-sync" 的合成读保持。
    pub fn sync_count(&mut self, instances: u32) -> Result<u32, EngineError> {
        self.db.set_workspace_sync(instances)?;
        Ok(instances)
    }

    pub fn get_resource(&self, id: &str) -> Result<GenericResource, EngineError> {
        // 普通通用资源优先：用户显式 upsert 的同 id 资源按其自身数据返回，
        // 不被合成视图遮蔽（upsert 往返语义不变）；专用状态与之互不干扰。
        if let Some(resource) = self.db.get_resource(id)? {
            return Ok(resource);
        }
        // 选项 A 合成读：无普通资源时，workspace-sync 从专用表合成
        // id/kind/data/created_at（created_at 保首次同步时刻），形状与旧通用行一致。
        // 注意：list_resources 不含合成行（选 A 的显式取舍，见车道报告）。
        if id == "workspace-sync" {
            if let Some(state) = self.db.get_workspace_sync()? {
                return Ok(GenericResource {
                    id: "workspace-sync".into(),
                    kind: "workspace".into(),
                    data: serde_json::json!({ "instances": state.instances }),
                    created_at: state.created_at,
                    updated_at: state.updated_at,
                });
            }
        }
        Err(EngineError::NotFound(format!("resource not found: {id}")))
    }

    pub fn list_resources(
        &self,
        kind: Option<&str>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Page<GenericResource>, EngineError> {
        let (limit, offset) = pagination(limit, offset)?;
        Ok(self.db.list_resources(kind, limit, offset)?)
    }

    pub fn delete_resource(&mut self, id: &str) -> Result<(), EngineError> {
        if self.db.delete_resource(id)? {
            Ok(())
        } else {
            Err(EngineError::NotFound(format!("resource not found: {id}")))
        }
    }

    // ---- 认证与用户管理（契约第 3 条）----

    /// 按用户名只读查询用户与密码哈希副本（trim、大小写不敏感，与 [`Self::login`] 一致）。
    /// 供上层在引擎锁外执行慢速 PBKDF2 校验：先短锁取副本、再锁外 verify、最后短锁签发 token。
    pub fn get_user_by_username(
        &self,
        username: &str,
    ) -> Result<Option<(User, String)>, EngineError> {
        Ok(self.db.get_user_by_username(username.trim())?)
    }

    /// 为已通过密码校验的用户签发登录 token（uuid v4，`expires_at = now + SESSION_TTL_SECONDS`）。
    /// 本身不做密码校验：调用方须先在锁外完成 `verify_password`（含用户不存在的 dummy 路径）。
    /// 签发前顺手清理已过期 token，避免过期会话长期滞留数据库。
    pub fn issue_login_token(&mut self, user: &User) -> Result<LoginResponse, EngineError> {
        self.purge_expired_tokens()?;
        let token = uuid::Uuid::new_v4().to_string();
        let expires_at = expires_at_from_now();
        self.db.insert_token(&token, &user.id, &expires_at)?;
        Ok(LoginResponse {
            token,
            user: user.clone(),
            expires_at,
        })
    }

    /// 清理所有已过期 token，返回删除条数。供启动与登录路径回收过期会话。
    pub fn purge_expired_tokens(&mut self) -> Result<u64, EngineError> {
        Ok(self.db.delete_expired_tokens(&now_iso8601())?)
    }

    /// 更新用户密码哈希（登录成功后对低迭代旧哈希 rehash 用）。用户不存在返回 `false`。
    pub fn update_password_hash(
        &mut self,
        user_id: &str,
        password_hash: &str,
    ) -> Result<bool, EngineError> {
        Ok(self.db.update_password_hash(user_id, password_hash)?)
    }

    /// 登录：用户不存在或密码错误统一返回 `Unauthorized`，不泄露具体原因。
    /// 成功时签发 token（uuid v4），`expires_at = now + SESSION_TTL_SECONDS`。
    /// 注意：本方法在校验期间持有调用方的引擎（api-server 层若持全局锁会阻塞
    /// 全部请求），慢速 PBKDF2 的锁外编排见 api-server 的 login handler；
    /// 直调本方法的调用方仍按此语义（校验与签发在同一临界区）。
    pub fn login(&mut self, request: &LoginRequest) -> Result<LoginResponse, EngineError> {
        let found = self.get_user_by_username(&request.username)?;
        let invalid = || EngineError::Unauthorized("invalid username or password".into());

        let (user, password_hash) = match found {
            Some(pair) => pair,
            None => {
                // 防枚举：用户不存在时对常量 dummy 哈希跑一次完整 PBKDF2
                // 校验，使响应耗时与真实账号密码错误一致，再统一报错。
                let _ = verify_password(&request.password, DUMMY_PASSWORD_HASH);
                return Err(invalid());
            }
        };
        if !verify_password(&request.password, &password_hash) {
            return Err(invalid());
        }
        self.issue_login_token(&user)
    }

    /// 登出：删除 token。token 不存在也视为成功。
    pub fn logout(&mut self, token: &str) -> Result<(), EngineError> {
        self.db.delete_token(token)?;
        Ok(())
    }

    /// 校验 token：不存在或已过期返回 `Unauthorized`，过期时顺手删除。
    /// 时间戳为统一 UTC ISO8601 字符串，按字典序比较即可判断过期。
    pub fn authenticate(&self, token: &str) -> Result<User, EngineError> {
        self.authenticate_with_expiry(token).map(|(user, _)| user)
    }

    /// 与 [`Self::authenticate`] 相同，但额外返回 token 的 `expires_at`（供上层做只读缓存）。
    pub fn authenticate_with_expiry(&self, token: &str) -> Result<(User, String), EngineError> {
        let invalid = || EngineError::Unauthorized("invalid or expired token".into());
        let (user, expires_at) = match self.db.get_token_user(token)? {
            Some(pair) => pair,
            None => return Err(invalid()),
        };
        if expires_at <= now_iso8601() {
            // 过期：清理并返回未授权。
            self.db.delete_token_shared(token)?;
            return Err(invalid());
        }
        Ok((user, expires_at))
    }

    /// 只读认证：不删除过期 token（避免读路径写库）。过期清理由登录/启动 purge 等路径负责。
    pub fn authenticate_with_expiry_readonly(
        &self,
        token: &str,
    ) -> Result<(User, String), EngineError> {
        let invalid = || EngineError::Unauthorized("invalid or expired token".into());
        let (user, expires_at) = match self.db.get_token_user(token)? {
            Some(pair) => pair,
            None => return Err(invalid()),
        };
        if expires_at <= now_iso8601() {
            return Err(invalid());
        }
        Ok((user, expires_at))
    }

    /// 预检新建用户：校验用户名/密码并检查重复用户名，返回规范化后的用户名。
    /// API 层可先调用本方法（短锁），再在锁外 `spawn_blocking` 计算 PBKDF2 哈希。
    pub fn validate_create_user(&self, request: &CreateUserRequest) -> Result<String, EngineError> {
        let username = validate_username(&request.username)?;
        validate_password(&request.password)?;
        if self.db.get_user_by_username(&username)?.is_some() {
            return Err(EngineError::Conflict("username already exists".into()));
        }
        Ok(username)
    }

    /// 使用调用方在锁外预计算好的密码哈希创建用户；再次校验请求与重名（防并发竞态）。
    pub fn create_user_with_password_hash(
        &mut self,
        request: &CreateUserRequest,
        password_hash: &str,
    ) -> Result<User, EngineError> {
        let username = self.validate_create_user(request)?;
        self.insert_user(username, request.role, password_hash)
    }

    /// 创建用户。username 校验（trim 非空、3..=64、`[A-Za-z0-9_.-]`），
    /// 密码 8..=128，重复用户名（大小写不敏感）返回 `Conflict("username already exists")`。
    /// 同步便捷路径会在调用线程内计算 PBKDF2；持全局引擎锁的异步调用方应改用
    /// [`Self::validate_create_user`] + [`Self::create_user_with_password_hash`]。
    pub fn create_user(&mut self, request: &CreateUserRequest) -> Result<User, EngineError> {
        let username = self.validate_create_user(request)?;
        let password_hash = hash_password(&request.password);
        self.insert_user(username, request.role, &password_hash)
    }

    fn insert_user(
        &mut self,
        username: String,
        role: Role,
        password_hash: &str,
    ) -> Result<User, EngineError> {
        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            username,
            role,
            created_at: now_iso8601(),
        };
        self.db.upsert_user(&user, password_hash)?;
        Ok(user)
    }

    /// 分页列出用户，复用 `pagination()`。
    pub fn list_users(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Page<User>, EngineError> {
        let (limit, offset) = pagination(limit, offset)?;
        Ok(self.db.list_users(limit, offset)?)
    }

    /// 删除用户。不存在返回 `NotFound`；禁止删除最后一个 admin → `Conflict`。
    pub fn delete_user(&mut self, id: &str) -> Result<(), EngineError> {
        let user = self
            .db
            .get_user(id)?
            .ok_or_else(|| EngineError::NotFound(format!("user not found: {id}")))?;

        if user.role == Role::Admin && self.db.count_admins()? <= 1 {
            return Err(EngineError::Conflict("cannot delete the last admin".into()));
        }

        self.db.delete_user(id)?;
        Ok(())
    }

    /// 预检 seed_admin：校验入参；已存在用户返回 `Ok(None)`（幂等不新建），
    /// 需要新建时返回规范化用户名。供异步启动路径在锁外计算密码哈希。
    pub fn validate_seed_admin(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Option<String>, EngineError> {
        let username = validate_username(username)?;
        validate_password(password)?;
        if self.db.get_user_by_username(&username)?.is_some() {
            return Ok(None);
        }
        Ok(Some(username))
    }

    /// 使用预计算哈希植入管理员（幂等，语义同 [`Self::seed_admin`]）。
    pub fn seed_admin_with_password_hash(
        &mut self,
        username: &str,
        password: &str,
        password_hash: &str,
    ) -> Result<bool, EngineError> {
        let Some(username) = self.validate_seed_admin(username, password)? else {
            return Ok(false);
        };
        self.insert_user(username, Role::Admin, password_hash)?;
        Ok(true)
    }

    /// 植入管理员。幂等：用户名已存在则不改动，返回 `Ok(false)`；新建返回 `Ok(true)`。
    pub fn seed_admin(&mut self, username: &str, password: &str) -> Result<bool, EngineError> {
        let Some(username) = self.validate_seed_admin(username, password)? else {
            return Ok(false);
        };
        let password_hash = hash_password(password);
        self.insert_user(username, Role::Admin, &password_hash)?;
        Ok(true)
    }

    /// 测试辅助（`testing` feature）：直接植入预生成哈希的用户，跳过校验与 600k 迭代哈希。
    /// 仅供下游 crate 的测试夹具使用；生产构建不包含此方法。哈希须同 `verify_password` 编码格式。
    #[cfg(feature = "testing")]
    pub fn seed_user_for_test(
        &mut self,
        user: &User,
        password_hash: &str,
    ) -> Result<(), EngineError> {
        self.db.upsert_user(user, password_hash)?;
        Ok(())
    }
}

/// 用户名校验：trim 非空、3..=64 字符、字符集 `[A-Za-z0-9_.-]`，返回 trim 后的用户名。
fn validate_username(username: &str) -> Result<String, EngineError> {
    let trimmed = username.trim();
    let len = trimmed.chars().count();
    if len < MIN_USERNAME_CHARS {
        return Err(EngineError::Validation(format!(
            "username must be at least {MIN_USERNAME_CHARS} characters"
        )));
    }
    if len > MAX_USERNAME_CHARS {
        return Err(EngineError::Validation(format!(
            "username must be at most {MAX_USERNAME_CHARS} characters"
        )));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
    {
        return Err(EngineError::Validation(
            "username may only contain [A-Za-z0-9_.-]".into(),
        ));
    }
    Ok(trimmed.to_string())
}

/// 密码长度校验：8..=128 字符。
fn validate_password(password: &str) -> Result<(), EngineError> {
    let len = password.chars().count();
    if len < MIN_PASSWORD_CHARS {
        return Err(EngineError::Validation(format!(
            "password must be at least {MIN_PASSWORD_CHARS} characters"
        )));
    }
    if len > MAX_PASSWORD_CHARS {
        return Err(EngineError::Validation(format!(
            "password must be at most {MAX_PASSWORD_CHARS} characters"
        )));
    }
    Ok(())
}

// ---- 时间戳：统一 UTC ISO8601 `%Y-%m-%dT%H:%M:%fZ`，字符串比较即可判过期 ----

/// 当前时间的 ISO8601 UTC 字符串。
fn now_iso8601() -> String {
    let (secs, millis) = now_unix();
    iso8601_from_unix(secs, millis)
}

/// `now + SESSION_TTL_SECONDS` 的 ISO8601 UTC 字符串。
fn expires_at_from_now() -> String {
    let (secs, millis) = now_unix();
    iso8601_from_unix(secs + SESSION_TTL_SECONDS, millis)
}

fn now_unix() -> (i64, u32) {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => (duration.as_secs() as i64, duration.subsec_millis()),
        Err(error) => {
            let duration = error.duration();
            (-(duration.as_secs() as i64), duration.subsec_millis())
        }
    }
}

/// 非法输入的回退输出：纪元起点。格式化字段宽度是固定的
/// （`%04` 年、`%03` 毫秒），越界值会加宽字段、破坏
/// "字符串比较即可判过期" 的字典序契约，故不用加宽输出，
/// 也不 panic（内部工具函数 panic 会中断调用方），回退纪元。
const ISO8601_EPOCH_FALLBACK: &str = "1970-01-01T00:00:00.000Z";

/// unix 秒 + 毫秒 -> `YYYY-MM-DDTHH:MM:SS.mmmZ`（UTC）。
///
/// 内部调用方契约：`secs` 来自 `now_unix`（或其加 TTL），均为当期，
/// `millis` 来自 `subsec_millis()`（恒 < 1000）。非法输入
/// （`millis >= 1000`，或换算后年份不在 `0..=9999`）回退为
/// [`ISO8601_EPOCH_FALLBACK`]，不 panic、不加宽字段。
fn iso8601_from_unix(secs: i64, millis: u32) -> String {
    if millis >= 1000 {
        return ISO8601_EPOCH_FALLBACK.to_string();
    }
    const DAY: i64 = 86_400;
    let days = secs.div_euclid(DAY);
    let tod = secs.rem_euclid(DAY);
    let (year, month, day) = civil_from_days(days);
    if !(0..=9999).contains(&year) {
        return ISO8601_EPOCH_FALLBACK.to_string();
    }
    let hour = tod / 3600;
    let minute = (tod % 3600) / 60;
    let second = tod % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

/// Howard Hinnant `civil_from_days`：自 1970-01-01 起的天数 -> (年, 月, 日)。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365; // [0, 399]
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    (if month <= 2 { year + 1 } else { year }, month, day)
}

fn pagination(limit: Option<u32>, offset: Option<u32>) -> Result<(u32, u32), EngineError> {
    let limit = limit.unwrap_or(DEFAULT_PAGE_LIMIT);
    if limit == 0 || limit > MAX_PAGE_LIMIT {
        return Err(EngineError::Validation(format!(
            "limit must be between 1 and {MAX_PAGE_LIMIT}"
        )));
    }
    Ok((limit, offset.unwrap_or(0)))
}

fn validate_service(item: &ServiceItem) -> Result<(), EngineError> {
    validate_text("id", &item.id, MAX_ID_CHARS)?;
    validate_text("name", &item.name, MAX_NAME_CHARS)?;
    validate_text("category", &item.category, MAX_CATEGORY_CHARS)?;
    validate_text("description", &item.description, MAX_DESCRIPTION_CHARS)?;

    if item.platforms.is_empty() {
        return Err(EngineError::Validation(
            "at least one platform is required".into(),
        ));
    }
    if item.platforms.len() > MAX_PLATFORMS {
        return Err(EngineError::Validation(format!(
            "at most {MAX_PLATFORMS} platforms are allowed"
        )));
    }

    let mut seen = HashSet::new();
    for platform in &item.platforms {
        validate_text("platform", platform, MAX_PLATFORM_CHARS)?;
        if !seen.insert(platform.trim().to_ascii_lowercase()) {
            return Err(EngineError::Validation(format!(
                "duplicate platform: {platform}"
            )));
        }
    }

    if item.latency_ms > 600_000 {
        return Err(EngineError::Validation(
            "latency_ms must be at most 600000".into(),
        ));
    }
    Ok(())
}

fn validate_text(field: &str, value: &str, max_chars: usize) -> Result<(), EngineError> {
    if value.trim().is_empty() {
        return Err(EngineError::Validation(format!(
            "{field} must not be empty"
        )));
    }
    if value.chars().count() > max_chars {
        return Err(EngineError::Validation(format!(
            "{field} must be at most {max_chars} characters"
        )));
    }
    Ok(())
}

fn validate_ticket_request(request: &CreateTicketRequest) -> Result<(), EngineError> {
    if request.service_id.trim().is_empty() {
        return Err(EngineError::Validation(
            "service_id must not be empty".into(),
        ));
    }
    if request.payload.trim().is_empty() {
        return Err(EngineError::Validation("payload must not be empty".into()));
    }
    if request.payload.chars().count() > 4096 {
        return Err(EngineError::Validation(
            "payload must be at most 4096 characters".into(),
        ));
    }
    Ok(())
}

fn validate_resource_request(request: &UpsertResourceRequest) -> Result<(), EngineError> {
    validate_text("id", &request.id, MAX_ID_CHARS)?;
    validate_text("kind", &request.kind, MAX_RESOURCE_KIND_CHARS)?;

    let data_len = serde_json::to_string(&request.data)
        .map_err(|error| EngineError::Validation(format!("data is not serializable: {error}")))?
        .chars()
        .count();
    if data_len > MAX_RESOURCE_DATA_CHARS {
        return Err(EngineError::Validation(format!(
            "data must be at most {MAX_RESOURCE_DATA_CHARS} characters"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
