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
    hash_password, hash_password_with_iterations, verify_password, DUMMY_PASSWORD_HASH,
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
    pub fn issue_login_token(&mut self, user: &User) -> Result<LoginResponse, EngineError> {
        let token = uuid::Uuid::new_v4().to_string();
        let expires_at = expires_at_from_now();
        self.db.insert_token(&token, &user.id, &expires_at)?;
        Ok(LoginResponse {
            token,
            user: user.clone(),
            expires_at,
        })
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
        Ok(user)
    }

    /// 创建用户。username 校验（trim 非空、3..=64、`[A-Za-z0-9_.-]`），
    /// 密码 8..=128，重复用户名（大小写不敏感）返回 `Conflict("username already exists")`。
    pub fn create_user(&mut self, request: &CreateUserRequest) -> Result<User, EngineError> {
        let username = validate_username(&request.username)?;
        validate_password(&request.password)?;

        if self.db.get_user_by_username(&username)?.is_some() {
            return Err(EngineError::Conflict("username already exists".into()));
        }

        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            username,
            role: request.role,
            created_at: now_iso8601(),
        };
        let password_hash = hash_password(&request.password);
        self.db.upsert_user(&user, &password_hash)?;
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

    /// 植入管理员。幂等：用户名已存在则不改动，返回 `Ok(false)`；新建返回 `Ok(true)`。
    pub fn seed_admin(&mut self, username: &str, password: &str) -> Result<bool, EngineError> {
        let username = validate_username(username)?;
        validate_password(password)?;

        if self.db.get_user_by_username(&username)?.is_some() {
            return Ok(false);
        }

        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            username,
            role: Role::Admin,
            created_at: now_iso8601(),
        };
        let password_hash = hash_password(password);
        self.db.upsert_user(&user, &password_hash)?;
        Ok(true)
    }

    /// 测试辅助（`testing` feature）：直接植入预生成哈希的用户，跳过校验与 120k 迭代哈希。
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
mod tests {
    use super::*;
    use shared_types::ServiceStatus;

    fn sample(id: &str) -> ServiceItem {
        ServiceItem {
            id: id.into(),
            name: "Auth".into(),
            category: "Security".into(),
            platforms: vec!["web".into()],
            status: ServiceStatus::Healthy,
            latency_ms: 12,
            description: "Authentication".into(),
        }
    }

    fn ticket_request(service_id: &str) -> CreateTicketRequest {
        CreateTicketRequest {
            service_id: service_id.into(),
            payload: "please investigate".into(),
        }
    }

    #[test]
    fn registers_and_filters_services() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();
        engine.register_service(&sample("svc-2")).unwrap();

        let all = engine.get_services(None, None, None).unwrap();
        assert_eq!(all.total, 2);
        assert_eq!(all.items.len(), 2);
        assert_eq!(all.limit, DEFAULT_PAGE_LIMIT);

