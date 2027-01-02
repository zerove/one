# 组件库实施方案（`~/dev/one`）：三端共享 Tailwind

> 状态：P0 持续落地中（2027-01-01 更新）。架构口径以 [`docs/architecture.md`](architecture.md) 为唯一事实来源；门禁口径以 [`CONSTRAINTS.md`](../CONSTRAINTS.md) 为准。
>
> v2 修订：按确认，**Tailwind 编译产物作为 Web / Desktop / Mobile WebView 三端共享样式载体**，不再是 Web 专属管线；旧版“Tailwind 仅 Web、共享组件只能输出 `BASE_CSS` 类”的决策作废。涉及样式归属/加载方式变化的代码落地前，先同步修订 `docs/architecture.md` 与 README，避免两套口径并存。

## 进度记录（2027-01-01）

- 已落地（已推送且 CI/ADG 绿的批次）：`782f8c6`/`7d40ba7`/`8e16513`/`5db443c`/`be854c8`/`6487a19`/`2ae5c8c`/`53f47e5`/`bbd8378`/`e5e3c53`/`4e6d122`/`80d333b`/`8e3a12d`/`d37e737`/`f5d5293`/`83671e2`/`68dfd87`/`8f5422f`。
- 本轮补齐：组件文档/演练场缺口按域入档（overlay/form/form_advanced/nav/data/feedback），`component_docs` 条目增至 129；`docs/contract-matrix.md` 与 E2E 计数同步；表单控件 disabled/readonly/loading 事件守卫与纯函数回归测试补齐（ADG baseline 不增）。
- 待收口：`ac30243`（data/feedback 文档入档）已推送，ADG 已绿、CI 排队中；本地还有 `4b46d9d`（toggle/slider 守卫测试）待 CI 绿后推送验绿。
- 仍待继续：更细粒度行为级 E2E/a11y 审计、动态变体契约补齐、性能 100x 同参数 A/B 证据（需安静机）。

### 进度补充（2027-01-02，本轮继续）

- 本轮按小批次补齐交互守卫/一致性（每批本地 `bash scripts/test.sh` 通过后提交推送，确认 CI+ADG）：
  - `c445ea1`：`SegmentedControl`/`PromptInput`/`OtpInput` disabled/readonly 守卫（CI+ADG 绿）
  - `91c15ed` + `0090a67`：`Banner`/`NotificationCenter`/`EmptyPermission`/`PermissionMatrix` disabled 守卫（CI+ADG 绿；`0090a67` 修复 ADG clone-overuse）
  - `17593db`：`Dropdown`/`DropdownMenu`/`Popover`/`ActionSheet`/`ContextMenu` disabled 守卫（CI+ADG 绿）
  - `f044a7c`：`Modal`/`Drawer`/`Alert`/`Toast`/`ConfirmDialog` disabled/防重入守卫（CI+ADG 绿）
  - `543f179` + `76e9c6b`：`Table`/`Sidebar`/`Navbar`/`BottomNav`/`PageHeader`/`CodeBlock`/`ServerAction` 守卫与 `CodeBlock` `data-component-*` 契约同步（CI+ADG 绿；`76e9c6b` 同步 E2E/契约矩阵）
  - `db33843`：`PricingCard`/`ImagePreview`/`DeviceFrameSwitcher`/`SwipeAction`/`InfiniteScroll`/`Transfer`/`Signature`/`Cropper`/`PullToRefresh` disabled/loading 守卫（CI+ADG 绿）
  - `535aee1`：`DatePicker`/`TimePicker`/`NumberInput`/`StepperInput`/`FileUpload`/`CascadeSelect` readonly/disabled 一致性（CI+ADG 绿）
  - `c74e7e2`：`CommandPalette`/`Tour` disabled 防重入 + `ContextMenu` Enter 选择（CI+ADG 绿；macOS runner 容量失败后 rerun 通过）
  - `2564303`：`ServerAction` 显式 `disabled`（ADG 绿；CI 仅 macOS runner 容量失败后已 `gh run rerun --failed`，以重跑最终结果为准）
