# P0 性能基线（实测草案，不改业务代码）

> 日期：2026-12-24（本地采集）  
> 目的：为“100x 提速”建立可复现基线与瓶颈证据。**本阶段不修改业务代码。**  
> 环境限制：本机负载较高；无 `wrk/oha/vegeta`，使用 `hyperfine` + Python `urllib` 简易并发脚本；结果为低保真基线，用于定位数量级，不作为最终性能承诺。

## 1. 产物/规模基线（静态证据）

- Workspace 代码规模：`crates/*/src/**/*.rs` 合计约 30,165 行（`wc -l`）。
- Web release 产物目录：`target/dx/web-client/release/web/public` 约 338M（**历史 hash 资产累积**，非单次下载量）。
- 当前 wasm 资产（单文件）：约 3.0MB（`web-client_bg-*.wasm`，`ls -lh target/dx/web-client/release/web/public/wasm/`）。
- 已有二进制：`target/release/server` 6.3M（2025-12-17 构建），`target/debug/server` 83M。

## 2. 运行时基线（本地，release server）

启动方式（临时 DB、关闭鉴权，仅测 CRUD/健康路径）：

```bash
AUTH_ENABLED=0 DATABASE_PATH=/tmp/opencode/one-perf/services.db \
  BIND_ADDR=127.0.0.1:31999 RUST_LOG=warn ./target/release/server
```

数据：50 个 services，200 个 tickets（通过 HTTP POST 写入）。

### 2.1 单请求延迟（Python urllib，同进程循环，warmup 50，n=200）

| 端点 | p50 (ms) | p95 (ms) | p99 (ms) | mean (ms) |
|---|---:|---:|---:|---:|
| `GET /health` | 1.87 | 3.87 | 5.68 | 2.13 |
| `GET /api/services?limit=20&offset=0` | 2.42 | 4.27 | 5.42 | 2.67 |
| `GET /api/tickets?limit=20&offset=0` | 2.49 | 4.83 | 6.95 | 2.82 |
| `GET /api/resources?limit=20&offset=0` | 2.62 | 4.69 | 6.46 | 2.93 |

说明：包含本机 loopback + HTTP 解析 + JSON 序列化 + SQLite 查询；不含 TLS/外网。

### 2.2 并发基线（Python 线程 + urllib，total=400，低保真）

| 端点 | 并发 | RPS | p50 (ms) | p95 (ms) | p99 (ms) |
|---|---:|---:|---:|---:|---:|
| `/health` | 1 | 458 | 1.83 | 3.68 | 8.05 |
| `/health` | 8 | 650 | 11.70 | 19.73 | 24.40 |
| `/health` | 32 | 658 | 41.64 | 71.21 | 94.08 |
| `/api/services?limit=20&offset=0` | 1 | 407 | 2.24 | 3.74 | 4.93 |
| `/api/services?limit=20&offset=0` | 8 | 664 | 11.43 | 18.34 | 24.01 |
| `/api/services?limit=20&offset=0` | 32 | 629 | 42.53 | 77.36 | 95.13 |

观察：并发升高时 RPS 基本不再增长（~630-660），尾延迟急剧上升。该结果受 Python 负载器/本机负载影响，**不能单独归因为服务端**；但与代码结构一致（见下）。

### 2.3 hyperfine（含 curl 进程启动开销，仅参考）

- health：mean 29.4ms ± 21.2ms（100 runs，含进程启动）
- list services：mean 30.1ms ± 20.1ms（100 runs，含进程启动）

## 3. 代码级瓶颈证据（第一性原理）

1. **全局串行 DB 执行面（核心瓶颈）**
   - `crates/api-server/src/handlers.rs:276-295`：`run_blocking` 对 `Arc<Mutex<CoreEngine>>` 加锁，所有 DB 操作串行。
   - `crates/api-server/src/lib.rs:115-170`：`AppState` 持单 `engine` + 单 `login_limiter`/`metrics`；无读写分离/连接池。
   - `crates/core-engine/src/lib.rs`：`CoreEngine` 包单 `Database`；读接口也经 `&mut`/全局锁路径进入。
   - `crates/storage-db/src/lib.rs:236-252`：单 `rusqlite::Connection`，WAL+NORMAL 已开启，但单连接使 WAL 多读并发无法发挥。

2. **鉴权放大**
   - `crates/api-server/src/auth.rs`：受保护请求先 `run_blocking(... authenticate ...)` 查 token，再进入业务 handler 的 `run_blocking`；两次都排同一把全局锁。

3. **查询形态**
   - 列表接口普遍 COUNT + SELECT（`storage-db` list_*）；分页越深 offset 成本越高。
   - `EXPLAIN QUERY PLAN`（本次临时 DB）显示主要索引命中：
     - services count/list：`idx_service_items_category` / `idx_service_items_name`
     - tickets count/list：`sqlite_autoindex_service_tickets_1` / `idx_service_tickets_created`

