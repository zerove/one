# 生产认证检查清单

本文件是**部署检查**，不是新增功能；架构口径见 [`architecture.md`](architecture.md)。本地验证入口为 `scripts/test.sh` + `scripts/e2e.sh` + `scripts/e2e-auth.sh` + `scripts/build.sh`；本地通过也**不等于已验证真实生产环境**。

## 必须

- [ ] `AUTH_ENABLED=1`（或**非 `0`**）。默认已开启；**生产不启用 `AUTH_ENABLED=0`**。
- [ ] `AUTH_ENABLED=0` 仅限本地/E2E；不把 E2E env 带入生产；不对外暴露匿名放行实例。
- [ ] 本地可用 `AUTH_ENABLED=1` + 临时 `DATABASE_PATH` + 本地 seed admin 做 smoke；不做真实生产验收。
- [ ] `SEED_ADMIN_USERNAME` + `SEED_ADMIN_PASSWORD` 仅首次植入；用户名 trim 非空、密码非空；使用强密码；长度符合 `MIN/MAX_USERNAME/PASSWORD`。
- [ ] `seed_admin` 幂等；不重复创建；不覆盖已有密码；创建后轮换/收紧部署 env；不记录密码。

最小生产配置示例（按实际部署替换）：

```bash
export AUTH_ENABLED=1
export BIND_ADDR=127.0.0.1:3000
export DATABASE_PATH=/var/lib/one/services.db
export CORS_ORIGINS=https://console.example.com
# 仅当请求经可信反向代理且需要按客户端 IP 限流时设置；填代理自身 IP，不填公网客户端 IP
export TRUSTED_PROXIES=127.0.0.1
# 首次启动植入管理员后轮换/移除
export SEED_ADMIN_USERNAME=admin
export SEED_ADMIN_PASSWORD='change-me-to-a-strong-password'
```
- [ ] 生产管理员用 `POST /api/users` 或 seed 创建；角色 `admin`；**不删除最后一个 admin**；`DELETE /api/users/{id}` 需 admin。
- [ ] HTTPS；反向代理正确转发 `Authorization`；不向日志输出 `Authorization`/Bearer token/password。
- [ ] `CORS_ORIGINS` 设为精确前端 origin；不用 `*`；`CONTENT_TYPE` + `AUTHORIZATION` 已放行；方法 `GET/POST/PATCH/DELETE`。
- [ ] 反向代理场景显式设置 `TRUSTED_PROXIES`（逗号分隔的可信代理 IP）；默认空表示不信任任何 `X-Forwarded-For`/`X-Real-IP`，只有直连对端命中列表时才采信转发头（首跳 IP）；不要把公网客户端地址填进该列表。
- [ ] `BIND_ADDR` 最小暴露；`DATABASE_PATH` 持久化目录；SQLite 文件备份/恢复；迁移前备份；`*.db`/`*-wal`/`*-shm` 不入库。
- [ ] token TTL `SESSION_TTL_SECONDS=8*60*60`（8h）；logout `POST /api/auth/logout` `204`；`401` 登出；token 不在前端以外泄露；`app.session` 仅存 token。
- [ ] 密码 `pbkdf2-sha256$600000$salt_hex$hash_hex`；不降低 `600_000`；接受区间 `1_000..=2_000_000`（越界编码在校验前拒绝）；salt UUID；常量时间 verify；旧低迭代哈希在登录成功后 rehash；不存储明文。
- [ ] 登录失败限流按 `来源 IP + 用户名`（5 分钟 10 次失败即 429，判定在 PBKDF2 之前），活跃 key 硬上限 1024；仅本进程有效，多实例需在网关另做限流。
- [ ] `POST /api/auth/login` `200`/`401`；不随 `AUTH_ENABLED=0` 关闭；不向前端泄露用户存在性；`GET /api/auth/me` 生产 `AUTH_ENABLED` 非 `0` 要求有效 Bearer。
- [ ] 写操作 `can_write`；`/api/users` `can_manage_users`；`POST /api/auth/logout` 已认证但豁免 `can_write`；`viewer` 不能写。
- [ ] 日志 `RUST_LOG` 不泄露 secret；不 `RUST_LOG` 请求体；不记录 `CreateUserRequest.password`。
- [ ] `scripts/test.sh`、`scripts/e2e.sh`、`scripts/e2e-auth.sh`、`scripts/supply-chain.sh`、`scripts/build.sh`；本地 `justrust`；CI `JUSTRUST=cargo` 或明确可信 `justrust` 安装源；不新增依赖；无 `unsafe`。
- [ ] 启动时已清理过期 token（`purge_expired_tokens`）；CLI token 文件 `0600`、目录 `0700` 原子写；平台状态文件 `0600`、目录 `0700` 原子写。
- [ ] 不 `push` 未审查 commit；`.plan/` 不混入生产构建；不提交 `.plan/` 除非明确要求；db/secret 不入库。

## 可选但建议

- [ ] 替换业务层按 README「如何替换业务层」逐步执行，同步三端依赖与 workspace 配置；`scripts/clean-example.sh` 是默认拒绝执行的历史脚本，不再用于一键净化。
- [ ] `AUTH_ENABLED=1` + `SEED_ADMIN_*` smoke：`/health`、`POST /api/auth/login`、`GET /api/auth/me`、受保护写、admin `/api/users`、`POST /api/auth/logout`。
- [ ] `AUTH_ENABLED=0` 仅在隔离环境 smoke；确认不能被生产继承。
- [ ] Linux/Windows/macOS desktop smoke；Android/iOS 真机；不把 `scripts/build.sh` 当真机 E2E。
- [ ] `justrust check -p desktop-app --all-targets --locked`、`justrust check -p mobile-app --locked`、`justrust check -p web-client --target wasm32-unknown-unknown --locked`。
- [ ] CI artifacts、`scripts/build.sh` server/desktop/web；`wasm32-unknown-unknown`；`cargo fmt --check`；`clippy -D warnings`。

## 本仓库已确认

- `crates/server` 读取 `DATABASE_PATH`、`BIND_ADDR`、`AUTH_ENABLED`、`TRUSTED_PROXIES`、`SEED_ADMIN_USERNAME`、`SEED_ADMIN_PASSWORD`。
- `api-server` 读取 `CORS_ORIGINS`，allow `CONTENT_TYPE` + `AUTHORIZATION`。
- `shared-types::SESSION_TTL_SECONDS=8*60*60`。
- `scripts/test.sh`/`build.sh`/`e2e.sh` 默认 `JUSTRUST=justrust`，CI `JUSTRUST=cargo`。
- `scripts/e2e.sh` `AUTH_ENABLED=0` + seed admin 仅 E2E；`scripts/e2e-auth.sh` 用独立临时库与端口（3100/9110）跑 `AUTH_ENABLED=1` 真实鉴权 E2E。