- 审计结论：带 EventHandler/on* 的交互组件已补齐 disabled/pending/readonly（按语义）守卫；`ServerAction` 以 `pending/disabled` 合并阻断。未扩大 `.adg-baseline/ui-components.json`。
- 仍待继续：行为级 E2E（disabled 不触发）按域补少量用例；a11y 焦点回收/键盘走查；性能 100x 同参数 before/after A/B 证据（未达成不宣称）。

## 1. 结论与定位

以 `~/dev/one` 作为实现项目，建设一套**基于 Tailwind CSS 的三端共享组件库**：

- **Tailwind（共享输入 → 单一编译产物）**：设计 tokens、组件语义类、布局与工具类都在同一份 Tailwind 编译产物中，三端加载同一份 CSS。
- **`crates/ui-components`**：跨端纯展示组件与行为原语（状态由调用方持有，事件经 `EventHandler` 上抛）；拥有共享样式输入与编译产物。
- **`crates/app-shell`**：通用布局组件（`Shell`/`Notice`/`Empty`/`FormShell`/`LoginScreen`）；逐步只保留布局标记，不再作为独立组件 CSS 的长期归属。
- **`crates/service-mesh`**：三端共享产品业务层、组件文档页/演练场、视觉与 E2E 展示入口；在应用根部统一加载共享样式。
- **`apps/*`**：保持薄壳，只注入 `PlatformHandle` 并启动 `service-mesh::App`。

当前基础：

- 三端共享组件层与平台抽象已就位；`ui-components` 非测试源码中检索到约 128 处 `#[component]`，覆盖 form/data/feedback/nav/overlay 等域。
- 已有 `crates/ui-components/tests/` 的交互、浮层键盘、渲染契约测试，`e2e/tests/stitch-*.spec.ts` 与 `visual-regression.spec.ts`。
- 现有 Tailwind 栈为 `tailwindcss 3.4.19` + `daisyui 4.12.14` + `@tailwindcss/forms` + `@tailwindcss/container-queries`，配置已扫描 `crates/**/*.rs` 与 `apps/**/*.rs`；Web 端由 `apps/web-client` 的 `build:css` 生成 `public/app.css`。
- 工程质量门禁完整（`scripts/test.sh`、ADG 基线、跨平台 CI、E2E）。

## 2. 现状核查结论（必须解决的缺口）

### 2.1 当前 Tailwind 只接入了 Web

- `apps/web-client/index.html` 用 `<link href="app.css">` 加载 `public/app.css`。
- `public/app.css` 由 `apps/web-client/package.json` 的 `build:css` 生成且被 `.gitignore` 排除。
- `apps/desktop-app`、`apps/mobile-app` 只启动 Dioxus，没有加载 `app.css` 的路径；Desktop/Mobile 仅通过 `app-shell::Shell`/`FormShell` 内嵌 `<style>{BASE_CSS}</style>` 获得样式。
- CI 中只有 `web` job 执行 `npm run build:css`；`desktop`（`cargo build -p desktop-app --release`）、`mobile-android-apk`（`dx build --release --platform android`）不生成/不加载 Tailwind 产物。
- `ui-components` 部分组件输出 Tailwind 工具类（`bg-light-surface-container-lowest`、`text-title-lg`、`gap-gutter-sm`、`focus-visible:outline-*` 等）；这些类在 Desktop/Mobile 上目前没有对应 CSS。静态抽取非测试源码 `class:` 字符串并对照 `BASE_CSS`，约 145 个 class 词元未在 `BASE_CSS` 定义为选择器（含 Tailwind 工具类、未定义语义类、动态/组合片段，实施前需脚本复核）。

**结论**：样式并非不能在 Desktop/Mobile 用；问题在产物位置、加载与构建接线。Tailwind 编译产物变为三端共享并加载后，这些工具类在三端都生效。

### 2.2 设计 token 多处重复

