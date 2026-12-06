# 生产认证检查清单

本文件是**部署检查**，不是新增功能；不改变 `.plan/contract.md` v1。当前本地验证已 `scripts/test.sh` + `scripts/e2e.sh` + `scripts/build.sh` 通过，但**不等于已验证真实生产环境**。

## 必须

- [ ] `AUTH_ENABLED=1`（或**非 `0`**）。默认已开启；**生产不启用 `AUTH_ENABLED=0`**。
- [ ] `AUTH_ENABLED=0` 仅限本地/E2E；不把 E2E env 带入生产；不对外暴露匿名放行实例。
- [ ] 本地可用 `AUTH_ENABLED=1` + 临时 `DATABASE_PATH` + 本地 seed admin 做 smoke；不做真实生产验收。
- [ ] `SEED_ADMIN_USERNAME` + `SEED_ADMIN_PASSWORD` 仅首次植入；用户名 trim 非空、密码非空；使用强密码；长度符合 `MIN/MAX_USERNAME/PASSWORD`。
- [ ] `seed_admin` 幂等；不重复创建；不覆盖已有密码；创建后轮换/收紧部署 env；不记录密码。
- [ ] 生产管理员用 `POST /api/users` 或 seed 创建；角色 `admin`；**不删除最后一个 admin**；`DELETE /api/users/{id}` 需 admin。
- [ ] HTTPS；反向代理正确转发 `Authorization`；不向日志输出 `Authorization`/Bearer token/password。
- [ ] `CORS_ORIGINS` 设为精确前端 origin；不用 `*`；`CONTENT_TYPE` + `AUTHORIZATION` 已放行；方法 `GET/POST/PATCH/DELETE`。
- [ ] `BIND_ADDR` 最小暴露；`DATABASE_PATH` 持久化目录；SQLite 文件备份/恢复；迁移前备份；`*.db`/`*-wal`/`*-shm` 不入库。
- [ ] token TTL `SESSION_TTL_SECONDS=8*60*60`（8h）；logout `POST /api/auth/logout` `204`；`401` 登出；token 不在前端以外泄露；`app.session` 仅存 token。
- [ ] 密码 `pbkdf2-sha256$120000$salt_hex$hash_hex`；不降低 `120_000`；salt UUID；常量时间 verify；不存储明文。
- [ ] `POST /api/auth/login` `200`/`401`；不随 `AUTH_ENABLED=0` 关闭；不向前端泄露用户存在性；`GET /api/auth/me` 生产 `AUTH_ENABLED` 非 `0` 要求有效 Bearer。
- [ ] 写操作 `can_write`；`/api/users` `can_manage_users`；`POST /api/auth/logout` 已认证但豁免 `can_write`；`viewer` 不能写。
- [ ] 日志 `RUST_LOG` 不泄露 secret；不 `RUST_LOG` 请求体；不记录 `CreateUserRequest.password`。
- [ ] `scripts/test.sh`、`scripts/e2e.sh`、`scripts/build.sh`；本地 `justrust`；CI `JUSTRUST=cargo` 或明确可信 `justrust` 安装源；不新增依赖；无 `unsafe`。
- [ ] 不 `push` 未审查 commit；`.plan/` 不混入生产构建；不提交 `.plan/` 除非明确要求；db/secret 不入库。

## 可选但建议

- [ ] `scripts/clean-example.sh` 移除 `examples/service-mesh` 后，确认 `apps/*` 不再依赖 `service_mesh`。
- [ ] `AUTH_ENABLED=1` + `SEED_ADMIN_*` smoke：`/health`、`POST /api/auth/login`、`GET /api/auth/me`、受保护写、admin `/api/users`、`POST /api/auth/logout`。
- [ ] `AUTH_ENABLED=0` 仅在隔离环境 smoke；确认不能被生产继承。
- [ ] Linux/Windows/macOS desktop smoke；Android/iOS 真机；不把 `scripts/build.sh` 当真机 E2E。
- [ ] `justrust check -p desktop-app --all-targets`、`justrust check -p mobile-app`、`justrust check -p web-client --target wasm32-unknown-unknown`。
- [ ] CI artifacts、`scripts/build.sh` server/desktop/web；`wasm32-unknown-unknown`；`cargo fmt --check`；`clippy -D warnings`。

## 本仓库已确认

- `crates/server` 读取 `DATABASE_PATH`、`BIND_ADDR`、`AUTH_ENABLED`、`SEED_ADMIN_USERNAME`、`SEED_ADMIN_PASSWORD`。
- `api-server` 读取 `CORS_ORIGINS`，allow `CONTENT_TYPE` + `AUTHORIZATION`。
- `shared-types::SESSION_TTL_SECONDS=8*60*60`。
- `scripts/test.sh`/`build.sh`/`e2e.sh` 默认 `JUSTRUST=justrust`，CI `JUSTRUST=cargo`。
- `scripts/e2e.sh` `AUTH_ENABLED=0` + seed admin 仅 E2E。
