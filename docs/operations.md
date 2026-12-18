# 运维与可观测性

本文件是运行/排障清单；架构口径见 [`architecture.md`](architecture.md)，认证部署见 [`production-auth.md`](production-auth.md)。

## 端点

| 端点 | 鉴权 | 说明 |
|---|---|---|
| `GET /health` | 免鉴权 | 存活探针，固定返回 `200 {"status":"ok"}` |
| `GET /ready` | 免鉴权 | 就绪探针，执行轻量只读存储探活；正常 `200 {"status":"ok"}`，存储不可用返回 `503 {"error":{"code":"not_ready","message":"storage not ready"}}` |
| `GET /metrics` | 免鉴权（与 `/health` 同级） | Prometheus 文本格式指标；**勿直接暴露公网**，应由网络边界/反向代理隔离 |

说明：`/health`/`/ready`/`/metrics` 与 `POST /api/auth/login` 免鉴权（见 `crates/api-server/src/auth.rs`）；其余业务接口按 `AUTH_ENABLED` 与角色校验。

反向代理建议：

- 对外只转发业务所需路径（`/api/*` 与前端静态资源）；`/metrics` 仅内网/抓取网段可达。
- `/health` 可给 LB 存活检查；`/ready` 给编排/滚动发布就绪检查（存储不可用时返回 503）。
- 代理需转发 `Authorization`；若依赖客户端 IP 限流，只在 `TRUSTED_PROXIES` 配置可信代理 IP。

## 日志

- 使用 `tracing` + `tracing_subscriber`（`server` 入口初始化）。
- 通过 `RUST_LOG` 控制级别（示例：`RUST_LOG=info,api_server=debug`）。
- 不记录 `Authorization`/Bearer token/密码/请求体敏感字段；就绪失败仅记录错误摘要。

## 启动与配置

关键环境变量（完整认证项见 `production-auth.md`）：

- `DATABASE_PATH`：SQLite 文件路径（默认 `services.db`）
- `BIND_ADDR`：监听地址（默认 `127.0.0.1:3000`）
- `CORS_ORIGINS`：允许的前端 origin（逗号分隔，精确匹配；生产不要用 `*`）
- `AUTH_ENABLED` / `SEED_ADMIN_USERNAME` / `SEED_ADMIN_PASSWORD` / `TRUSTED_PROXIES`：见 `production-auth.md`

## 数据与备份

- 存储为 SQLite；备份时同时考虑 `*.db`、`*.db-wal`、`*.db-shm` 一致性（优先在停机或冷备窗口备份，或使用 SQLite 一致快照方式）。
- `*.db`/`*.db-wal`/`*.db-shm` 不入库（`.gitignore` 已覆盖）。
- 迁移前先备份；`purge_expired_tokens` 会在启动时清理过期 token。

备份/恢复示例（停机窗口，按实际路径替换）：

```bash
# 备份（停机后）
install -d backups
cp /var/lib/one/services.db /var/lib/one/services.db-wal /var/lib/one/services.db-shm backups/ 2>/dev/null || true
cp /var/lib/one/services.db backups/services.db.$(date +%Y%m%d%H%M%S)

# 恢复（停机后）
cp backups/services.db.YYYYMMDDHHMMSS /var/lib/one/services.db
rm -f /var/lib/one/services.db-wal /var/lib/one/services.db-shm
```

## 冒烟检查

```bash
# 存活/就绪
curl -sS http://127.0.0.1:3000/health
curl -sS http://127.0.0.1:3000/ready

# 指标（仅内网）
curl -sS http://127.0.0.1:3000/metrics | head
```

认证冒烟见 `scripts/auth-smoke.sh` 与 `docs/production-auth.md`。