- `app-shell::BASE_CSS` 定义了一套 CSS 变量（light/dark Material tokens、语义别名、圆角、间距、动效）。
- `apps/web-client/tailwind.config.js` 重复定义一套颜色、圆角、间距、字体、字号、动效。
- `apps/web-client/index.html` 内联了 daisyUI 主题变量（`--p`、`--b1` 等），Desktop/Mobile 当前拿不到。

### 2.3 组件 API / 无障碍契约不统一

- `Button` 的输出类映射已有白名单测试，但只覆盖 `primary`/`secondary`/`icon`/`with-icon`，`ghost`/`danger` 未纳入；`danger` 当前映射到 `btn-primary`。
- `Input` / `Select` 调用方不传 `id` 时，`label for` 与 `aria-describedby` 可能无有效目标；错误提示 `role` 不一致（`Input` 为 `alert`，`Select` 为 `status`）。
- `Card` 交互态依赖 Tailwind 类；`onclick` 与内部 `actions` 可能存在嵌套交互语义边界问题。
- 共享组件与 `BASE_CSS` 的测试目前绑定“只允许 BASE_CSS 语义类”；改为共享 Tailwind 后测试口径要改为“所有输出类都能在共享编译产物中解析”。

### 2.4 官方 `dioxus-primitives` 现状

- 仓库未依赖 `dioxus-primitives` / `dioxus-components`；自有 `stitch_primitives` 已承载行为原语与测试。
- 首个切片不引入 `dioxus-primitives`，避免两套原语并存；后续仅对需要完整 ARIA/焦点管理的新复杂组件按需评估，并单独过 `--locked` 与供应链门禁。

## 3. 目标架构与决策

### 决策 A：共享 Tailwind 输入与单一编译产物

- **共享输入**：建议 `crates/ui-components/styles/one.css`（名称实施时确认），包含 Tailwind 指令、`@layer base` tokens、`@layer components` 语义类/组件规则与所需插件入口。所有共享组件、布局、页面涉及的类都由此编译。
- **共享产物**：建议 `crates/ui-components/assets/one.css`，**入库（不再 `.gitignore`）**，由 Tailwind CLI 生成并压缩。使用入库产物保证 Windows/macOS/Android/iOS 与 cargo-only 检查无需 Node/Tailwind，也避免构建顺序漂移。
- **编译工具临时宿主**：第一阶段继续复用 `apps/web-client/package.json` 中的 Tailwind/daisyUI 依赖与 `package-lock.json`，脚本改为编译共享输入 → 共享产物。这样不新增 npm 包/锁文件、不改供应链门禁；待管线稳定后再单独评估是否迁到根/共享样式包（届时按 `CONSTRAINTS.md` §6 同步锁文件与 `scripts/supply-chain.sh`）。
- **基线版本**：保持 Tailwind 3.4 + daisyUI 4，不迁 Tailwind 4（避开 v4 对 `@property`/`color-mix`/新 CSS 特性在旧 WebView 的兼容风险）。
- **扫描与静态类规则**：Tailwind `content` 继续覆盖 `crates/**/*.rs`、`apps/**/*.rs`；**Tailwind 工具类名必须写完整静态字面量**（或完整映射表），禁止 `format!("bg-{}", ...)` 等动态拼接；无法静态扫描的语义类必须由共享 input 中的显式规则承载。
- **合法性口径**：共享组件输出的每个 class 必须能在共享编译产物中找到定义（含 BASE_CSS 迁入的语义规则和 Tailwind 工具类）；不得依赖仅在 `index.html`/`public/app.css` 才有的样式。

### 决策 B：三端加载与样式归属