4. **前端首屏路径**
   - `apps/web-client/src/main.rs`：Dioxus CSR `launch(Root)`。
   - `crates/service-mesh/src/services.rs`：页面 mount 后 `use_future` 拉取数据（JS/WASM 就绪后才发请求）。
   - wasm 约 3.0MB；对管理后台简单页面偏重（“可用前等待”放大）。

5. **构建/迭代成本（非运行时）**
   - `Cargo.toml` 为 core-engine/sha2 等在 dev/test 设较高 opt-level（保证 PBKDF2 测试可跑，正确性优先）。
   - `justrust` habit 显示 `ui-components`/`service-mesh` 高频全量重编译。

## 4. 100x 判定（诚实口径）

- **单请求延迟 100x（2.5ms -> 0.025ms）**：不现实（HTTP/JSON/DB/调度成本下限）。
- **并发读吞吐/尾延迟 100x（排队消除后）**：有可能在读多负载达成数量级提升；前提是去全局锁 + 读池化 + auth 缓存。
- **首屏感知 100x**：在慢网/中低端设备上可通过“壳先到（HTML/缓存）+ 数据后补”实现感知数量级改善；需用 FCP/LCP 指标定义。

## 5. 优化路线（按优先级）

### P0（必须先补齐）
- 用 `oha`/`wrk` 在安静机器上复测（1/8/32/128 并发，鉴权开/关，混合读写）。
- 记录 CPU/内存、sqlite busy、锁等待、请求排队时间。
- 前端测 Lighthouse 冷/热缓存（FCP/LCP/TTI/wasm 下载编译）。

### P1（后端最大杠杆）
- 读写分离：写串行（单写连接/短事务），读并发（WAL 读池）。
- 去掉 handlers/auth 的全局 `Mutex<CoreEngine>`；按操作类型取连接。
- 验证：并发读 RPS、p99、正确性回归（`scripts/test.sh`/CI）。

### P2（协议/路径）
- token 校验缓存（TTL + 登出失效）。
- 列表 `limit+1` 可选替代 count（需契约评估）；深分页 keyset。
- 响应压缩、缓存头、条件请求（不破坏 API 契约）。

### P3（前端）
- 清理发布产物历史 hash；确保 CDN 压缩与长缓存。
- 路由/组件懒加载，降低首包；评估预渲染/SSR 壳。
- 验证：wasm 体积、FCP/LCP、弱网首屏。

## 6. 复现命令（本次）

```bash
# 启动（临时 DB）
AUTH_ENABLED=0 DATABASE_PATH=/tmp/opencode/one-perf/services.db \
  BIND_ADDR=127.0.0.1:31999 RUST_LOG=warn ./target/release/server

# 查询计划
sqlite3 /tmp/opencode/one-perf/services.db "EXPLAIN QUERY PLAN SELECT COUNT(*) FROM service_items;"
sqlite3 /tmp/opencode/one-perf/services.db "EXPLAIN QUERY PLAN SELECT id,name,category,platforms,status,latency_ms,description FROM service_items ORDER BY name COLLATE NOCASE, id LIMIT 20 OFFSET 0;"
```

## 7. 结论

当前系统单请求本地延迟已是毫秒级，但**并发能力被架构性串行化**（单连接 + 全局互斥 + 每请求鉴权查库）。若目标是“业务系统在真实并发下快 100 倍”，优先做 P1/P2（去串行、去重复鉴权 DB 查、读池化），并用 P0 基准严格验收；前端 100x 需按“首屏感知指标”定义并通过交付模型优化实现。

## 8. 已落地的最小优化切片（后续待复测）

> 2026-12-24，本地代码已实现但未作为最终完成声明（需全量门禁+CI/ADG）。

- **P2 鉴权缓存（已落地）**：`api-server` 对 bearer token 认证结果做有界内存缓存（带 `expires_at` 校验）；命中时跳过 DB 认证查询。`logout`/删除用户时主动失效缓存。目的：消除“每个受保护请求一次 auth DB 查询 + 全局锁排队”。
- **P1 读写分离最小版（已落地）**：`AppState` 支持独立读连接池（server 启动注入 4 个只读连接，WAL）；读接口（services/tickets/resources 列表与详情、readiness、`list_users`）走读池；鉴权热路径改用只读认证（不在读路径删除过期 token）。写接口仍走写锁。目的：让读并发不再被单写锁/单连接完全串行。
- **未完成（下一步）**：并发压测复测（同 P0 方法/更高保真）；写路径与登录路径排队优化；列表 count/分页策略；前端 wasm/首屏交付优化；全量 `scripts/test.sh` 与 CI/ADG。

## 9. 追加小优化（2026-12-24）

