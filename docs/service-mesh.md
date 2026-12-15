# Service Mesh API

> 说明：`service-mesh`（crate，位于 `examples/service-mesh/`，仅为仓库目录布局）是三端（web/desktop/mobile）共享的产品业务层，不是可移除的示例切片。本文记录其页面所调用的后端 API。

## 健康检查

```http
GET /health
```

返回：

```json
{ "status": "ok" }
```

## 服务

```http
GET /api/services?category=Finance&limit=20&offset=0
POST /api/services
GET /api/services/{service_id}
```

`ServiceItem` 字段：

| 字段 | 说明 |
|---|---|
| `id` | 64 字符以内 |
| `name` | 120 字符以内，不能为空 |
| `category` | 60 字符以内，不能为空 |
| `platforms` | 最多 8 个，不能为空、有重复；条目不能为空且 ≤32 字符 |
| `status` | `healthy` / `degraded` / `down` / `unknown` |
| `latency_ms` | ≤ 600 000 |
| `description` | ≤ 2048 字符 |

`POST /api/services`：

- 新建返回 `201 Created`，并带 `Location: /api/services/{id}`
- 同 `id` 再次注册更新行并返回 `200 OK`
- 校验失败返回统一错误对象

`GET /api/services/{service_id}` 返回单个服务，不存在返回 `404`。

## 工单

```http
GET  /api/tickets?service_id=svc-auth&status=open&limit=20&offset=0
POST /api/tickets
GET  /api/tickets/{ticket_id}
PATCH /api/tickets/{ticket_id}
```

`CreateTicketRequest`：

| 字段 | 限制 |
|---|---|
| `service_id` | 必填，必须存在 |
| `payload` | 必填，1–4096 字符 |

状态流转：

| 当前 | 允许下一状态 |
|---|---|
| `open` | `in_progress`、`closed` |
| `in_progress` | `resolved`、`closed` |
| `resolved` | `closed` |
| `closed` | 终态 |

重复提交当前状态是幂等的；非法流转返回 `409`；不存在返回 `404`。

## 资源

```http
GET    /api/resources?kind=order&limit=20&offset=0
POST   /api/resources
GET    /api/resources/{resource_id}
DELETE /api/resources/{resource_id}
```

`GenericResource` 字段：`id`（≤64 字符）、`kind`（选择实体类型，≤64 字符，例如 `user`/`order`/`article`）、`data`（任意 JSON 负载，序列化后 ≤65536 字符）、`created_at`、`updated_at`。

`UpsertResourceRequest`：`{ id, kind, data }`。

- `POST /api/resources` 按 `id` 创建或替换，返回 `200 OK` 并带 `Location: /api/resources/{id}`。
- `GET /api/resources/{resource_id}` 不存在返回 `404`；`DELETE` 返回 `204`，不存在返回 `404`。
- 列表支持 `kind` 过滤与 `limit`/`offset` 分页，返回 `Page<GenericResource>`。

## 工作区同步

```http
POST /api/workspace/sync
```

请求体 `SyncCountRequest`：`{ "instances": <u32> }`。服务端将 `{ "instances": N }` 以固定 id `workspace-sync`、kind `workspace` upsert 到 `generic_resources`，并返回已同步实例数 `N`（裸 `u32` JSON）。写操作同样受鉴权约束（`can_write`）。

## 认证与用户管理

### 鉴权配置

- `AUTH_ENABLED`：未设置或非 `0` 时鉴权开启；`AUTH_ENABLED=0` 时全部放行（保留 `beforeAll` 匿名写入等既有行为）。
- `AUTH_ENABLED` 非 `0` 时：除 `/health` 与 `POST /api/auth/login` 外，其余请求需 `Authorization: Bearer <token>`，缺失/无效 `401 unauthorized`。
- 写操作（POST/PATCH/DELETE）需角色 `can_write()`（`operator`/`admin`），否则 `403 forbidden`；`POST /api/auth/logout` 仅需已认证，豁免写权限。
- `/api/users` 的 GET/POST/DELETE 需 `can_manage_users()`（`admin`）。
- `AUTH_ENABLED=0` 时 `GET /api/auth/me` 无/无效 token 返回匿名用户（占位）；`AUTH_ENABLED` 非 `0` 仍要求有效 Bearer。
- `POST /api/auth/login` 不随 `AUTH_ENABLED=0` 关闭，仍校验真实账号。
- CORS 允许 `CONTENT_TYPE` 与 `AUTHORIZATION`。

### 认证路由

```http
POST /api/auth/login     -> 200 LoginResponse；失败 401 unauthorized
POST /api/auth/logout    -> 204（已认证；豁免写权限）
GET  /api/auth/me        -> 200 User
```

`LoginResponse`：`{ token, user, expires_at }`；`User`：`{ id, username, role, created_at }`；`role` = `viewer|operator|admin`。token TTL = `SESSION_TTL_SECONDS`（8h）。

### 用户管理（需 admin）

```http
GET    /api/users?limit=20&offset=0  -> Page<User>
POST   /api/users                     -> 201 User；body CreateUserRequest
DELETE /api/users/{user_id}          -> 204；禁止删除最后一个 admin
```

### 服务端 seed（`crates/server`）

- `SEED_ADMIN_USERNAME` + `SEED_ADMIN_PASSWORD`：启动时 `seed_admin`（幂等；仅两者非空时尝试）；失败只记录不阻断启动。
- `scripts/e2e.sh`：`AUTH_ENABLED=0` + `SEED_ADMIN_USERNAME=admin` + `SEED_ADMIN_PASSWORD=admin-password`。

### 前端 service-mesh

- `Route::Login`（`/login`）；`LoginForm` 使用 `app-shell::LoginScreen`（`FormShell`）+ `Field` + `Notice`。
- 未登录 `RequireAuth` 重定向 `/login`；恢复完成前显示 `加载中…`（`RestoreReady`），避免 `AUTH_ENABLED=0` 匿名恢复竞态。
- token 经 `platform::remember_session` / `recall_session` / `forget_session`，key = `app.session`；启动 `me()` 恢复（有 token 则带 Bearer；无 token 仍尝试，支持 `AUTH_ENABLED=0`）。
- `HttpApiClient::with_token` 自动注入 `Authorization: Bearer`；`ApiError::is_unauthorized()` 401 自动登出回 `/login`。
- 导航栏显示当前用户 + `RoleBadge` + 登出；保留原 Service/Ticket 文案与 E2E 断言。
- `demo` feature：内置 `admin` / `admin-demo-pass` 跳过网络；`AUTH_ENABLED=0` + `demo` 下看板免登录。

## 错误


所有错误统一为：

```json
{
  "error": {
    "code": "not_found",
    "message": "service not found: svc-auth"
  }
}
```

常见 `code` 在 [`README.md`](../README.md) 中列出。