- **加载方式**：在共享入口（`service-mesh::App` 根部或等价唯一根）加载共享样式一次，三端共用：
  - 首选 Dioxus 官方资产链路：`document::Stylesheet { href: asset!("/assets/one.css") }`（`ui-components` 导出资产，`service-mesh`/`app-shell` 任一处引用；需要 `document` feature 时只加 dioxus feature，不加 crate）。
  - P0 需实测现有 `justrust run -p desktop-app`、`justrust build -p desktop-app --release`（cargo-only）、CI `desktop` 打包与 Android `dx build` 是否都能带上样式。若官方 `asset!` 依赖 `dx` 处理、导致 cargo-only 的桌面产物缺样式，则**锁定回退方案**：`include_str!` 内嵌共享产物 + 根部单一 `<style>` 注入（保持 `justrust run/build`、现有 CI 与离线构建不变）。
  - 两种机制二选一后写死，不允许回退到“仅 Web 加载”；加载机制不影响共享输入/产物/组件契约。
- **移除 Web 专属路径**：删除 `apps/web-client/index.html` 的 `<link href="app.css">` 与 `public/app.css` 生成/忽略规则；`.gitignore` 不再忽略 `apps/web-client/public/app.css`（新共享产物路径入库）。
- **`BASE_CSS` 退场路径**：
  1. P0a：保留 `app-shell::BASE_CSS` 作为过渡，但把 `index.html` 的 daisyUI 主题变量移入共享 input；共享产物三端加载后，两套样式并存但都跨端可用。
  2. P0b/P1：把组件语义规则按域从 `BASE_CSS` 迁入共享 input 的 `@layer components`；布局规则一并迁入或拆为共享样式层的布局 section。**不得在 `BASE_CSS` 新增规则/颜色/字号**。
  3. P2：`BASE_CSS` 清空并删除，`app-shell` 仅保留布局标记；`docs/architecture.md` 与 README 随实际归属同步更新（先改文档口径再改代码）。
- 依赖方向不变：`ui-components -> shared-types + dioxus`；`app-shell -> ui-components + shared-types + dioxus`；`service-mesh` 组合它们。加载点选 `service-mesh::App` 可避免 `app-shell` 与 `ui-components` 反向依赖。

### 决策 C：设计 token 与 WebView 兼容

- **token 规范源最终收敛到共享 input 的 CSS 变量**（`:root` / `[data-theme]`）：颜色、圆角、间距、字体、动效只在一处定义；`tailwind.config.js` 颜色映射引用这些变量（需要透明度修饰的 token 以 RGB 通道形式定义）；删除 `index.html` 内联变量与 `BASE_CSS` 中重复定义。P0a 先搬 daisyUI 主题变量并保证不新增重复；全面收敛放 P2。
- 首个切片不新增硬编码十六进制色值/无 token 字号；组件复用既有 token。
- **WebView 兼容检查**：daisyUI 4 的 `oklch(var(--p) / ...)`、Tailwind 生成的 `:is/:where`、`backdrop-filter`、`@container` 等分别在 WebView2（Chromium）、WKWebView（macOS/iOS）、WebKitGTK（Linux）、Android WebView 验证；有兼容问题时优先在共享组件中迁出 daisyUI/特性依赖，不把问题留给 Web-only。
- 字体：当前 Google Fonts 只在 `index.html` 加载，Desktop/Mobile 会回退字体栈；P0 记录差异，P1/P2 评估将字体资产共享打包（Dioxus asset 或本地字体）或明确各端字体回退契约。

### 决策 D：组件 API / 无障碍基线

所有共享组件遵守：

1. 状态由调用方持有，事件经 `EventHandler` 上抛；只做展示/行为，不引入业务状态与域类型（`shared-types` 的状态展示映射除外）。
2. 可选 props 用 `Option<T>` 保持调用兼容；`class` 追加组件基础类之后（无 `tailwind-merge`，文档约定不依赖冲突工具类覆盖）。
3. 输出稳定契约属性：`data-component-id`、`data-component-type`、`data-component-variant`（有尺寸时含 `data-component-size`）。
4. 表单控件：
   - `label` 必须与控件关联：传 `id` 使用之，未传时组件内部生成稳定唯一 id（实现时确认 Dioxus 0.7 可用 API）。
   - 错误态：`aria-invalid="true"`，错误文案 id 被 `aria-describedby` 引用且 `role="alert"`；无错误但有描述时 `aria-describedby` 指向描述 id。
   - `disabled` / `readonly` / `required` 落到原生控件；必填标记样式走共享 token/语义类。