- `storage-db` 列表查询：当 `count == 0` 或 `offset >= total` 时跳过列表 SQL（减少 1 次查询与语句准备）。语义不变（仍返回准确 `total/limit/offset`）。
- 验证：`justrust test -p storage-db -p core-engine -p api-server` 通过，`bash scripts/test.sh` 通过。
- 仍未完成：安静机器同口径 A/B 压测；100x 目标未证明。

## 10. 追加小优化（2026-12-25）

- `server`：新增 `READ_POOL_SIZE`（默认 4，范围 1..=16，非法值回退默认）用于控制只读 SQLite 连接池大小；默认行为不变。
- 验证：`justrust check/test -p server` 通过，`bash scripts/test.sh` 通过。

## 11. 可复现 A/B 采样模板（待安静机器执行）

脚本：`scripts/perf-bench.sh`

建议同机同参数前后各跑 3 轮，取中位数：

```bash
# 构建待测版本
cargo build -p server --release

# AUTH=0
AUTH_ENABLED=0 CONCURRENCIES='1 8 32 128' REQUESTS=800 OUT_CSV=/tmp/opencode/perf-auth0.csv \
  ./scripts/perf-bench.sh

# AUTH=1（需要 seed）
AUTH_ENABLED=1 SEED_ADMIN_USERNAME=admin SEED_ADMIN_PASSWORD=Password123 \
  CONCURRENCIES='1 8 32 128' REQUESTS=800 OUT_CSV=/tmp/opencode/perf-auth1.csv \
  ./scripts/perf-bench.sh
```

记录字段：commit、二进制路径/构建时间、机器负载、DB 规格、`rps/p50/p95/p99`。未满足该口径前不宣称 100x。

## 12. 前端产物体积基线（P3，2026-12-25 本地快照）

- `target/wasm32-unknown-unknown/wasm-release/web-client.wasm`: 5.9M（文件时间 2025-12-24，本地现存产物，非本次重建）
- `target/wasm32-unknown-unknown/wasm-dev/web-client.wasm`: 80M（参考）
- 说明：该数字用于定位首屏体感瓶颈量级；正式基线应由 CI/同机 `dx build --release --platform web` 产物复核。

## 13. 调参与记录清单（下一轮 A/B）

- `READ_POOL_SIZE`：默认 4，范围 1..=16；按 1/4/8/16 压测读并发与 p99。
- `TOKEN_PURGE_INTERVAL_SECS`：默认 900，范围 60..=86400；确认后台清理不引入写锁尖刺。
- 列表缓存：services/tickets/resources 默认 TTL=3s、容量=256（进程内）；可用 `LIST_CACHE_TTL_SECS`（1..=300）/`LIST_CACHE_CAPACITY`（1..=10000）调参。观察 `/metrics` 的 `one_*_cache_hits_total/misses_total`，命中率低或一致性不满足时再调。
- 每轮记录：commit、二进制、机器负载、DB、AUTH 开关、并发、RPS、p50/p95/p99、CPU、缓存命中率。

## 14. 低保真 smoke 采样（2026-12-26，本机）

- 命令：`AUTH_ENABLED=0 CONCURRENCIES='1 8' REQUESTS=80 BASE_URL=http://127.0.0.1:31996 OUT_CSV=/tmp/opencode/perf-smoke-2.csv ./scripts/perf-bench.sh`
- 环境：本机高负载、非安静机器、Python 线程压测；仅 smoke，不作为 100x 证据。

| path | c | n | rps | p50 | p95 | p99 |
|---|---:|---:|---:|---:|---:|---:|
| /health | 1 | 80 | 1041.19 | 0.92ms | 1.23ms | 1.65ms |
| /health | 8 | 80 | 1196.95 | 6.09ms | 10.53ms | 11.39ms |
| /api/services?limit=20&offset=0 | 1 | 80 | 690.98 | 1.37ms | 1.87ms | 3.85ms |
| /api/services?limit=20&offset=0 | 8 | 80 | 1016.72 | 6.80ms | 12.90ms | 15.83ms |
| /api/tickets?limit=20&offset=0 | 1 | 80 | 763.88 | 1.27ms | 1.57ms | 1.65ms |
| /api/tickets?limit=20&offset=0 | 8 | 80 | 1208.67 | 5.73ms | 10.46ms | 12.66ms |

## 15. Web wasm 压缩体积基线（2026-12-26，本地现存产物）

- 文件：`target/wasm32-unknown-unknown/wasm-release/web-client.wasm`（2025-12-24，本地现存产物，非本次重建）
- raw: 6100146 bytes (5.9M)
- gzip: 1308175 bytes (1.3M)
- brotli: 901659 bytes (0.9M)

说明：部署侧若启用 Brotli/gzip + 长缓存，首屏传输体积可显著低于 raw wasm；正式数字需由同口径 release 构建复核。

## 16. 低保真同口径采样（2026-12-26，本机，debug binary）