        assert_eq!(
            engine
                .get_services(Some("Security"), None, None)
                .unwrap()
                .total,
            2
        );
        assert_eq!(
            engine
                .get_services(Some("Finance"), None, None)
                .unwrap()
                .total,
            0
        );
    }

    #[test]
    fn paginates_services() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        for index in 0..3 {
            engine
                .register_service(&sample(&format!("svc-{index}")))
                .unwrap();
        }

        let first = engine.get_services(None, Some(2), None).unwrap();
        assert_eq!(first.total, 3);
        assert_eq!(first.items.len(), 2);
        assert_eq!(first.limit, 2);
        assert_eq!(first.offset, 0);

        let second = engine.get_services(None, Some(2), Some(2)).unwrap();
        assert_eq!(second.total, 3);
        assert_eq!(second.items.len(), 1);
        assert_eq!(second.offset, 2);
    }

    #[test]
    fn rejects_invalid_services() {
        let mut engine = CoreEngine::new(":memory:").unwrap();

        let mut item = sample("svc-1");
        item.id.clear();
        assert!(matches!(
            engine.register_service(&item),
            Err(EngineError::Validation(_))
        ));

        let mut item = sample("svc-2");
        item.platforms.clear();
        assert!(matches!(
            engine.register_service(&item),
            Err(EngineError::Validation(_))
        ));

        let mut item = sample("svc-3");
        item.platforms = vec!["web".into(), "Web".into()];
        assert!(matches!(
            engine.register_service(&item),
            Err(EngineError::Validation(_))
        ));

        let mut item = sample("svc-4");
        item.name = "x".repeat(MAX_NAME_CHARS + 1);
        assert!(matches!(
            engine.register_service(&item),
            Err(EngineError::Validation(_))
        ));
    }

    #[test]
    fn rejects_out_of_range_pagination() {
        let engine = CoreEngine::new(":memory:").unwrap();
        assert!(matches!(
            engine.get_services(None, Some(0), None),
            Err(EngineError::Validation(_))
        ));
        assert!(matches!(
            engine.get_services(None, Some(MAX_PAGE_LIMIT + 1), None),
            Err(EngineError::Validation(_))
        ));
    }

    #[test]
    fn registering_the_same_id_updates_it() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        let created = engine.register_service(&sample("svc-1")).unwrap();
        assert!(created);

        let mut updated = sample("svc-1");
        updated.name = "Auth v2".into();
        updated.status = ServiceStatus::Degraded;
        let created_again = engine.register_service(&updated).unwrap();
        assert!(!created_again);

        let services = engine.get_services(None, None, None).unwrap();
        assert_eq!(services.total, 1);
        assert_eq!(services.items[0].name, "Auth v2");
        assert_eq!(services.items[0].status, ServiceStatus::Degraded);
    }

    #[test]
    fn creates_and_lists_tickets() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();

        let ticket = engine.create_ticket(&ticket_request("svc-1")).unwrap();
        assert!(!ticket.ticket_id.is_empty());
        assert_eq!(ticket.status, TicketStatus::Open);
        assert_eq!(ticket.service_id, "svc-1");
        assert!(!ticket.created_at.is_empty());

        let page = engine
            .list_tickets(Some("svc-1"), None, None, None)
            .unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].ticket_id, ticket.ticket_id);

        let other = engine
            .list_tickets(Some("svc-2"), None, None, None)
            .unwrap();
        assert_eq!(other.total, 0);
    }

    #[test]
    fn rejects_ticket_for_missing_service() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        assert!(matches!(
            engine.create_ticket(&ticket_request("missing")),
            Err(EngineError::NotFound(_))
        ));
    }

    #[test]
    fn rejects_invalid_ticket_request() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();

        let mut request = ticket_request("svc-1");
        request.service_id.clear();
        assert!(matches!(
            engine.create_ticket(&request),
            Err(EngineError::Validation(_))
        ));

        let mut request = ticket_request("svc-1");
        request.payload.clear();
        assert!(matches!(
            engine.create_ticket(&request),
            Err(EngineError::Validation(_))
        ));
    }

    #[test]
    fn enforces_ticket_status_transitions() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();
        let ticket = engine.create_ticket(&ticket_request("svc-1")).unwrap();

        let in_progress = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::InProgress)
            .unwrap();
        assert_eq!(in_progress.status, TicketStatus::InProgress);

        assert!(matches!(
            engine.update_ticket_status(&ticket.ticket_id, TicketStatus::Open),
            Err(EngineError::Conflict(_))
        ));

        let resolved = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Resolved)
            .unwrap();
        assert_eq!(resolved.status, TicketStatus::Resolved);

        let closed = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Closed)
            .unwrap();
        assert_eq!(closed.status, TicketStatus::Closed);

        assert!(matches!(
            engine.update_ticket_status(&ticket.ticket_id, TicketStatus::Open),
            Err(EngineError::Conflict(_))
        ));
    }

    #[test]
    fn updating_to_the_same_status_is_idempotent() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();
        let ticket = engine.create_ticket(&ticket_request("svc-1")).unwrap();

        let again = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Open)
            .unwrap();
        assert_eq!(again, ticket);
    }

    #[test]
    fn missing_ticket_updates_return_not_found() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        assert!(matches!(
            engine.update_ticket_status("missing", TicketStatus::Closed),
            Err(EngineError::NotFound(_))
        ));
    }

    #[test]
    fn manages_generic_resources() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        let resource = engine
            .upsert_resource(&UpsertResourceRequest {
                id: "res-1".into(),
                kind: "article".into(),
                data: serde_json::json!({ "title": "Test Article" }),
            })
            .unwrap();
        assert_eq!(resource.kind, "article");

        let fetched = engine.get_resource("res-1").unwrap();
        assert_eq!(fetched, resource);

        let list = engine.list_resources(Some("article"), None, None).unwrap();
        assert_eq!(list.total, 1);
        assert_eq!(list.items[0].id, "res-1");

        engine.delete_resource("res-1").unwrap();
        assert!(matches!(
            engine.get_resource("res-1"),
            Err(EngineError::NotFound(_))
        ));
    }

    #[test]
    fn rejects_invalid_resource_request() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        let request = UpsertResourceRequest {
            id: String::new(),
            kind: "article".into(),
            data: serde_json::json!({}),
        };
        assert!(matches!(
            engine.upsert_resource(&request),
            Err(EngineError::Validation(_))
        ));
    }

    // ---- 认证测试 ----

    fn admin_request(username: &str, password: &str) -> CreateUserRequest {
        CreateUserRequest {
            username: username.into(),
            password: password.into(),
            role: Role::Admin,
        }
    }

    /// 测试专用快速植入：直接写库 + 低迭代哈希（verify 按编码串迭代数校验，登录可正常通过）。
    /// 仅用于“已有用户”前置条件；校验逻辑本身的用例仍走 `create_user`/`seed_admin` 公共路径。
    fn seed_user_fast(engine: &mut CoreEngine, username: &str, password: &str, role: Role) -> User {
        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            username: username.into(),
            role,
            created_at: now_iso8601(),
        };
        let password_hash = hash_password_with_iterations(password, 1_000);
        engine.db.upsert_user(&user, &password_hash).unwrap();
        user
    }

    fn seed_admin_fast(engine: &mut CoreEngine, username: &str, password: &str) -> User {
        seed_user_fast(engine, username, password, Role::Admin)
    }

    #[test]
    fn password_hash_roundtrip() {
        let encoded = hash_password("super-secret-password");
        assert!(encoded.starts_with("pbkdf2-sha256$120000$"));
        assert!(verify_password("super-secret-password", &encoded));
        assert!(!verify_password("super-secret-passworD", &encoded));
        assert!(!verify_password("nope", &encoded));
    }

    #[test]
    fn login_success_returns_token_and_user() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        seed_admin_fast(&mut engine, "alice", "password123");

        let response = engine
            .login(&LoginRequest {
                username: "alice".into(),
                password: "password123".into(),
            })
            .unwrap();

        assert!(!response.token.is_empty());
        assert_eq!(response.user.username, "alice");
        assert_eq!(response.user.role, Role::Admin);
        // expires_at ~ now + 8h，ISO8601 字符串，可字典序比较。
        assert!(response.expires_at.ends_with('Z'));
        // 签发的 token 可通过 authenticate 校验。
        assert_eq!(
            engine.authenticate(&response.token).unwrap().username,
            "alice"
        );
    }

    #[test]
    fn login_failure_does_not_leak_reason() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        seed_admin_fast(&mut engine, "alice", "password123");

        let wrong_password = engine.login(&LoginRequest {
            username: "alice".into(),
            password: "wrong-password".into(),
        });
        let missing_user = engine.login(&LoginRequest {
            username: "nobody".into(),
            password: "password123".into(),
        });

        for err in [wrong_password, missing_user] {
            match err {
                Err(EngineError::Unauthorized(message)) => {
                    assert_eq!(message, "invalid username or password");
                }
                other => panic!("expected Unauthorized, got {other:?}"),
            }
        }
    }

    #[test]
    fn authenticate_rejects_unknown_and_expired_tokens() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        seed_admin_fast(&mut engine, "alice", "password123");

        // 不存在
        assert!(matches!(
            engine.authenticate("nope"),
            Err(EngineError::Unauthorized(_))
        ));

        // 已过期：插入过去的过期时间
        let user = engine.db.get_user_by_username("alice").unwrap().unwrap().0;
        engine
            .db
            .insert_token("expired", &user.id, "2000-01-01T00:00:00.000Z")
            .unwrap();
        assert!(matches!(
            engine.authenticate("expired"),
            Err(EngineError::Unauthorized(_))
        ));
        // 顺手删除
        assert!(engine.db.get_token_user("expired").unwrap().is_none());
    }

    #[test]
    fn logout_deletes_token() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        seed_admin_fast(&mut engine, "alice", "password123");
        let response = engine
            .login(&LoginRequest {
                username: "alice".into(),
                password: "password123".into(),
            })
            .unwrap();

        assert!(engine.authenticate(&response.token).is_ok());
        engine.logout(&response.token).unwrap();
        assert!(matches!(
            engine.authenticate(&response.token),
            Err(EngineError::Unauthorized(_))
        ));
        // 重复登出也成功
        engine.logout(&response.token).unwrap();
    }

    #[test]
    fn duplicate_username_is_conflict_case_insensitive() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine
            .create_user(&admin_request("alice", "password123"))
            .unwrap();

        let duplicate = engine.create_user(&CreateUserRequest {
            username: "ALICE".into(),
            password: "another-password".into(),
            role: Role::Viewer,
        });
        match duplicate {
            Err(EngineError::Conflict(message)) => assert_eq!(message, "username already exists"),
            other => panic!("expected Conflict, got {other:?}"),
        }
    }

    #[test]
    fn username_and_password_validation() {
        let mut engine = CoreEngine::new(":memory:").unwrap();

        // 用户名太短
        assert!(matches!(
            engine.create_user(&admin_request("ab", "password123")),
            Err(EngineError::Validation(_))
        ));
        // 非法字符集
        assert!(matches!(
            engine.create_user(&admin_request("ali ce", "password123")),
            Err(EngineError::Validation(_))
        ));
        assert!(matches!(
            engine.create_user(&admin_request("alice@x", "password123")),
            Err(EngineError::Validation(_))
        ));
        // 密码太短
        assert!(matches!(
            engine.create_user(&admin_request("alice", "short")),
            Err(EngineError::Validation(_))
        ));
        // 合法字符集 + trim
        let user = engine
            .create_user(&CreateUserRequest {
                username: "  a.b-c_d  ".into(),
                password: "password123".into(),
                role: Role::Viewer,
            })
            .unwrap();
        assert_eq!(user.username, "a.b-c_d");
    }

    #[test]
    fn cannot_delete_last_admin() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        let admin = seed_admin_fast(&mut engine, "root", "password123");

        match engine.delete_user(&admin.id) {
            Err(EngineError::Conflict(message)) => {
                assert_eq!(message, "cannot delete the last admin")
            }
            other => panic!("expected Conflict, got {other:?}"),
        }

        // 增加第二个 admin 后可删除原 admin
        let second = seed_admin_fast(&mut engine, "root2", "password123");
        engine.delete_user(&admin.id).unwrap();
        // 现在 root2 是最后一个 admin，不可删
        assert!(matches!(
            engine.delete_user(&second.id),
            Err(EngineError::Conflict(_))
        ));
    }

    #[test]
    fn deleting_viewer_is_allowed_and_missing_is_not_found() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        seed_admin_fast(&mut engine, "root", "password123");
        let viewer = seed_user_fast(&mut engine, "viewer", "password123", Role::Viewer);

        engine.delete_user(&viewer.id).unwrap();
        assert!(matches!(
            engine.delete_user("missing"),
            Err(EngineError::NotFound(_))
        ));
    }

    #[test]
    fn seed_admin_is_idempotent() {
        let mut engine = CoreEngine::new(":memory:").unwrap();

        assert!(engine.seed_admin("admin", "admin-password").unwrap());
        // 第二次不新建，且不覆盖
        assert!(!engine.seed_admin("admin", "different-password").unwrap());
        assert!(!engine.seed_admin("ADMIN", "different-password").unwrap());

        let listed = engine.list_users(None, None).unwrap();
        assert_eq!(listed.total, 1);
        assert_eq!(listed.items[0].role, Role::Admin);

        // 原密码仍有效，第二次传入的密码不生效
        assert!(engine
            .login(&LoginRequest {
                username: "admin".into(),
                password: "admin-password".into(),
            })
            .is_ok());
        assert!(engine
            .login(&LoginRequest {
                username: "admin".into(),
                password: "different-password".into(),
            })
            .is_err());
    }

    #[test]
    fn list_users_paginates() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        seed_admin_fast(&mut engine, "root", "password123");
        for i in 0..3 {
            seed_user_fast(
                &mut engine,
                &format!("user{i}"),
                "password123",
                Role::Viewer,
            );
        }
        let page = engine.list_users(Some(2), Some(0)).unwrap();
        assert_eq!(page.total, 4);
        assert_eq!(page.items.len(), 2);
        assert!(matches!(
            engine.list_users(Some(0), None),
            Err(EngineError::Validation(_))
        ));
    }

    // ---- ISO8601 时间戳 ----

    #[test]
    fn iso8601_epoch_and_format() {
        assert_eq!(iso8601_from_unix(0, 0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso8601_from_unix(86_400, 0), "1970-01-02T00:00:00.000Z");
        assert_eq!(
            iso8601_from_unix(1_000_000_000, 0),
            "2001-09-09T01:46:40.000Z"
        );
        assert_eq!(
            iso8601_from_unix(1_700_000_000, 0),
            "2023-11-14T22:13:20.000Z"
        );
        assert_eq!(
            iso8601_from_unix(1_700_000_000, 42),
            "2023-11-14T22:13:20.042Z"
        );
    }

    #[test]
    fn iso8601_string_ordering_matches_chronology() {
        let earlier = iso8601_from_unix(1_700_000_000, 0);
        let later = iso8601_from_unix(1_700_000_000 + SESSION_TTL_SECONDS, 0);
        assert!(earlier < later);
    }

    #[test]
    fn sync_count_returns_and_persists_instances() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        let synced = engine.sync_count(13).unwrap();
        assert_eq!(synced, 13);
        let resource = engine.get_resource("workspace-sync").unwrap();
        assert_eq!(resource.kind, "workspace");
        assert_eq!(resource.data["instances"], 13);
    }

    // ---- round15: get_ticket / status transitions / pagination boundaries ----

    fn engine_with_ticket() -> (CoreEngine, ServiceTicket) {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();
        let ticket = engine.create_ticket(&ticket_request("svc-1")).unwrap();
        (engine, ticket)
    }

    #[test]
    fn get_ticket_missing_returns_not_found_with_exact_message() {
        let engine = CoreEngine::new(":memory:").unwrap();
        match engine.get_ticket("missing-ticket") {
            Err(EngineError::NotFound(message)) => {
                assert_eq!(message, "ticket not found: missing-ticket")
            }
            other => panic!("expected NotFound, got {other:?}"),
        }
        // NotFound 的 Display 即内层消息（#[error("{0}")]，L33）。
        assert_eq!(
            engine.get_ticket("missing-ticket").unwrap_err().to_string(),
            "ticket not found: missing-ticket"
        );
    }

    #[test]
    fn update_ticket_status_same_status_is_idempotent_and_unchanged() {
        let (mut engine, ticket) = engine_with_ticket();
        assert_eq!(ticket.status, TicketStatus::Open);
        let again = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Open)
            .unwrap();
        assert_eq!(again, ticket);
        // 未写库副作用可观测：读回仍为原工单。
        assert_eq!(engine.get_ticket(&ticket.ticket_id).unwrap(), ticket);
    }

    #[test]
    fn update_ticket_status_illegal_transition_conflict_exact_message() {
        let (mut engine, ticket) = engine_with_ticket();
        // Open.can_transition_to 仅 InProgress|Closed（ticket.rs L31），
        // Open->Resolved 非法；Display 为 open/resolved（L19-22, L39-42）。
        let expected = format!(
            "cannot transition ticket {} from open to resolved",
            ticket.ticket_id
        );
        match engine.update_ticket_status(&ticket.ticket_id, TicketStatus::Resolved) {
            Err(EngineError::Conflict(message)) => assert_eq!(message, expected),
            other => panic!("expected Conflict, got {other:?}"),
        }
        // 拒绝后状态未被改动。
        assert_eq!(
            engine.get_ticket(&ticket.ticket_id).unwrap().status,
            TicketStatus::Open
        );
    }

    #[test]
    fn update_ticket_status_legal_transition_reads_back_via_get_ticket() {
        let (mut engine, ticket) = engine_with_ticket();
        let updated = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::InProgress)
            .unwrap();
        assert_eq!(updated.status, TicketStatus::InProgress);
        let read_back = engine.get_ticket(&ticket.ticket_id).unwrap();
        assert_eq!(read_back.status, TicketStatus::InProgress);
        assert_eq!(read_back.ticket_id, ticket.ticket_id);
        assert_eq!(read_back.service_id, ticket.service_id);
        assert_eq!(read_back.payload, ticket.payload);
        assert_eq!(read_back.created_at, ticket.created_at);
    }

    #[test]
    fn pagination_boundaries_exact() {
        // 常量亲核：shared-types lib.rs L22/L24。
        assert_eq!(DEFAULT_PAGE_LIMIT, 50);
        assert_eq!(MAX_PAGE_LIMIT, 100);
        // limit=None -> DEFAULT，offset=None -> 0
        assert_eq!(pagination(None, None).unwrap(), (DEFAULT_PAGE_LIMIT, 0));
        assert_eq!(pagination(None, None).unwrap(), (50, 0));
        // limit=MAX 通过
        assert_eq!(
            pagination(Some(MAX_PAGE_LIMIT), None).unwrap(),
            (MAX_PAGE_LIMIT, 0)
        );
        assert_eq!(pagination(Some(100), Some(7)).unwrap(), (100, 7));
        // limit=0 与 MAX+1 同错精确消息
        let expected = format!("limit must be between 1 and {MAX_PAGE_LIMIT}");
        for bad in [0, MAX_PAGE_LIMIT + 1] {
            match pagination(Some(bad), None) {
                Err(EngineError::Validation(message)) => assert_eq!(message, expected),
                other => panic!("expected Validation for limit={bad}, got {other:?}"),
            }
        }
        // offset 显式值透传、None->0 已在首断言覆盖。
        assert_eq!(pagination(Some(1), None).unwrap(), (1, 0));
    }

    // ---- round16: 未覆盖状态机/分页/校验边界 ----

    #[test]
    fn open_can_close_directly_and_closed_same_status_is_idempotent() {
        let (mut engine, ticket) = engine_with_ticket();
        // Open -> Closed 是合法直达（区别于须经 InProgress 的 Resolved）。
        let closed = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Closed)
            .unwrap();
        assert_eq!(closed.status, TicketStatus::Closed);
        assert_eq!(closed.ticket_id, ticket.ticket_id);
        assert_eq!(closed.payload, ticket.payload);

        // Closed 为终态，但同状态更新在 can_transition_to 之前短路返回原票。
        let again = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Closed)
            .unwrap();
        assert_eq!(again, closed);

        // Closed -> InProgress_conflict 精确消息，且状态未变。
        let expected = format!(
            "cannot transition ticket {} from closed to in_progress",
            ticket.ticket_id
        );
        match engine.update_ticket_status(&ticket.ticket_id, TicketStatus::InProgress) {
            Err(EngineError::Conflict(message)) => assert_eq!(message, expected),
            other => panic!("expected Conflict, got {other:?}"),
        }
        assert_eq!(
            engine.get_ticket(&ticket.ticket_id).unwrap().status,
            TicketStatus::Closed
        );
    }

    #[test]
    fn resolved_cannot_reopen_or_go_back_to_in_progress() {
        let (mut engine, ticket) = engine_with_ticket();
        engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::InProgress)
            .unwrap();
        let resolved = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Resolved)
            .unwrap();
        assert_eq!(resolved.status, TicketStatus::Resolved);
        // 同状态幂等（非 Open 的同状态分支，未被旧用例覆盖）。
        assert_eq!(
            engine
                .update_ticket_status(&ticket.ticket_id, TicketStatus::Resolved)
                .unwrap(),
            resolved
        );

        for (target, display) in [
            (TicketStatus::Open, "open"),
            (TicketStatus::InProgress, "in_progress"),
        ] {
            let expected = format!(
                "cannot transition ticket {} from resolved to {display}",
                ticket.ticket_id
            );
            match engine.update_ticket_status(&ticket.ticket_id, target) {
                Err(EngineError::Conflict(message)) => assert_eq!(message, expected),
                other => panic!("expected Conflict to {display}, got {other:?}"),
            }
            assert_eq!(
                engine.get_ticket(&ticket.ticket_id).unwrap().status,
                TicketStatus::Resolved
            );
        }
        // 唯一合法出口 Resolved -> Closed。
        assert_eq!(
            engine
                .update_ticket_status(&ticket.ticket_id, TicketStatus::Closed)
                .unwrap()
                .status,
            TicketStatus::Closed
        );
    }

    #[test]
    fn list_tickets_filters_by_status_and_paginates_past_end() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();
        let t1 = engine.create_ticket(&ticket_request("svc-1")).unwrap();
        let t2 = engine.create_ticket(&ticket_request("svc-1")).unwrap();
        let _t3 = engine.create_ticket(&ticket_request("svc-1")).unwrap();
        engine
            .update_ticket_status(&t1.ticket_id, TicketStatus::InProgress)
            .unwrap();
        engine
            .update_ticket_status(&t2.ticket_id, TicketStatus::Closed)
            .unwrap();

        // 按状态过滤：Open 只剩 t3，Resolved 为 0，总数不受分页影响。
        for (status, total) in [
            (TicketStatus::Open, 1),
            (TicketStatus::InProgress, 1),
            (TicketStatus::Closed, 1),
            (TicketStatus::Resolved, 0),
        ] {
            let page = engine
                .list_tickets(Some("svc-1"), Some(status), None, None)
                .unwrap();
            assert_eq!(page.total, total, "status={status:?}");
            assert_eq!(page.items.len(), total as usize, "status={status:?}");
            assert_eq!(page.limit, DEFAULT_PAGE_LIMIT);
            assert_eq!(page.offset, 0);
        }
        let open = engine
            .list_tickets(Some("svc-1"), Some(TicketStatus::Open), None, None)
            .unwrap();
        assert_ne!(open.items[0].ticket_id, t1.ticket_id);
        assert_ne!(open.items[0].ticket_id, t2.ticket_id);

        // 分页：limit=1/offset=1 取第二张 Open 的下一页以外场景 ——
        // 未过滤共 3 张，第 2 页 1 条 offset=2；offset 越界时 items 空但 total 不变。
        let second_page = engine.list_tickets(None, None, Some(1), Some(2)).unwrap();
        assert_eq!(second_page.total, 3);
        assert_eq!(second_page.items.len(), 1);
        assert_eq!(second_page.limit, 1);
        assert_eq!(second_page.offset, 2);

        let past_end = engine.list_tickets(None, None, Some(10), Some(99)).unwrap();
        assert_eq!(past_end.total, 3);
        assert_eq!(past_end.items.len(), 0);
        assert_eq!(past_end.limit, 10);
        assert_eq!(past_end.offset, 99);

        // 同一 pagination() 门禁复用到 list_tickets（limit=0 精确消息）。
        match engine.list_tickets(None, None, Some(0), None) {
            Err(EngineError::Validation(message)) => {
                assert_eq!(
                    message,
                    format!("limit must be between 1 and {MAX_PAGE_LIMIT}")
                )
            }
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    fn ticket_payload_length_boundary_is_4096_chars() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();

        // 恰 4096 字符通过且原样读回。
        let at_limit = CreateTicketRequest {
            service_id: "svc-1".into(),
            payload: "x".repeat(4096),
        };
        let ticket = engine.create_ticket(&at_limit).unwrap();
        assert_eq!(ticket.payload.chars().count(), 4096);
        assert_eq!(ticket.payload, at_limit.payload);

        // 4097 字符拒绝，精确消息。
        let over_limit = CreateTicketRequest {
            payload: "x".repeat(4097),
            ..at_limit.clone()
        };
        match engine.create_ticket(&over_limit) {
            Err(EngineError::Validation(message)) => {
                assert_eq!(message, "payload must be at most 4096 characters")
            }
            other => panic!("expected Validation, got {other:?}"),
        }

        // 纯空白 payload 按 trim 后为空拒绝（与空串同消息，旧用例只覆盖空串）。
        let blank = CreateTicketRequest {
            payload: "   \t ".into(),
            ..at_limit
        };
        match engine.create_ticket(&blank) {
            Err(EngineError::Validation(message)) => {
                assert_eq!(message, "payload must not be empty")
            }
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    fn service_validation_latency_platform_and_char_boundaries() {
        let mut engine = CoreEngine::new(":memory:").unwrap();

        // latency 上界 600_000 通过、600_001 拒绝（精确消息）。
        let mut at_limit = sample("svc-latency-ok");
        at_limit.latency_ms = 600_000;
        assert!(engine.register_service(&at_limit).unwrap());
        let mut over = sample("svc-latency-over");
        over.latency_ms = 600_001;
        match engine.register_service(&over) {
            Err(EngineError::Validation(message)) => {
                assert_eq!(message, "latency_ms must be at most 600000")
            }
            other => panic!("expected Validation, got {other:?}"),
        }

        // platforms 恰 8 个通过、第 9 个拒绝（精确消息）。
        let mut eight = sample("svc-platforms-ok");
        eight.platforms = (0..MAX_PLATFORMS).map(|i| format!("p{i}")).collect();
        assert!(engine.register_service(&eight).unwrap());
        let mut nine = sample("svc-platforms-over");
        nine.platforms = (0..MAX_PLATFORMS + 1).map(|i| format!("p{i}")).collect();
        match engine.register_service(&nine) {
            Err(EngineError::Validation(message)) => {
                assert_eq!(message, "at most 8 platforms are allowed")
            }
            other => panic!("expected Validation, got {other:?}"),
        }

        // 重复判定归一化 trim+小写：" web " 与 "Web" 冲突，消息带原始第二个元素。
        let mut dup = sample("svc-platforms-dup");
        dup.platforms = vec![" web ".into(), "Web".into()];
        match engine.register_service(&dup) {
            Err(EngineError::Validation(message)) => {
                assert_eq!(message, "duplicate platform: Web")
            }
            other => panic!("expected Validation, got {other:?}"),
        }

        // 文本上界按字符而非字节：120 个多字节字符通过、121 个拒绝。
        let mut unicode_ok = sample("svc-unicode-ok");
        unicode_ok.name = "\u{00e9}".repeat(MAX_NAME_CHARS);
        assert_eq!(unicode_ok.name.len(), MAX_NAME_CHARS * 2);
        assert!(engine.register_service(&unicode_ok).unwrap());
        let mut unicode_over = sample("svc-unicode-over");
        unicode_over.name = "\u{00e9}".repeat(MAX_NAME_CHARS + 1);
        match engine.register_service(&unicode_over) {
            Err(EngineError::Validation(message)) => {
                assert_eq!(
                    message,
                    format!("name must be at most {MAX_NAME_CHARS} characters")
                )
            }
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    // ---- round-r24: empty/zero/max, ordering/tie-breaking, exact messages ----

    fn assert_validation_msg<T: std::fmt::Debug>(result: Result<T, EngineError>, expected: &str) {
        match result {
            Err(EngineError::Validation(message)) => assert_eq!(message, expected),
            Err(other) => panic!("expected Validation({expected:?}), got {other:?}"),
            Ok(value) => panic!("expected Validation({expected:?}), got Ok({value:?})"),
        }
    }

    fn assert_not_found_msg<T: std::fmt::Debug>(result: Result<T, EngineError>, expected: &str) {
        match result {
            Err(EngineError::NotFound(message)) => assert_eq!(message, expected),
            Err(other) => panic!("expected NotFound({expected:?}), got {other:?}"),
            Ok(value) => panic!("expected NotFound({expected:?}), got Ok({value:?})"),
        }
    }

    fn assert_unauthorized_msg<T: std::fmt::Debug>(result: Result<T, EngineError>, expected: &str) {
        match result {
            Err(EngineError::Unauthorized(message)) => assert_eq!(message, expected),
            Err(other) => panic!("expected Unauthorized({expected:?}), got {other:?}"),
            Ok(value) => panic!("expected Unauthorized({expected:?}), got Ok({value:?})"),
        }
    }

    fn empty_engine() -> Result<CoreEngine, EngineError> {
        CoreEngine::new(":memory:")
    }

    fn register_sample(engine: &mut CoreEngine, id: &str) -> Result<ServiceItem, EngineError> {
        let item = sample(id);
        engine.register_service(&item)?;
        Ok(item)
    }

    #[test]
    fn pagination_u32_max_limit_rejected_and_offset_passthrough_on_empty() -> Result<(), EngineError>
    {
        assert_validation_msg(
            pagination(Some(u32::MAX), None),
            "limit must be between 1 and 100",
        );
        assert_validation_msg(
            pagination(Some(MAX_PAGE_LIMIT + 1), Some(5)),
            "limit must be between 1 and 100",
        );
        assert_eq!(pagination(Some(1), Some(u32::MAX))?, (1, u32::MAX));
        assert_eq!(pagination(Some(MAX_PAGE_LIMIT), Some(0))?, (100, 0));

        let engine = empty_engine()?;
        let services = engine.get_services(None, Some(1), Some(u32::MAX))?;
        assert_eq!(services.total, 0);
        assert_eq!(services.items.len(), 0);
        assert_eq!(services.limit, 1);
        assert_eq!(services.offset, u32::MAX);
        let users = engine.list_users(Some(MAX_PAGE_LIMIT), Some(u32::MAX))?;
        assert_eq!(users.total, 0);
        assert_eq!(users.items.len(), 0);
        assert_eq!(users.limit, 100);
        assert_eq!(users.offset, u32::MAX);
        let resources = engine.list_resources(None, Some(1), Some(u32::MAX))?;
        assert_eq!(resources.total, 0);
        assert_eq!(resources.offset, u32::MAX);
        let tickets = engine.list_tickets(None, None, Some(1), Some(u32::MAX))?;
        assert_eq!(tickets.total, 0);
        assert_eq!(tickets.items.len(), 0);
        assert_eq!(tickets.limit, 1);
        assert_eq!(tickets.offset, u32::MAX);
        Ok(())
    }

    #[test]
    fn empty_and_whitespace_lookups_exact_not_found_and_validation() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        assert_not_found_msg(engine.get_service(""), "service not found: ");
        assert_not_found_msg(engine.get_ticket(""), "ticket not found: ");
        assert_not_found_msg(engine.get_resource(""), "resource not found: ");
        assert_not_found_msg(engine.delete_user(""), "user not found: ");
        assert_not_found_msg(engine.delete_resource(""), "resource not found: ");
        // Display for Validation is prefixed; NotFound Display is the raw message.
        assert_eq!(
            engine.get_service("").err().map(|e| e.to_string()),
            Some("service not found: ".to_string())
        );
        // Whitespace-only service_id is a validation error before any existence check.
        assert_validation_msg(
            engine.create_ticket(&CreateTicketRequest {
                service_id: "   ".into(),
                payload: "x".into(),
            }),
            "service_id must not be empty",
        );
        // A padded but non-blank id is looked up verbatim (not trimmed).
        assert_not_found_msg(
            engine.create_ticket(&ticket_request(" missing ")),
            "service not found:  missing ",
        );
        Ok(())
    }

    #[test]
    fn service_text_boundaries_all_fields_exact() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        // id: 64 ok, 65 rejected.
        let id_ok = sample(&"i".repeat(64));
        assert!(engine.register_service(&id_ok)?);
        let mut over = sample(&"i".repeat(65));
        assert_validation_msg(
            engine.register_service(&over),
            "id must be at most 64 characters",
        );
        // category: 60 ok, 61 rejected.
        let mut cat_ok = sample("svc-cat-ok");
        cat_ok.category = "c".repeat(60);
        assert!(engine.register_service(&cat_ok)?);
        over = sample("svc-cat-over");
        over.category = "c".repeat(61);
        assert_validation_msg(
            engine.register_service(&over),
            "category must be at most 60 characters",
        );
        // description: 2048 ok, 2049 rejected.
        let mut desc_ok = sample("svc-desc-ok");
        desc_ok.description = "d".repeat(2048);
        assert!(engine.register_service(&desc_ok)?);
        over = sample("svc-desc-over");
        over.description = "d".repeat(2049);
        assert_validation_msg(
            engine.register_service(&over),
            "description must be at most 2048 characters",
        );
        // Whitespace-only in each text field.
        for (field, mutate) in [
            ("id", 0usize),
            ("name", 1),
            ("category", 2),
            ("description", 3),
        ] {
            let mut item = sample("svc-blank");
            match mutate {
                0 => item.id = "  ".into(),
                1 => item.name = "\t".into(),
                2 => item.category = " ".into(),
                _ => item.description = "  ".into(),
            }
            assert_validation_msg(
                engine.register_service(&item),
                &format!("{field} must not be empty"),
            );
        }
        // platform element: 32 ok, 33 rejected; whitespace-only rejected.
        let mut plat_ok = sample("svc-plat-ok");
        plat_ok.platforms = vec!["p".repeat(32)];
        assert!(engine.register_service(&plat_ok)?);
        let mut plat_over = sample("svc-plat-over");
        plat_over.platforms = vec!["p".repeat(33)];
        assert_validation_msg(
            engine.register_service(&plat_over),
            "platform must be at most 32 characters",
        );
        let mut plat_blank = sample("svc-plat-blank");
        plat_blank.platforms = vec!["  ".into()];
        assert_validation_msg(
            engine.register_service(&plat_blank),
            "platform must not be empty",
        );
        // Duplicate message carries the second element verbatim, spaces included.
        let mut dup = sample("svc-plat-dup2");
        dup.platforms = vec!["Web".into(), " web ".into()];
        assert_validation_msg(engine.register_service(&dup), "duplicate platform:  web ");
        // latency_ms = 0 is accepted and read back exactly.
        let mut zero = sample("svc-latency-zero");
        zero.latency_ms = 0;
        assert!(engine.register_service(&zero)?);
        assert_eq!(engine.get_service("svc-latency-zero")?.latency_ms, 0);
        Ok(())
    }

    #[test]
    fn category_filter_is_exact_case_sensitive() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        let mut upper = sample("svc-upper");
        upper.category = "Security".into();
        engine.register_service(&upper)?;
        let mut lower = sample("svc-lower");
        lower.category = "security".into();
        engine.register_service(&lower)?;

        let lower_page = engine.get_services(Some("security"), None, None)?;
        assert_eq!(lower_page.total, 1);
        assert_eq!(lower_page.items.len(), 1);
        assert_eq!(lower_page.items[0].id, "svc-lower");
        for miss in ["SECURITY", "", "Security ", " Security"] {
            let page = engine.get_services(Some(miss), None, None)?;
            assert_eq!(page.total, 0, "category={miss:?}");
            assert_eq!(page.items.len(), 0, "category={miss:?}");
        }
        Ok(())
    }

    #[test]
    fn services_ordered_by_name_nocase_then_id_exact() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        // Insertion order deliberately scrambled; name ties broken by id ASC string order.
        for (id, name) in [
            ("svc-2", "beta"),
            ("svc-10", "Alpha"),
            ("svc-3", "Beta"),
            ("svc-1", "alpha"),
        ] {
            let mut item = sample(id);
            item.name = name.into();
            engine.register_service(&item)?;
        }
        let page = engine.get_services(None, None, None)?;
        assert_eq!(page.total, 4);
        let ids: Vec<&str> = page.items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, vec!["svc-1", "svc-10", "svc-2", "svc-3"]);
        let names: Vec<&str> = page.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["alpha", "Alpha", "beta", "Beta"]);
        // Tie-break holds under pagination too.
        let second = engine.get_services(None, Some(2), Some(2))?;
        let second_ids: Vec<&str> = second.items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(second_ids, vec!["svc-2", "svc-3"]);
        Ok(())
    }

    #[test]
    fn tickets_order_created_desc_then_ticket_id_exact() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        register_sample(&mut engine, "svc-1")?;
        let mut created_ids = Vec::new();
        for _ in 0..3 {
            created_ids.push(engine.create_ticket(&ticket_request("svc-1"))?.ticket_id);
        }
        // Expected order derived from read-back created_at: DESC, ticket_id ASC.
        let mut expected = Vec::new();
        for id in &created_ids {
            expected.push(engine.get_ticket(id)?);
        }
        expected.sort_by(|a, b| {
            b.created_at
                .cmp(&a.created_at)
                .then_with(|| a.ticket_id.cmp(&b.ticket_id))
        });
        let expected_ids: Vec<String> = expected.iter().map(|t| t.ticket_id.clone()).collect();

        let page = engine.list_tickets(None, None, None, None)?;
        assert_eq!(page.total, 3);
        let got: Vec<String> = page.items.iter().map(|t| t.ticket_id.clone()).collect();
        assert_eq!(got, expected_ids);
        let first_two = engine.list_tickets(None, None, Some(2), Some(0))?;
        let got_first: Vec<String> = first_two
            .items
            .iter()
            .map(|t| t.ticket_id.clone())
            .collect();
        assert_eq!(got_first, expected_ids[..2].to_vec());
        assert_eq!(first_two.total, 3);
        let last = engine.list_tickets(None, None, Some(2), Some(2))?;
        assert_eq!(last.items.len(), 1);
        assert_eq!(last.items[0].ticket_id, expected_ids[2]);
        Ok(())
    }

    #[test]
    fn in_progress_and_closed_transition_matrix_exact() -> Result<(), EngineError> {
        let (mut engine, ticket) = match engine_with_ticket_result() {
            Ok(pair) => pair,
            Err(e) => panic!("setup failed: {e:?}"),
        };
        let in_progress =
            engine.update_ticket_status(&ticket.ticket_id, TicketStatus::InProgress)?;
        assert_eq!(in_progress.status, TicketStatus::InProgress);
        // Same-status idempotence in a non-initial state.
        assert_eq!(
            engine.update_ticket_status(&ticket.ticket_id, TicketStatus::InProgress)?,
            in_progress
        );
        assert_not_found_msg(engine.get_ticket("nope"), "ticket not found: nope");
        match engine.update_ticket_status(&ticket.ticket_id, TicketStatus::Open) {
            Err(EngineError::Conflict(m)) => assert_eq!(
                m,
                format!(
                    "cannot transition ticket {} from in_progress to open",
                    ticket.ticket_id
                )
            ),
            other => panic!("expected Conflict, got {other:?}"),
        }
        let closed = engine.update_ticket_status(&ticket.ticket_id, TicketStatus::Closed)?;
        assert_eq!(closed.status, TicketStatus::Closed);
        for (target, display) in [
            (TicketStatus::Resolved, "resolved"),
            (TicketStatus::Open, "open"),
            (TicketStatus::InProgress, "in_progress"),
        ] {
            match engine.update_ticket_status(&ticket.ticket_id, target) {
                Err(EngineError::Conflict(m)) => assert_eq!(
                    m,
                    format!(
                        "cannot transition ticket {} from closed to {display}",
                        ticket.ticket_id
                    )
                ),
                other => panic!("expected Conflict to {display}, got {other:?}"),
            }
            assert_eq!(
                engine.get_ticket(&ticket.ticket_id)?.status,
                TicketStatus::Closed
            );
        }
        Ok(())
    }

    fn engine_with_ticket_result() -> Result<(CoreEngine, ServiceTicket), EngineError> {
        let mut engine = empty_engine()?;
        register_sample(&mut engine, "svc-1")?;
        let ticket = engine.create_ticket(&ticket_request("svc-1"))?;
        Ok((engine, ticket))
    }

    #[test]
    fn resource_boundaries_upsert_preserves_created_and_delete_twice_exact(
    ) -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        // id/kind length boundaries.
        let ok_req = UpsertResourceRequest {
            id: "i".repeat(64),
            kind: "k".repeat(64),
            data: serde_json::json!(null),
        };
        let stored = engine.upsert_resource(&ok_req)?;
        assert_eq!(stored.id, "i".repeat(64));
        assert_eq!(stored.kind, "k".repeat(64));
        assert_eq!(stored.data, serde_json::json!(null));
        assert_validation_msg(
            engine.upsert_resource(&UpsertResourceRequest {
                id: "i".repeat(65),
                kind: "k".into(),
                data: serde_json::json!(null),
            }),
            "id must be at most 64 characters",
        );
        assert_validation_msg(
            engine.upsert_resource(&UpsertResourceRequest {
                id: "res-kind-over".into(),
                kind: "k".repeat(65),
                data: serde_json::json!(null),
            }),
            "kind must be at most 64 characters",
        );
        assert_validation_msg(
            engine.upsert_resource(&UpsertResourceRequest {
                id: "res-kind-blank".into(),
                kind: "  ".into(),
                data: serde_json::json!(null),
            }),
            "kind must not be empty",
        );
        // Serialized data length: quoted 65534-char string = 65536 chars exactly.
        let at_limit = UpsertResourceRequest {
            id: "res-data-ok".into(),
            kind: "blob".into(),
            data: serde_json::json!("x".repeat(65_534)),
        };
        let stored_data = engine.upsert_resource(&at_limit)?;
        assert_eq!(stored_data.data, at_limit.data);
        assert_validation_msg(
            engine.upsert_resource(&UpsertResourceRequest {
                id: "res-data-over".into(),
                kind: "blob".into(),
                data: serde_json::json!("x".repeat(65_535)),
            }),
            "data must be at most 65536 characters",
        );
        // Upsert same id: created_at preserved, kind/data replaced, not duplicated.
        let first = engine.upsert_resource(&UpsertResourceRequest {
            id: "res-upsert".into(),
            kind: "article".into(),
            data: serde_json::json!({"v": 1}),
        })?;
        let second = engine.upsert_resource(&UpsertResourceRequest {
            id: "res-upsert".into(),
            kind: "note".into(),
            data: serde_json::json!({"v": 2}),
        })?;
        assert_eq!(second.created_at, first.created_at);
        assert!(
            second.updated_at >= second.created_at,
            "updated_at={} created_at={}",
            second.updated_at,
            second.created_at
        );
        assert_eq!(second.kind, "note");
        assert_eq!(second.data, serde_json::json!({"v": 2}));
        assert_eq!(engine.list_resources(Some("article"), None, None)?.total, 0);
        assert_eq!(engine.list_resources(Some("note"), None, None)?.total, 1);
        // Delete then delete/get again: exact NotFound each time.
        engine.delete_resource("res-upsert")?;
        assert_not_found_msg(
            engine.delete_resource("res-upsert"),
            "resource not found: res-upsert",
        );
        assert_not_found_msg(
            engine.get_resource("res-upsert"),
            "resource not found: res-upsert",
        );
        Ok(())
    }

    #[test]
    fn resources_order_updated_desc_then_id_tiebreak_exact() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        for id in ["res-z", "res-a"] {
            engine.upsert_resource(&UpsertResourceRequest {
                id: id.into(),
                kind: "k".into(),
                data: serde_json::json!(null),
            })?;
        }
        // res-a is newest; on an updated_at tie the id ASC tie-break also puts res-a first.
        let page = engine.list_resources(Some("k"), None, None)?;
        assert_eq!(page.total, 2);
        let ids: Vec<&str> = page.items.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, vec!["res-a", "res-z"]);
        let second_page = engine.list_resources(Some("k"), Some(1), Some(1))?;
        assert_eq!(second_page.items.len(), 1);
        assert_eq!(second_page.items[0].id, "res-z");
        assert_eq!(second_page.total, 2);
        Ok(())
    }

    #[test]
    fn username_password_char_boundaries_exact_messages() -> Result<(), EngineError> {
        assert_eq!(validate_username("abc")?, "abc");
        assert_eq!(validate_username(&"a".repeat(64))?.len(), 64);
        assert_eq!(validate_username("  a_b-c.d  ")?, "a_b-c.d");
        // Exact inner messages (engine Display adds the "invalid service: " prefix).
        let cases: Vec<(String, &str)> = vec![
            ("ab".into(), "username must be at least 3 characters"),
            ("   ".into(), "username must be at least 3 characters"),
            (
                "\u{00e9}\u{00e9}".into(),
                "username must be at least 3 characters",
            ),
            ("a".repeat(65), "username must be at most 64 characters"),
            ("ab c".into(), "username may only contain [A-Za-z0-9_.-]"),
            (
                "abc\u{00e9}".into(),
                "username may only contain [A-Za-z0-9_.-]",
            ),
            ("alice@x".into(), "username may only contain [A-Za-z0-9_.-]"),
        ];
        for (input, expected) in cases {
            match validate_username(&input) {
                Err(EngineError::Validation(m)) => assert_eq!(m, expected, "input={input:?}"),
                other => panic!("input={input:?} expected Validation, got {other:?}"),
            }
        }
        assert_eq!(validate_password(&"p".repeat(8))?, ());
        assert_eq!(validate_password(&"p".repeat(128))?, ());
        assert_eq!(validate_password(&"\u{00e9}".repeat(8))?, ());
        for (input, expected) in [
            ("p".repeat(7), "password must be at least 8 characters"),
            ("p".repeat(129), "password must be at most 128 characters"),
            (
                "\u{00e9}".repeat(7),
                "password must be at least 8 characters",
            ),
        ] {
            match validate_password(&input) {
                Err(EngineError::Validation(m)) => assert_eq!(m, expected),
                other => panic!("expected Validation, got {other:?}"),
            }
        }
        // Engine-level Display prefix and no user created on failure.
        let mut engine = empty_engine()?;
        match engine.create_user(&admin_request("ab", "password123")) {
            Err(e) => assert_eq!(
                e.to_string(),
                "invalid service: username must be at least 3 characters"
            ),
            other => panic!("expected Validation, got {other:?}"),
        }
        match engine.create_user(&admin_request("alice", "short")) {
            Err(e) => assert_eq!(
                e.to_string(),
                "invalid service: password must be at least 8 characters"
            ),
            other => panic!("expected Validation, got {other:?}"),
        }
        assert_eq!(engine.list_users(None, None)?.total, 0);
        // seed_admin at exactly max username / min password succeeds once.
        assert!(engine.seed_admin(&"s".repeat(64), "12345678")?);
        assert!(!(engine.seed_admin(&"s".repeat(64), "12345678")?));
        let listed = engine.list_users(None, None)?;
        assert_eq!(listed.total, 1);
        assert_eq!(listed.items[0].username.len(), 64);
        Ok(())
    }

    #[test]
    fn authenticate_expiry_boundary_future_and_empty_token_exact() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        let user = seed_admin_fast(&mut engine, "alice", "password123");
        assert_unauthorized_msg(engine.authenticate(""), "invalid or expired token");
        engine.logout("")?;
        // expires_at == captured now: authenticate's now is >= that, so expired (<=).
        engine
            .db
            .insert_token("boundary-token", &user.id, &now_iso8601())?;
        assert_unauthorized_msg(
            engine.authenticate("boundary-token"),
            "invalid or expired token",
        );
        assert!(engine.db.get_token_user("boundary-token")?.is_none());
        // One hour in the future authenticates and returns the exact seeded user.
        let (secs, millis) = now_unix();
        engine.db.insert_token(
            "future-token",
            &user.id,
            &iso8601_from_unix(secs + 3600, millis),
        )?;
        assert_eq!(engine.authenticate("future-token")?, user);
        Ok(())
    }

    #[test]
    fn authenticate_after_user_deleted_is_unauthorized_exact() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        seed_admin_fast(&mut engine, "root", "password123");
        let viewer = seed_user_fast(&mut engine, "viewer1", "password123", Role::Viewer);
        let issued = engine.issue_login_token(&viewer)?;
        assert_eq!(engine.authenticate(&issued.token)?.username, "viewer1");
        engine.delete_user(&viewer.id)?;
        assert_unauthorized_msg(
            engine.authenticate(&issued.token),
            "invalid or expired token",
        );
        Ok(())
    }

    #[test]
    fn login_and_lookup_trim_and_case_insensitive_exact() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        seed_admin_fast(&mut engine, "alice", "password123");
        match engine.get_user_by_username("  aLiCe  ")? {
            Some((user, _hash)) => assert_eq!(user.username, "alice"),
            None => panic!("expected Some user for padded mixed-case name"),
        }
        assert!(engine.get_user_by_username("")?.is_none());
        assert!(engine.get_user_by_username("alice2")?.is_none());
        let response = engine.login(&LoginRequest {
            username: "  ALICE  ".into(),
            password: "password123".into(),
        })?;
        assert_eq!(response.user.username, "alice");
        assert_unauthorized_msg(
            engine.login(&LoginRequest {
                username: "".into(),
                password: "password123".into(),
            }),
            "invalid username or password",
        );
        Ok(())
    }

    #[test]
    fn list_users_ordering_created_desc_then_id_exact() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        for (id, name, created) in [
            ("user-b", "second", "2024-01-01T00:00:00.000Z"),
            ("user-a", "third", "2024-01-01T00:00:00.000Z"),
            ("user-c", "first", "2024-01-02T00:00:00.000Z"),
        ] {
            let user = User {
                id: id.into(),
                username: name.into(),
                role: Role::Viewer,
                created_at: created.into(),
            };
            engine.db.upsert_user(&user, "hash")?;
        }
        let page = engine.list_users(None, None)?;
        assert_eq!(page.total, 3);
        let ids: Vec<&str> = page.items.iter().map(|u| u.id.as_str()).collect();
        assert_eq!(ids, vec!["user-c", "user-a", "user-b"]);
        let names: Vec<&str> = page.items.iter().map(|u| u.username.as_str()).collect();
        assert_eq!(names, vec!["first", "third", "second"]);
        let middle = engine.list_users(Some(1), Some(1))?;
        assert_eq!(middle.total, 3);
        assert_eq!(middle.items.len(), 1);
        assert_eq!(middle.items[0].id, "user-a");
        assert_eq!(middle.limit, 1);
        assert_eq!(middle.offset, 1);
        Ok(())
    }

    #[test]
    fn iso8601_before_epoch_leap_years_and_extremes_exact() {
        assert_eq!(iso8601_from_unix(-1, 0), "1969-12-31T23:59:59.000Z");
        assert_eq!(iso8601_from_unix(-86_400, 0), "1969-12-31T00:00:00.000Z");
        assert_eq!(iso8601_from_unix(0, 999), "1970-01-01T00:00:00.999Z");
        // 1900 is not a leap year (divisible by 100, not 400): Feb 28 -> Mar 1.
        assert_eq!(
            iso8601_from_unix(-2_203_977_600, 0),
            "1900-02-28T00:00:00.000Z"
        );
        assert_eq!(
            iso8601_from_unix(-2_203_891_200, 0),
            "1900-03-01T00:00:00.000Z"
        );
        // 2000 is a leap year: Feb 29 exists.
        assert_eq!(
            iso8601_from_unix(951_782_400, 0),
            "2000-02-29T00:00:00.000Z"
        );
        assert_eq!(
            iso8601_from_unix(951_868_800, 0),
            "2000-03-01T00:00:00.000Z"
        );
        assert_eq!(
            iso8601_from_unix(-59_042_995_200, 0),
            "0099-01-01T00:00:00.000Z"
        );
        assert_eq!(
            iso8601_from_unix(253_402_300_799, 0),
            "9999-12-31T23:59:59.000Z"
        );
        // Normalization (round-25): millis >= 1000 or year outside 0..=9999
        // falls back to the epoch string instead of widening fields
        // ({millis:03} / {year:04} are minimum widths, which would break the
        // fixed-width lexicographic ordering contract). Internal callers
        // pass subsec_millis() (< 1000) and current-era years, so the
        // fallback is unreachable from production paths.
        assert_eq!(iso8601_from_unix(0, 1000), ISO8601_EPOCH_FALLBACK);
        assert_eq!(iso8601_from_unix(0, 1999), ISO8601_EPOCH_FALLBACK);
        assert_eq!(iso8601_from_unix(0, 999), "1970-01-01T00:00:00.999Z");
        assert_eq!(
            iso8601_from_unix(253_402_300_800, 0),
            ISO8601_EPOCH_FALLBACK
        );
        // Year boundaries: 0000-01-01 and 9999-12-31 are the extreme valid
        // outputs; one second before year 0 falls back.
        assert_eq!(
            iso8601_from_unix(-62_167_219_200, 0),
            "0000-01-01T00:00:00.000Z"
        );
        assert_eq!(
            iso8601_from_unix(253_402_214_400, 0),
            "9999-12-31T00:00:00.000Z"
        );
        assert_eq!(
            iso8601_from_unix(-62_167_219_201, 0),
            ISO8601_EPOCH_FALLBACK
        );
        // 1969 (negative secs, small magnitude) and a pre-epoch 1900 date round-trip.
        assert_eq!(iso8601_from_unix(-1, 999), "1969-12-31T23:59:59.999Z");
        assert_eq!(
            iso8601_from_unix(-2_208_988_800, 0),
            "1900-01-01T00:00:00.000Z"
        );
    }

    #[test]
    fn sync_count_zero_and_u32_max_exact() -> Result<(), EngineError> {
        let mut engine = empty_engine()?;
        // 从未同步：合成读无状态 -> NotFound。
        assert!(matches!(
            engine.get_resource("workspace-sync"),
            Err(EngineError::NotFound(_))
        ));
        assert_eq!(engine.sync_count(0)?, 0);
        let zeroed = engine.get_resource("workspace-sync")?;
        assert_eq!(zeroed.data["instances"], serde_json::json!(0));
        assert_eq!(engine.sync_count(u32::MAX)?, u32::MAX);
        let maxed = engine.get_resource("workspace-sync")?;
        assert_eq!(maxed.data["instances"], serde_json::json!(u32::MAX));
        assert_eq!(maxed.data["instances"], serde_json::json!(4_294_967_295u64));
        // 选 A：专用状态不在通用列表中（显式行为变化，旧语义为 total=1）。
        assert_eq!(maxed.created_at, zeroed.created_at);
        assert_eq!(
            engine.list_resources(Some("workspace"), None, None)?.total,
            0
        );
        assert_eq!(engine.list_resources(None, None, None)?.total, 0);
        Ok(())
    }

    #[test]
    fn round27_register_invalid_duplicate_leaves_original_row_unchanged() -> Result<(), EngineError>
    {
        let mut engine = empty_engine()?;
        let created = engine.register_service(&sample("svc-1"))?;
        assert!(created);
        let before = engine.get_service("svc-1")?;
        // Same id but invalid payloads: Validation, no bool-true, row untouched.
        let mut bad = sample("svc-1");
        bad.name = "  ".into();
        bad.status = ServiceStatus::Degraded;
        assert_validation_msg(engine.register_service(&bad), "name must not be empty");
        assert_eq!(engine.get_service("svc-1")?, before);
        let mut bad2 = sample("svc-1");
        bad2.platforms = vec![];
        bad2.name = "Changed".into();
        assert_validation_msg(
            engine.register_service(&bad2),
            "at least one platform is required",
        );
        assert_eq!(engine.get_service("svc-1")?, before);
        assert_eq!(engine.get_services(None, None, None)?.total, 1);
        Ok(())
    }

    #[test]
    fn round27_seed_admin_existing_viewer_not_promoted_and_password_kept() -> Result<(), EngineError>
    {
        let mut engine = empty_engine()?;
        let viewer = seed_user_fast(&mut engine, "victim", "orig-password", Role::Viewer);
        assert!(!engine.seed_admin("victim", "new-password-123")?);
        assert!(!engine.seed_admin("  VICTIM  ", "new-password-123")?);
        let (stored, _) = engine
            .get_user_by_username("victim")?
            .unwrap_or_else(|| panic!("missing victim"));
        assert_eq!(stored.id, viewer.id);
        assert_eq!(stored.role, Role::Viewer);
        assert_eq!(stored.created_at, viewer.created_at);
        // Original password logs in, seeded replacement does not.
        assert!(engine
            .login(&LoginRequest {
                username: "victim".into(),
                password: "orig-password".into()
            })
            .is_ok());
        assert_unauthorized_msg(
            engine.login(&LoginRequest {
                username: "victim".into(),
                password: "new-password-123".into(),
            }),
            "invalid username or password",
        );
        assert_eq!(engine.list_users(None, None)?.total, 1);
        Ok(())
    }

    #[test]
    fn round27_seed_admin_invalid_password_on_new_name_creates_nothing() -> Result<(), EngineError>
    {
        let mut engine = empty_engine()?;
        assert_validation_msg(
            engine.seed_admin("newadmin", "short"),
            "password must be at least 8 characters",
        );
        assert!(engine.get_user_by_username("newadmin")?.is_none());
        assert_eq!(engine.list_users(None, None)?.total, 0);
        Ok(())
    }

    #[test]
    fn round27_sync_count_overwrites_workspace_preserves_other_resources() -> Result<(), EngineError>
    {
        let mut engine = empty_engine()?;
        engine.upsert_resource(&UpsertResourceRequest {
            id: "other".into(),
            kind: "note".into(),
            data: serde_json::json!({"v": 9}),
        })?;
        assert_eq!(engine.sync_count(7)?, 7);
        let first = engine.get_resource("workspace-sync")?;
        assert_eq!(first.data, serde_json::json!({"instances": 7}));
        assert_eq!(engine.sync_count(3)?, 3);
        let second = engine.get_resource("workspace-sync")?;
        assert_eq!(second.data, serde_json::json!({"instances": 3}));
        assert_eq!(second.id, "workspace-sync");
        assert_eq!(second.kind, "workspace");
        // Same fixed id: created_at preserved across syncs (专用表 upsert 语义)。
        assert_eq!(second.created_at, first.created_at);
        // 选 A：合成行不在通用列表中（显式行为变化）。
        assert_eq!(
            engine.list_resources(Some("workspace"), None, None)?.total,
            0
        );
        assert_eq!(
            engine.get_resource("other")?.data,
            serde_json::json!({"v": 9})
        );
        // 新语义：直接 upsert 同 id 是普通资源，与专用状态互不干扰——
        // upsert 后 get 返回用户数据（普通优先），sync_count 只改专用状态、
        // 不覆盖该普通资源；删除普通资源后合成读恢复专用状态值。
        engine.upsert_resource(&UpsertResourceRequest {
            id: "workspace-sync".into(),
            kind: "workspace".into(),
            data: serde_json::json!({"instances": 99, "extra": true}),
        })?;
        assert_eq!(
            engine.get_resource("workspace-sync")?.data,
            serde_json::json!({"instances": 99, "extra": true})
        );
        assert_eq!(engine.sync_count(5)?, 5);
        // 普通资源优先：sync 不覆盖它，get 仍见 99。
        assert_eq!(
            engine.get_resource("workspace-sync")?.data,
            serde_json::json!({"instances": 99, "extra": true})
        );
        assert_eq!(
            engine.list_resources(Some("workspace"), None, None)?.total,
            1
        );
        engine.delete_resource("workspace-sync")?;
        assert_eq!(
            engine.get_resource("workspace-sync")?.data,
            serde_json::json!({"instances": 5})
        );
        Ok(())
    }

    #[test]
    fn round27_authenticate_after_delete_persists_across_file_reopen() -> Result<(), EngineError> {
        let dir = std::env::temp_dir().join(format!("round27-core-auth-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|e| EngineError::Validation(e.to_string()))?;
        let path = dir.join("auth.db");
        let token;
        {
            let mut engine = CoreEngine::new(&path)?;
            seed_admin_fast(&mut engine, "root", "password123");
            let viewer = seed_user_fast(&mut engine, "viewer1", "password123", Role::Viewer);
            token = engine.issue_login_token(&viewer)?.token;
            assert_eq!(engine.authenticate(&token)?.username, "viewer1");
            engine.delete_user(&viewer.id)?;
        }
        let mut engine = CoreEngine::new(&path)?;
        assert_unauthorized_msg(engine.authenticate(&token), "invalid or expired token");
        // Deleting an already-deleted id is exact NotFound, not Unauthorized.
        assert_not_found_msg(engine.delete_user("viewer1"), "user not found: viewer1");
        assert!(engine
            .login(&LoginRequest {
                username: "viewer1".into(),
                password: "password123".into()
            })
            .is_err());
        Ok(())
    }
}