5. 交互组件（如可点击 `Card`）：`onclick` 存在时提供 `role="button"`、`tabindex="0"`，仅 Enter/Space 激活且阻止默认；禁用/非激活键不触发回调；明确可点击容器与内部 `actions` 的嵌套交互边界并在测试锁定。
6. 共享组件核心行为不依赖浏览器专属 JS / `document::eval`；渐进增强需有降级。

### 非目标（首阶段不做）

- 不一次性重写全部组件或所有页面。
- 不引入 `dioxus-primitives` / `dioxus-components`、不新增 Rust/npm 依赖、不改 `Cargo.lock`。
- 不迁 Tailwind 4、不移除 daisyUI（仅验证兼容并在 P1 评估迁出共享组件）、不改工具栏/布局整体视觉。
- 不做原生渲染器（Blitz/WGPU/Skia）适配承诺；以 WebView/DOM 路径为准。
- 不触碰 `crates/service-mesh` 产品业务逻辑与 `platform` 抽象；不重排 CI 门禁。

## 4. P0 实施切片

### P0a 基础设施切片：共享 Tailwind 管线与三端加载验证（先做）

目标：三端真正加载同一份 Tailwind 编译产物，建立可回归的产物入库/新鲜度/加载契约；不迁移全部 `BASE_CSS`，不改组件 API。

1. **建共享样式输入/产物**
   - 新建共享输入（含 `@tailwind base/components/utilities`、从 `index.html` 迁入的 daisyUI 主题变量、后续语义层占位）；输出到入库的 `crates/ui-components/assets/one.css`。
   - 更新 `apps/web-client/package.json` 的 `build:css` 指向共享输入/输出；新增 `check:css`（编译到临时文件与入库产物逐字节比较，不通过即非零）；清理旧 `public/app.css` 路径与 `.gitignore` 旧条目。
2. **三端加载一次**
   - `ui-components` 导出共享样式常量/资产；在 `service-mesh::App` 根部（唯一入口）加载，删除 `index.html` 的 `app.css` 链接；保留 `BASE_CSS` 过渡注入，但 `app-shell` 不再承载新规则。
   - 实测首选 `asset! + document::Stylesheet` 在 cargo-only Desktop（`justrust run/build -p desktop-app`、CI `desktop` 打包）与 Android `dx build` 下的资源打包；不满足则按决策 B 锁定 `include_str!` + 单一 `<style>`。若为此改 Desktop 构建命令/README，需在 P0 明确记录并同步 CI 与 `CONSTRAINTS.md` 相关门禁路径。
3. **构建与 CI 接线**
   - `scripts/build.sh`：CSS 编译/校验提前到最前（server 之前），再构建 server/desktop/web；`scripts/e2e.sh` 改为生成/校验共享产物；`scripts/audit-footprint.sh` 如有 web 构建参数同步。
   - CI `web` job：把 `npm run build:css` + `test -s public/app.css` 改为 `npm run check:css` + `test -s crates/ui-components/assets/one.css`；`desktop`/`mobile-android-apk`/`build`/`e2e` 按实际加载机制确认能拿到产物；不新增 Node 安装到 desktop/mobile jobs（依赖入库产物）。
   - 提交产物入库后，CI 必须检查“改了源/配置但忘记重编译”会失败。
4. **加载/渲染验证**
   - Web：Playwright 现有用例 + 用 `/playground` 的 `Card` 等 Tailwind 工具类断言 computed style（例如背景色/圆角/间距），确认不是仅 DOM class 存在。
   - Desktop Linux：本机实际运行 WebView 加载含 Tailwind 类的页面，确认 computed style；CI `desktop` 至少验证产物打包链路。
   - Android/iOS/Windows/macOS：按现有 CI 做构建/check，并在能运行的环境做冒烟（APK 安装或真机/模拟器）；不能本地运行时在报告明确“仅构建检查通过，待真机验收”，不得宣称三端成熟完成。