- 提交：`80d3900`（本地工作树同提交，dirty 仅文档记录时）
- 命令：
  - `AUTH_ENABLED=0 BIN=./target/debug/server CONCURRENCIES='1 8 32 128' REQUESTS=200 BASE_URL=http://127.0.0.1:31999 OUT_CSV=/tmp/opencode/perf-auth0.csv ./scripts/perf-bench.sh`
  - `AUTH_ENABLED=1 BIN=./target/debug/server CONCURRENCIES='1 8 32 128' REQUESTS=200 BASE_URL=http://127.0.0.1:31999 OUT_CSV=/tmp/opencode/perf-auth1.csv ./scripts/perf-bench.sh`
- 环境：Linux 8 核，本次记录时 load average `0.70, 0.90, 0.94`（非安静专用机）；debug binary（非 release）；Python 线程压测脚本。**仅供当前机器回归参考，不作为 100x 证据，不可与 release/安静机数字直接比较。**

### AUTH_ENABLED=0

| path | c | n | rps | p50 | p95 | p99 |
|---|---:|---:|---:|---:|---:|---:|
| /health | 1 | 200 | 556.13 | 1.78ms | 2.47ms | 2.94ms |
| /health | 8 | 200 | 829.08 | 8.85ms | 15.92ms | 19.27ms |
| /health | 32 | 200 | 762.26 | 31.50ms | 63.60ms | 77.00ms |
| /health | 128 | 200 | 594.41 | 37.78ms | 76.34ms | 109.76ms |
| /api/services?limit=20&offset=0 | 1 | 200 | 443.17 | 2.23ms | 2.57ms | 2.84ms |
| /api/services?limit=20&offset=0 | 8 | 200 | 809.12 | 9.17ms | 15.33ms | 18.43ms |
| /api/services?limit=20&offset=0 | 32 | 200 | 680.35 | 32.30ms | 64.88ms | 84.74ms |
| /api/services?limit=20&offset=0 | 128 | 200 | 530.16 | 41.97ms | 83.31ms | 100.14ms |
| /api/tickets?limit=20&offset=0 | 1 | 200 | 386.08 | 2.55ms | 3.14ms | 3.60ms |
| /api/tickets?limit=20&offset=0 | 8 | 200 | 763.28 | 9.79ms | 16.75ms | 22.21ms |
| /api/tickets?limit=20&offset=0 | 32 | 200 | 600.74 | 38.05ms | 75.73ms | 101.73ms |
| /api/tickets?limit=20&offset=0 | 128 | 200 | 484.53 | 43.26ms | 83.16ms | 99.87ms |

### AUTH_ENABLED=1

| path | c | n | rps | p50 | p95 | p99 |
|---|---:|---:|---:|---:|---:|---:|
| /health | 1 | 200 | 595.36 | 1.65ms | 1.95ms | 2.27ms |
| /health | 8 | 200 | 833.39 | 8.65ms | 15.88ms | 17.82ms |
| /health | 32 | 200 | 697.95 | 32.26ms | 62.92ms | 78.40ms |
| /health | 128 | 200 | 642.84 | 34.23ms | 77.99ms | 97.52ms |
| /api/services?limit=20&offset=0 | 1 | 200 | 414.16 | 2.33ms | 2.93ms | 3.38ms |
| /api/services?limit=20&offset=0 | 8 | 200 | 869.31 | 8.66ms | 13.59ms | 15.56ms |
| /api/services?limit=20&offset=0 | 32 | 200 | 767.91 | 31.40ms | 61.08ms | 73.75ms |
| /api/services?limit=20&offset=0 | 128 | 200 | 606.06 | 34.30ms | 67.45ms | 85.69ms |
| /api/tickets?limit=20&offset=0 | 1 | 200 | 450.75 | 2.19ms | 2.60ms | 3.13ms |
| /api/tickets?limit=20&offset=0 | 8 | 200 | 919.18 | 8.23ms | 13.05ms | 17.01ms |
| /api/tickets?limit=20&offset=0 | 32 | 200 | 683.31 | 36.38ms | 67.80ms | 80.02ms |
| /api/tickets?limit=20&offset=0 | 128 | 200 | 609.97 | 39.69ms | 81.54ms | 107.83ms |

### 缓存命中率快照（同机手工采样）

- 场景：每个列表端点预热后重复请求 50 次（`/api/services`、`/api/tickets`、`/api/resources`，limit=20 offset=0）。
- `/metrics` 计数：`one_services_cache_hits_total=49 misses_total=1`；`one_tickets_cache_hits_total=49 misses_total=1`；`one_resources_cache_hits_total=49 misses_total=1`。
- 含义：重复同 key 列表读命中率高；该结果不代表真实混合流量命中率。

### 结论（谨慎）

- 本轮数据**不能证明 100x**（无安静机、无 release 二进制、无前后版本同机 A/B 对照、无 256 并发/长压）。
- 观察：在该低保真样本中，`AUTH_ENABLED=1` 与 `AUTH_ENABLED=0` 的列表接口 RPS/p95 未出现明显劣化（有波动，可能受机器噪声影响）；缓存命中路径可工作。
- 下一步仍应按第 11 节在安静机器补齐 release A/B（含 256 并发、3 轮中位数、CPU/负载/DB 大小/指标快照）。

