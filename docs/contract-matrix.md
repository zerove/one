# 契约矩阵（api-server / api-client / CLI / service-mesh）

用途：改接口时按行核对四个面，避免只改一端。每项变更至少补“正常/边界/错误”三类用例（见 `CONSTRAINTS.md` 第 4 节）。

| 能力 | api-server 路由/行为 | api-client 方法 | CLI 命令 | service-mesh 页面/行为 | 主要测试位置 |
|---|---|---|---|---|---|
| 存活/就绪/指标 | `GET /health` 200；`GET /ready` 200/503(`not_ready`)；`GET /metrics` 200 Prometheus 文本；均免鉴权 | （无专用方法，通用 HTTP 可调） | 无 | 无（运维端点） | `crates/api-server/src/tests/auth_routes.rs`（health/ready/metrics 免鉴权） |
| 登录 | `POST /api/auth/login` 200/401；限流 429 | `login()` | `one login <username> [--password]` | `/login` 表单；成功写 token+session，跳转服务页；失败展示错误 | api-server auth_routes；app-state/cli 登录相关测试 |
| 登出 | `POST /api/auth/logout` 204；需认证 | `logout()` | `one logout` | 退出按钮：清 session/token，调 logout，跳转登录 | api-server auth_routes；cli api_tests |
| 当前用户 | `GET /api/auth/me` 200/401 | `me()` | `one me` | 启动恢复会话时调用；失败则清本地会话 | api-server auth_routes；cli api_tests |
| 用户管理 | `GET/POST /api/users`；`DELETE /api/users/{user_id}`；管理员权限 | `list_users/create_user/delete_user()` | `one users ...` | 无专用页面（CLI/接口面） | api-server auth_routes；cli api_tests |
| 服务目录 | `GET/POST /api/services`；`GET /api/services/{service_id}` | `list_services/register_service/get_service()` | `one services list/get/register` | `/` 服务列表：加载/空/错/401 登出；demo 仅 transport 失败回退 | api-server services；service-mesh services.rs；cli api_tests |
| 工单 | `GET/POST /api/tickets`；`PATCH /api/tickets/{id}/status` | `list_tickets/create_ticket/update_ticket_status()` | `one tickets ...` | `/tickets` 列表：加载/空/错/401 登出 | api-server services；service-mesh tickets.rs；cli api_tests |
| 资源 | `GET/POST /api/resources`；`GET/DELETE /api/resources/{id}` | `list_resources/upsert_resource/get_resource/delete_resource()` | `one resources ...` | 无专用页面（CLI/接口面） | api-server services；cli api_tests |
| 工作区同步 | `POST /api/workspace/sync` | `sync_count()` | `one sync <instances>` | 无专用页面（CLI/接口面） | api-server services；cli api_tests |

已知待补自动化（优先级高→低）：

- 过期/失效 token 清理+跳转登录、服务端撤销 token 后跳转登录、services/tickets 的 403/5xx 错误展示、viewer 真实 403（API）已在 `e2e/tests/production-auth.spec.ts` 补充（`PRODUCTION_AUTH=1` + `scripts/e2e-auth.sh` 路径）。
- 仍可补：带真实过期时间（TTL 到期）的端到端场景；其它页面（若新增写操作 UI）403 展示断言。

## 组件库状态矩阵（Stitch 对齐）

参考：Stitch `Dioxus Fullstack Suite`（project `18095159954696214475`）组件库/交互文档屏幕。

- 已覆盖（playground/docs 可见）：Button `primary/secondary/ghost/danger/icon/with-icon/loading/disabled` + `sm/md/lg` 尺寸；Input 默认/只读/错误/禁用；Select 默认/占位/错误/禁用/只读/多选；Checkbox/Radio 默认+description；Slider 默认/错误/禁用（含刻度+当前值）；DatePicker/TimePicker 默认/错误/禁用；Accordion/Tabs 默认/禁用（含 Accordion group、Tabs with-icon）；Table `standard/empty/sortable-selectable`、`density(comfortable/compact)` 与 Pagination 联动示例；Modal `sm/md/lg` 尺寸/非模态、关闭/动作区；Toast `default/info/warning/success/error` 与 actions/关闭（部分在扩展区）；Alert `info/success/warning/error` 与 actions/关闭；Card `elevated/action/interactive` + subtitle/actions。
- 契约约定：`data-component-id` 默认表示稳定变体锚点；需要多实例定位时使用可选 `component_id` 覆盖（保持 `variant` 语义不变），e2e 优先用容器/文本/variant 定位。
- 交互守卫约定：交互组件按语义支持 `disabled`（必要时 `readonly`/`pending`/`loading`）；禁用/只读/进行中时不得触发回调或误提交，`data-component-variant`/ARIA 状态（如 `aria-disabled`/`aria-busy`/`disabled`）需反映当前状态。
- 例外：`EmptyState` 当前 e2e 契约明确无 `data-component-*`（`e2e/tests/stitch-datax.spec.ts`），变更前需先改契约与测试；`CodeBlock` 已补齐 `data-component-id/type/variant`（默认 `code-block-default/code-block/default`）。
- 已补齐入档（playground/component_docs）：overlay(ActionSheet/ConfirmDialog/Tour)、form(Field/Notice/Spinner/StatusBadge/TicketStatusBadge/RoleBadge/BrandMark/DropdownMenu/FormField/OtpInput/PasswordStrength/SearchBar/TagInput/AvatarGroup)、form_advanced(DateRangePicker/TimePicker/StepperInput/CreditCardInput/CronPicker/EnvEditor/ColorPicker/RichTextEditor/PromptInput/CascadeSelect/AddressPicker/Mention)、nav(PageHeader/BottomNav/Anchor/AppShell/BackTop/FilterBar/QuickFilterPills/SplitPane/FloatingActionButton/FloatingToolbar/SplitButton/ShortcutBar/CopyButton)、data(Descriptions/KeyValue/StatCard/StatisticTrend/Sparkline/List/Heatmap/TreeView/Kanban/Masonry/MarkdownPreview/JsonViewer/DiffViewer/Terminal/LogStream/ChatBubble/SyncStatus/ReleaseNotes/MetricRing/SegmentedControl)、feedback(Banner/NotificationCenter/EmptyPermission/ResultView/Countdown/PermissionMatrix/VerificationBadge/PricingCard/Affix/Watermark/ImagePreview/DeviceFrameSwitcher/AudioPlayer/VideoPlayer/QrCode/PullToRefresh/SwipeAction/InfiniteScroll/VirtualList/Signature/Cropper/Transfer)。
- 仍缺（后续）：更多组件的 Stitch 细粒度变体按需补齐；新增同 variant 多实例时保持 e2e 容器/文本定位与视觉基线同步更新。