5. **文档与门禁**
   - 先更新 `docs/architecture.md` 与 README 的样式归属/加载/命令口径，再改代码（AGENTS 要求）；保留工作区已有未提交改动（`crates/service-mesh/src/playground.rs`、`docs/contract-matrix.md`）不覆盖。
   - 新增共享产物新鲜度检查、加载点唯一性检查、关键类存在于编译产物（注意 Tailwind 选择器 CSS 转义，如 `focus-visible\:outline-2`，不要用朴素 `contains` 误判）等测试/脚本。
   - `Cargo.lock` 不改；`#ADG` 基线只减不增；`#[test]` 数只增不减。

**P0a 验收**：`npm run check:css` 与 `crates/ui-components/assets/one.css` 非空；Web/Desktop/Android 构建可拿到共享样式；Web computed style 与 Linux Desktop 冒烟通过；CI 全绿或明确待远端验收；文档口径同步。

### P0b 组件规范切片（P0a 通过后，4 个组件）

目标：在共享 Tailwind 生效的前提下，统一 API/ARIA/行为契约与输出类可解析性。**Tailwind 工具类可用于共享组件**（以 P0a 共享产物为准），不再强制迁回 `BASE_CSS` 语义类；重复模式可写 `@layer components` 语义类。

| 组件 | 本切片改动 | 验收要点（正常/边界/错误） |
|---|---|---|
| `Button` | 扩充 class 白名单测试覆盖全部 variant（含 `ghost`/`danger`）；本方案建议新增 `btn-danger`（用 `--error`/`--on-error` token，放共享 input 的 components 层）替代当前 `danger→btn-primary`；核对 sm/lg/loading/disabled 类在共享产物中定义；保持公开 API | 正常：各 variant × size 输出 class 全等且在共享 CSS 可解析、`data-component-*`、`aria_busy`/图标按钮 `aria_label`；边界：未知 variant/size 回落、`disabled`/`loading` 不触发 `onclick`；错误：禁用/加载态点击与键盘激活不回调、非法 key 不误触发 |
| `Input` + `Field` | 统一字段契约：自动 id（无 id 时生成唯一值）、`label/for`、`aria-invalid`、`aria-describedby`、错误 `role=alert`；错误/必填类允许用 Tailwind token 类（须进入共享产物）；保留 `Field` 兼容不删公开 API | 正常：label/for、值/placeholder、error/description、icon；边界：空 error/description 不渲染、无 id 自动唯一 id、`disabled`/`readonly`/`required`；错误：错误态 ARIA/class 精确匹配、错误文案不被当作描述、禁用输入不回调 |
| `Select` | 与 `Input` 共享契约；错误 `role=alert`；placeholder 在 required 且空值时保持禁用语义；无 id 自动生成；输出类在共享产物中可解析 | 正常：label/for、options selected、placeholder、error/description；边界：空 options、未知 value、禁用/必填；错误：错误态 class/ARIA 精确、禁用不触发 `onchange` |
| `Card` | 保留 Tailwind 工具类写法（P0a 后三端共享），不再为跨端把它们改写成 BASE_CSS 类；锁定交互卡片键盘激活与嵌套 `actions` 边界；确保所有输出类在共享产物中生成（静态字面量） | 正常：elevated/action/interactive 结构/class、subtitle/actions/children；边界：未知 variant 回落、无 `onclick` 时无 `role/tabindex`、`class` 追加；错误：仅 Enter/Space 激活、其他键不触发、可点击外层与内部 `actions` 的嵌套交互按约定不产生非法 button 嵌套 |