## 17. 最小可运行 MVP 烟测（2026-12-26，本机）

- 目标：验证“最小可运行 + 可观测”链路，不作为性能证据。
- 流程（AUTH_ENABLED=1，debug binary）：`POST /api/auth/login` -> `GET /api/services?limit=20&offset=0` -> `GET /api/tickets?limit=20&offset=0` -> `GET /metrics`。
- 结果：均返回 200；`/metrics` 显示 `one_auth_cache_hits_total=1 misses_total=1`、`one_services_cache_misses_total=1`、`one_tickets_cache_misses_total=1`（符合预期：首次鉴权 miss+写入缓存，第二次鉴权 hit；列表首次 miss）。
- 脚本增强：`scripts/perf-bench.sh` 现会在压测后输出 `one_*_cache_hits_total/misses_total` 快照，便于安静机 A/B 记录。
- 多轮中位数：`scripts/perf-bench-rounds.sh`（`ROUNDS=3 ... ./scripts/perf-bench-rounds.sh`）会输出逐轮结果与中位数 CSV。
- `perf-bench-rounds.sh` 还会写入 `*-meta.txt`（时间/commit/bin/参数/loadavg）、每轮日志和 `*-summary.md`（Markdown 表）。


## 18. 本机 release binary 3 轮中位数采样（2026-12-26，非安静机/非 A/B）

- 提交：`799f826`
- 二进制：`target/release/server`（release）
- 命令（每组 3 轮）：
  - `AUTH_ENABLED=0 BIN=./target/release/server CONCURRENCIES='1 8 32 128 256' REQUESTS=300 BASE_URL=http://127.0.0.1:31999 OUT_CSV=/tmp/opencode/perf-rN-auth0.csv ./scripts/perf-bench.sh`
  - `AUTH_ENABLED=1 BIN=./target/release/server CONCURRENCIES='1 8 32 128 256' REQUESTS=300 BASE_URL=http://127.0.0.1:31999 OUT_CSV=/tmp/opencode/perf-rN-auth1.csv ./scripts/perf-bench.sh`
- 环境：Linux 8 核，本机开发机（非安静专用机）；Python 线程压测；同提交自对照，**不是前后版本 A/B**。**不作为 100x 证据**。

### AUTH_ENABLED=0（3 轮中位数）

| path | c | n | rps | p50 | p95 | p99 |
|---|---:|---:|---:|---:|---:|---:|
| /health | 1 | 200 | 738.91 | 1.31ms | 1.74ms | 1.86ms |
| /health | 8 | 300 | 800.38 | 9.60ms | 15.88ms | 18.58ms |
| /health | 32 | 300 | 707.15 | 35.77ms | 70.63ms | 86.89ms |
| /health | 128 | 300 | 623.66 | 43.66ms | 90.48ms | 119.40ms |
| /health | 256 | 300 | 586.67 | 44.98ms | 92.17ms | 113.56ms |
| /api/services?limit=20&offset=0 | 1 | 200 | 551.77 | 1.75ms | 2.34ms | 2.65ms |
| /api/services?limit=20&offset=0 | 8 | 300 | 802.78 | 9.49ms | 15.56ms | 18.59ms |
| /api/services?limit=20&offset=0 | 32 | 300 | 749.27 | 36.55ms | 65.96ms | 88.97ms |
| /api/services?limit=20&offset=0 | 128 | 300 | 627.92 | 45.54ms | 93.57ms | 114.68ms |
| /api/services?limit=20&offset=0 | 256 | 300 | 616.82 | 42.74ms | 80.76ms | 104.13ms |
| /api/tickets?limit=20&offset=0 | 1 | 200 | 539.34 | 1.79ms | 2.46ms | 3.24ms |
| /api/tickets?limit=20&offset=0 | 8 | 300 | 805.83 | 9.23ms | 16.16ms | 18.79ms |
| /api/tickets?limit=20&offset=0 | 32 | 300 | 711.21 | 37.60ms | 64.82ms | 84.42ms |
| /api/tickets?limit=20&offset=0 | 128 | 300 | 674.37 | 40.67ms | 83.96ms | 103.29ms |
| /api/tickets?limit=20&offset=0 | 256 | 300 | 593.67 | 41.99ms | 95.68ms | 117.88ms |

### AUTH_ENABLED=1（3 轮中位数）