**P0b 测试落点**：
- `crates/ui-components` 单元/契约测试：class 集合、属性、ARIA、回调行为、边界输入；沿用现有 `crates/ui-components/tests/` 虚拟 DOM 收集器与事件桩，不引入新测试依赖。
- `app-shell` / 共享 CSS 契约测试：从“`BASE_CSS` 含选择器”改为“共享编译产物含选择器/规则”；若 `BASE_CSS` 语义规则已迁入共享 input，测试同步迁走；`ui-components` 不反向依赖 `app-shell`。
- E2E/视觉回归：先跑 `stitch-*.spec.ts` 与 `visual-regression.spec.ts`，只有确认有意的视觉变化才更新快照；禁止无审查批量更新。
- 每项至少覆盖正常/边界/错误三类（`CONSTRAINTS.md` §4）；测试数只增不减。

## 5. 后续阶段（P0 完成后）

| 阶段 | 内容 | 进入条件 |
|---|---|---|
| P1 全库样式与 `BASE_CSS` 迁移 | 审计全部组件输出的 class 是否在共享产物中定义；把 `BASE_CSS` 组件/布局规则按域迁入共享 input `@layer base/components`，直至删除 `BASE_CSS`；评估并迁出共享组件对 daisyUI/OKLCH 的依赖 | P0a/P0b 通过全部门禁 |
| P1 无障碍与触摸 | 逐组件补键盘/焦点/ARIA；触摸目标、长按替代 hover、安全区、软键盘、滚动锁定验证；优先浮层/表单复杂组件 | 样式单一来源稳定，组件域 owner 明确 |
| P2 token 单一来源 | 共享 input CSS 变量成为规范 token 源，收敛 `tailwind.config.js`/删除 `index.html` 与 `BASE_CSS` 重复；字体共享打包或明确回退契约；评估编译工具迁出 `apps/web-client` | P1 语义层稳定，无新增重复 token |
| P2 高级组件 | DataTable（排序/筛选/分页/虚拟化/编辑）、TreeView、CommandPalette、DatePicker/Calendar、Upload、RichText 等补齐交互与测试；按需评估 `dioxus-primitives` | 共享样式/无障碍基线稳定，有明确业务场景 |
| P3 技术评估 | 单独评估 Tailwind 4 迁移、样式按域拆分、原生渲染器（Blitz/WGPU/Skia）兼容范围 | 独立设计文档与架构决策，不混入常规组件批次 |

## 6. 验证与完成口径

### 开发迭代（本地窄验证，串行）

```bash
# 共享样式产物（在编译工具宿主 apps/web-client 内；脚本名按实际实现）
cd apps/web-client && npm run check:css

justrust check -p ui-components
justrust test -p ui-components
justrust check -p app-shell
justrust test -p app-shell
justrust check -p service-mesh
justrust test -p service-mesh
cargo fmt --all -- --check
```

### 本地全量与前端

```bash
# 先生成/校验共享 CSS（按实际路径）
cd apps/web-client && npm ci && npm run check:css
cd /home/zeron/dev/one

bash scripts/test.sh

# 改了样式输入/组件 class/加载方式时
cd apps/web-client && npm run build:css
cd /home/zeron/dev/one/apps/web-client && dx build --release --platform web
# 或统一走构建脚本（含 server/desktop/web；P0 会调整 CSS 顺序）
bash scripts/build.sh
```

浏览器验证用 `scripts/e2e.sh`（或相关 Playwright 子集定位问题）；真实鉴权 E2E 由 `scripts/e2e-auth.sh` 覆盖。Desktop 冒烟按决策 B 选定的加载机制执行 `justrust run -p desktop-app` 或对应 `dx` 命令。

### 门禁约束（摘自 `CONSTRAINTS.md`，实施时以原文为准）

- 本地全量通过只算第 2 级证据；最终完成以远端 CI 在该提交上所有 job 全绿为准（含 windows/macos/Android/iOS check、web 构建 + `app.css` 非空、E2E、ADG、supply-chain）。Web 构建检查路径若改为共享产物，需同步 CI 与 `CONSTRAINTS.md` 相关描述，不得跳过。
- `clippy -D warnings` 零警告；Rust 不高于 `1.85` 语言特性；不改现有超时/限流/哈希等数值门禁。
- `.adg-baseline/ui-components.json` 只减不增，error 永不进基线；运行 `bash scripts/adg-check.sh crates/ui-components`。
- 测试标记数只增不减；不删旧测试；删/改契约测试必须有等价覆盖并在 PR 说明。
- 新增公开 API 必须补中文文档注释；禁止无理由 `allow`。
- 首个切片不改 `Cargo.lock`；若后续引入 `dioxus-primitives`，必须走 `--locked` 与供应链检查并审视许可证/advisory。
- 共享样式产物入库后，CI 必须包含新鲜度检查；禁止只改生成脚本不提交产物。

### 首阶段完成检查清单

**P0a**
- [x] 共享 Tailwind 输入与入库产物路径明确、`check:css` 可失败拦截过期产物（`crates/ui-components/styles/one.css` → `assets/one.css`）。
- [x] 三端共享入口加载同一份样式（`service-mesh::App` 注入 `ui_components::ONE_CSS`）；`BASE_CSS` 已退场。
- [ ] 加载机制（`asset!` 或 `include_str!` 回退）经 Desktop cargo-only/Android/Web 构建路径验证并记录（以远端 CI/历史提交为准，需补齐显式记录）。
- [ ] Web computed style 验证通过；Linux Desktop 冒烟结果记录；其他端 CI 状态与真机待验项目如实标注。
- [x] `scripts/build.sh`/`scripts/e2e.sh`/CI `web` 检查同步；`docs/architecture.md` 与 README 口径同步（后续变更仍需先文档后代码）。

**P0b**
- [x] 共享产物选择器契约测试覆盖关键语义类/动态 variant（`shared_css_contract.rs`）。
- [x] `Input`/`Select` 的 id 关联、`aria-invalid`、`aria-describedby`、错误 `role=alert` 有测试/契约覆盖；按钮/输入/选择/切换控件 disabled/readonly/loading 事件守卫有纯函数回归测试。
- [x] `Card` 键盘交互与禁用/加载态回调边界有测试。
- [x] `playground`/`component_docs`/`docs/contract-matrix.md` 同步；组件文档条目补齐至 129（本轮按域入档）。
- [ ] 最新提交远端 CI/ADG 全绿待确认（`ac30243` CI 排队中；`4b46d9d` 本地待推送）。

## 7. 风险与回滚

- **资产加载差异**：`asset!` 依赖 `dx` 处理资源元数据，cargo-only 桌面/打包可能缺样式；P0a 必须先验证，失败即按决策 B 回退 `include_str!`，不影响共享产物方案。
- **WebView 引擎差异**：WKWebView/WebKitGTK/Android WebView 对 `oklch()`、`:has`、`backdrop-filter`、`@container`、`dvh` 支持不同；共享产物加载后用真实/最接近引擎验证，问题类优先迁出共享组件。
- **字体不一致**：Google Fonts 仅 Web 加载，Desktop/Mobile 使用回退栈；P0 记录视觉差异，P2 处理字体共享。
- **产物漂移/动态类漏生成**：Tailwind 扫描只见静态字面量；强制完整类名字面量/映射表，入库产物 + `check:css` + 类契约测试三道兜底。
- **CI 与构建链**：若 `asset!` 使 Desktop 必须改用 `dx build`，涉及 README/CI/本机命令变更；在 P0 明确并同步门禁文档，不能静默改变验收路径。
- **视觉漂移**：共享 CSS 加载后部分组件样式会首次在 Desktop/Mobile 真正生效；逐组件切片验证视觉回归，快照仅确认有意变化后更新。
- **回滚**：P0a 独立提交（共享 input/产物 + 加载 + 管线），P0b 按组件分批提交；任一批次可回滚，不混入产品业务改动。工作区已有未提交的 `playground.rs`、`docs/contract-matrix.md` 改动保留不覆盖。