| path | c | n | rps | p50 | p95 | p99 |
|---|---:|---:|---:|---:|---:|---:|
| /health | 1 | 200 | 747.58 | 1.32ms | 1.54ms | 1.68ms |
| /health | 8 | 300 | 869.65 | 8.49ms | 14.78ms | 18.44ms |
| /health | 32 | 300 | 733.31 | 34.42ms | 66.38ms | 81.27ms |
| /health | 128 | 300 | 673.14 | 40.29ms | 83.64ms | 105.95ms |
| /health | 256 | 300 | 584.71 | 44.07ms | 88.44ms | 113.25ms |
| /api/services?limit=20&offset=0 | 1 | 200 | 628.11 | 1.55ms | 1.85ms | 2.47ms |
| /api/services?limit=20&offset=0 | 8 | 300 | 773.64 | 9.57ms | 16.81ms | 21.11ms |
| /api/services?limit=20&offset=0 | 32 | 300 | 703.15 | 36.06ms | 66.65ms | 86.03ms |
| /api/services?limit=20&offset=0 | 128 | 300 | 580.66 | 43.71ms | 92.10ms | 119.14ms |
| /api/services?limit=20&offset=0 | 256 | 300 | 563.12 | 45.19ms | 91.10ms | 121.62ms |
| /api/tickets?limit=20&offset=0 | 1 | 200 | 589.07 | 1.66ms | 2.09ms | 2.71ms |
| /api/tickets?limit=20&offset=0 | 8 | 300 | 743.24 | 10.11ms | 17.25ms | 20.98ms |
| /api/tickets?limit=20&offset=0 | 32 | 300 | 718.72 | 34.76ms | 65.25ms | 81.83ms |
| /api/tickets?limit=20&offset=0 | 128 | 300 | 649.89 | 42.51ms | 87.77ms | 115.45ms |
| /api/tickets?limit=20&offset=0 | 256 | 300 | 634.42 | 39.61ms | 80.46ms | 99.87ms |

### 观测

- 每轮 `/metrics` 快照（脚本末尾）：AUTH=0 时 `auth_cache` 0/0；AUTH=1 时 `one_auth_cache_hits_total=3149 misses_total=1`；列表缓存均为 `hits=1449 misses=1`（services/tickets）。
- 含义：在该重复读场景下鉴权/列表缓存命中路径生效；不代表混合真实流量。

### 结论（谨慎）

- **仍不能宣称 100x**：无安静机、无前后版本同机 A/B、无生产形态压测工具/长压；本轮仅提供 release binary 的本机参考基线。
- 该基线可用于后续同机同脚本回归对照；若要决策“是否继续后端优化”，应先补齐第 11 节要求的安静机 A/B。

## 19. 本机 release binary 3 轮中位数采样（2026-12-28，HEAD=6dcdd76，高负载/非 A/B）

- 提交：`6dcdd76`
- 二进制：`target/release/server`（release）
- 命令：
  - `ROUNDS=3 AUTH_ENABLED=0 BIN=./target/release/server CONCURRENCIES='1 8 32 128 256' REQUESTS=300 OUT_CSV=/tmp/opencode/perf-head-auth0.csv ./scripts/perf-bench-rounds.sh`
  - `ROUNDS=3 AUTH_ENABLED=1 BIN=./target/release/server CONCURRENCIES='1 8 32 128 256' REQUESTS=300 OUT_CSV=/tmp/opencode/perf-head-auth1.csv ./scripts/perf-bench-rounds.sh`
- 环境：Linux 8 核，**高负载**（loadavg 记录：AUTH0 `5.57 10.71 8.13`，AUTH1 `4.89 9.79 7.94`）；非安静专用机；同提交自对照，非前后版本 A/B。**不作为 100x 证据。**

### AUTH_ENABLED=0（3 轮中位数）

| path | c | n | rps | p50 | p95 | p99 |
|---|---:|---:|---:|---:|---:|---:|
| /health | 1 | 200 | 386.08 | 2.37ms | 4.18ms | 5.00ms |
| /health | 8 | 300 | 557.36 | 13.34ms | 24.21ms | 30.32ms |
| /health | 32 | 300 | 514.55 | 47.54ms | 98.15ms | 110.05ms |
| /health | 128 | 300 | 486.84 | 54.80ms | 120.43ms | 159.94ms |
| /health | 256 | 300 | 450.94 | 51.97ms | 114.40ms | 158.99ms |
| /api/services?limit=20&offset=0 | 1 | 200 | 429.38 | 2.18ms | 3.35ms | 4.91ms |
| /api/services?limit=20&offset=0 | 8 | 300 | 576.33 | 12.95ms | 22.37ms | 28.69ms |
| /api/services?limit=20&offset=0 | 32 | 300 | 513.35 | 46.37ms | 91.08ms | 107.71ms |
| /api/services?limit=20&offset=0 | 128 | 300 | 468.07 | 59.54ms | 156.04ms | 202.54ms |
| /api/services?limit=20&offset=0 | 256 | 300 | 449.19 | 55.02ms | 115.18ms | 162.89ms |
| /api/tickets?limit=20&offset=0 | 1 | 200 | 396.27 | 2.34ms | 3.64ms | 4.74ms |
| /api/tickets?limit=20&offset=0 | 8 | 300 | 580.91 | 12.90ms | 22.41ms | 25.70ms |
| /api/tickets?limit=20&offset=0 | 32 | 300 | 514.39 | 49.58ms | 93.89ms | 117.85ms |
| /api/tickets?limit=20&offset=0 | 128 | 300 | 465.97 | 58.97ms | 140.37ms | 168.90ms |
| /api/tickets?limit=20&offset=0 | 256 | 300 | 439.48 | 55.04ms | 112.51ms | 143.95ms |

### AUTH_ENABLED=1（3 轮中位数）

| path | c | n | rps | p50 | p95 | p99 |
|---|---:|---:|---:|---:|---:|---:|
| /health | 1 | 200 | 498.91 | 1.90ms | 2.83ms | 3.25ms |
| /health | 8 | 300 | 714.59 | 10.38ms | 18.63ms | 21.86ms |
| /health | 32 | 300 | 627.86 | 41.26ms | 78.78ms | 100.19ms |
| /health | 128 | 300 | 574.37 | 49.43ms | 95.97ms | 132.28ms |
| /health | 256 | 300 | 511.55 | 45.27ms | 111.03ms | 139.86ms |
| /api/services?limit=20&offset=0 | 1 | 200 | 508.71 | 1.92ms | 2.45ms | 3.29ms |
| /api/services?limit=20&offset=0 | 8 | 300 | 663.58 | 11.60ms | 20.23ms | 24.00ms |
| /api/services?limit=20&offset=0 | 32 | 300 | 627.66 | 41.99ms | 83.25ms | 97.92ms |
| /api/services?limit=20&offset=0 | 128 | 300 | 541.23 | 41.82ms | 104.82ms | 130.66ms |
| /api/services?limit=20&offset=0 | 256 | 300 | 510.16 | 50.60ms | 106.24ms | 148.80ms |
| /api/tickets?limit=20&offset=0 | 1 | 200 | 529.75 | 1.84ms | 2.29ms | 3.27ms |
| /api/tickets?limit=20&offset=0 | 8 | 300 | 686.95 | 10.82ms | 19.03ms | 24.43ms |
| /api/tickets?limit=20&offset=0 | 32 | 300 | 639.76 | 39.15ms | 76.29ms | 89.63ms |
| /api/tickets?limit=20&offset=0 | 128 | 300 | 561.53 | 52.13ms | 112.67ms | 145.89ms |
| /api/tickets?limit=20&offset=0 | 256 | 300 | 553.54 | 41.91ms | 87.32ms | 119.01ms |

### 观测

- `/metrics` 快照（第 3 轮）：AUTH0 `auth_cache 0/0`；AUTH1 `one_auth_cache_hits_total=3149 misses_total=1`；services/tickets `hits=1449 misses=1`。
- 与第 18 节相比，本轮明显更慢（机器负载高），说明本机数字噪声很大；再次证明必须在安静机器做 A/B，不能用本机数字宣称 100x。

## 8. 2027-01-01 当前版本采样（同参数 rounds=3，非 100x 证据）

> 环境：Linux，本机 8 核；`git_sha=9211922`；`./target/release/server`；`CONCURRENCIES='1 8 32 128 256'`，`REQUESTS=300`，`ROUNDS=3`。  
> 负载：AUTH_ENABLED=0 采样开始时 loadavg `2.95 1.44 1.45`；AUTH_ENABLED=1 期间上升到 `5.14 2.42 1.79`，**非严格安静机**。  
> 说明：本次为当前版本单侧采样（无同机前后 A/B 对照），用于补齐可复现记录；**不得据此宣称 100x**。DB 为脚本临时库（每轮重建 `/tmp/opencode/one-perf-bench.db`），未保留 DB 大小快照。

复现命令：

```bash
ROUNDS=3 AUTH_ENABLED=0 BIN=./target/release/server \
  CONCURRENCIES='1 8 32 128 256' REQUESTS=300 \
  OUT_CSV=/tmp/opencode/perf-auth0-20270101.csv \
  ./scripts/perf-bench-rounds.sh

ROUNDS=3 AUTH_ENABLED=1 BIN=./target/release/server \
  CONCURRENCIES='1 8 32 128 256' REQUESTS=300 \
  OUT_CSV=/tmp/opencode/perf-auth1-20270101.csv \
  ./scripts/perf-bench-rounds.sh
```

### 8.1 AUTH_ENABLED=0（median，3 轮）

| path | c | n | rps | p50 | p95 | p99 | rounds |
|---|---:|---:|---:|---:|---:|---:|---:|
| /api/services?limit=20&offset=0 | 1 | 200 | 389.1 | 2.44ms | 3.44ms | 4.92ms | 3 |
| /api/services?limit=20&offset=0 | 8 | 300 | 620.87 | 11.74ms | 20.35ms | 28.69ms | 3 |
| /api/services?limit=20&offset=0 | 32 | 300 | 500.39 | 50.13ms | 108.5ms | 124.12ms | 3 |
| /api/services?limit=20&offset=0 | 128 | 300 | 529.98 | 53.29ms | 107.93ms | 142.5ms | 3 |
| /api/services?limit=20&offset=0 | 256 | 300 | 459.92 | 55.39ms | 108.27ms | 127.45ms | 3 |
| /api/tickets?limit=20&offset=0 | 1 | 200 | 427.17 | 2.15ms | 3.23ms | 4.03ms | 3 |
| /api/tickets?limit=20&offset=0 | 8 | 300 | 612.57 | 12.27ms | 20.98ms | 26.92ms | 3 |
| /api/tickets?limit=20&offset=0 | 32 | 300 | 508.97 | 51.26ms | 99.36ms | 115.57ms | 3 |
| /api/tickets?limit=20&offset=0 | 128 | 300 | 485.9 | 59.76ms | 142.21ms | 180.01ms | 3 |
| /api/tickets?limit=20&offset=0 | 256 | 300 | 453.62 | 53.24ms | 120.08ms | 148.1ms | 3 |
| /health | 1 | 200 | 392.38 | 2.32ms | 3.8ms | 4.45ms | 3 |
| /health | 8 | 300 | 651.33 | 11.91ms | 18.91ms | 23.45ms | 3 |
| /health | 32 | 300 | 551.09 | 43.12ms | 85.2ms | 104.09ms | 3 |
| /health | 128 | 300 | 519.57 | 52.8ms | 114.21ms | 147.85ms | 3 |
| /health | 256 | 300 | 397.13 | 62.44ms | 129.47ms | 177.68ms | 3 |

缓存指标（r1 日志）：`services hits/misses=1448/2`，`tickets hits/misses=1449/1`，`resources hits/misses=0/0`，`auth hits/misses=0/0`。

### 8.2 AUTH_ENABLED=1（median，3 轮）

| path | c | n | rps | p50 | p95 | p99 | rounds |
|---|---:|---:|---:|---:|---:|---:|---:|
| /api/services?limit=20&offset=0 | 1 | 200 | 473.49 | 2.05ms | 2.65ms | 3.58ms | 3 |
| /api/services?limit=20&offset=0 | 8 | 300 | 657.28 | 11.61ms | 19.17ms | 23.28ms | 3 |
| /api/services?limit=20&offset=0 | 32 | 300 | 613.0 | 41.11ms | 82.99ms | 104.08ms | 3 |
| /api/services?limit=20&offset=0 | 128 | 300 | 468.68 | 57.1ms | 145.85ms | 174.34ms | 3 |
| /api/services?limit=20&offset=0 | 256 | 300 | 397.11 | 63.18ms | 159.8ms | 205.67ms | 3 |
| /api/tickets?limit=20&offset=0 | 1 | 200 | 447.96 | 2.16ms | 2.91ms | 3.51ms | 3 |
| /api/tickets?limit=20&offset=0 | 8 | 300 | 650.05 | 11.84ms | 19.6ms | 23.24ms | 3 |
| /api/tickets?limit=20&offset=0 | 32 | 300 | 607.52 | 44.25ms | 77.82ms | 98.61ms | 3 |
| /api/tickets?limit=20&offset=0 | 128 | 300 | 498.59 | 60.98ms | 118.43ms | 153.25ms | 3 |
| /api/tickets?limit=20&offset=0 | 256 | 300 | 449.97 | 54.2ms | 120.58ms | 148.27ms | 3 |
| /health | 1 | 200 | 524.33 | 1.83ms | 2.42ms | 3.27ms | 3 |
| /health | 8 | 300 | 719.64 | 10.44ms | 18.67ms | 22.57ms | 3 |
| /health | 32 | 300 | 581.86 | 44.05ms | 75.9ms | 90.04ms | 3 |
| /health | 128 | 300 | 574.42 | 49.44ms | 103.45ms | 127.37ms | 3 |
| /health | 256 | 300 | 504.38 | 49.13ms | 110.9ms | 134.49ms | 3 |

缓存指标（r1 日志）：`services hits/misses=1448/2`，`tickets hits/misses=1449/1`，`resources hits/misses=0/0`，`auth hits/misses=3149/1`。

### 8.3 结论（诚实）

- 本次补齐了同参数（`ROUNDS=3`、并发 `1/8/32/128/256`、AUTH 0/1）当前版本记录与缓存命中证据。
- 未在安静机做“优化前 vs 优化后”同参数 A/B 对照，且 AUTH=1 轮次负载升高；**不能宣称 100x**。
- 若要宣称 100x，仍需在安静机保留同脚本/同参数的前后对照（含 `*-summary.md`/`*-meta.txt`/`*-r*.log`/CPU/负载/DB 大小）。
