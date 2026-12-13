import { expect, test } from '@playwright/test';

// P2 static singleton contract tests (round10). Each id/variant/text below was
// verified against crates/ui-components/src/stitch_primitives/{data,nav,feedback,form}.rs
// and examples/service-mesh/src/playground.rs before landing. Shared-signal
// "active" items (nav_active / filter_active) are deliberately NOT asserted.

test('Steps SegmentedControl PageHeader static contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // data.rs Steps: steps-default/default, items 命名工程/选择平台/生成源码 (playground current=1; active not asserted)
  const steps = page.locator('[data-component-id="steps-default"]');
  await expect(steps).toHaveAttribute('data-component-variant', 'default');
  await expect(steps).toHaveAttribute('aria-label', '脚手架步骤');
  await expect(steps.locator('li')).toHaveCount(3);
  await expect(steps).toContainText('命名工程');
  await expect(steps).toContainText('选择平台');
  await expect(steps).toContainText('生成源码');

  // data.rs SegmentedControl: segmented-control-default/default radiogroup 目标平台; items desktop/mobile/web
  const segmented = page.locator('[data-component-id="segmented-control-default"]');
  await expect(segmented).toHaveAttribute('data-component-variant', 'default');
  await expect(segmented).toHaveAttribute('role', 'radiogroup');
  await expect(segmented).toHaveAttribute('aria-label', '目标平台');
  await expect(segmented.getByRole('radio')).toHaveCount(3);
  await expect(segmented.getByRole('radio', { name: 'desktop' })).toBeVisible();
  await expect(segmented.getByRole('radio', { name: 'mobile' })).toBeVisible();
  await expect(segmented.getByRole('radio', { name: 'web' })).toBeVisible();

  // nav.rs PageHeader: page-header-default/default; playground title 全栈订单工作台, badge 生产就绪, desc, back button aria 返回上一页
  const header = page.locator('[data-component-id="page-header-default"]');
  await expect(header).toHaveAttribute('data-component-variant', 'default');
  await expect(header.getByRole('heading', { name: '全栈订单工作台' })).toBeVisible();
  await expect(header).toContainText('生产就绪');
  await expect(header).toContainText('管理本地 SQLite WAL 队列与远端实时同步状态。');
  await expect(header.getByRole('button', { name: '返回上一页' })).toBeVisible();
  await expect(header.getByRole('button', { name: '新建同步任务' })).toBeVisible();
});

test('Result Divider NotificationCenter static contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // feedback.rs ResultView: status success -> tone success; result-default/success role=status, class result-success
  const result = page.locator('[data-component-id="result-default"]');
  await expect(result).toHaveAttribute('data-component-variant', 'success');
  await expect(result).toHaveAttribute('role', 'status');
  await expect(result).toHaveClass(/result-success/);
  await expect(result.getByRole('heading', { name: '构建完成' })).toBeVisible();
  await expect(result).toContainText('Desktop + Mobile + Web 全部通过。');
  await expect(result.getByRole('button', { name: '查看产物' })).toBeVisible();

  // nav.rs Divider: label 分区 -> divider-labeled/labeled role=separator horizontal
  const divider = page.locator('[data-component-id="divider-labeled"]');
  await expect(divider).toHaveAttribute('data-component-variant', 'labeled');
  await expect(divider).toHaveAttribute('role', 'separator');
  await expect(divider).toHaveAttribute('aria-orientation', 'horizontal');
  await expect(divider.locator('.divider-label')).toHaveText('分区');

  // feedback.rs NotificationCenter: notification-center-default/default; unread=2, trigger aria-expanded=false (closed)
  const notif = page.locator('[data-component-id="notification-center-default"]');
  await expect(notif).toHaveAttribute('data-component-variant', 'default');
  await expect(notif.locator('.notification-count')).toHaveText('2');
  await expect(notif.locator('.notification-count')).toHaveAttribute('aria-label', '2 条未读');
  await expect(notif.locator('.notification-trigger')).toHaveAttribute('aria-expanded', 'false');
  await expect(notif.locator('.notification-trigger')).toHaveAttribute('aria-haspopup', 'dialog');
  await expect(notif).toContainText('通知');
});

test('Sidebar Navbar BottomNav Anchor static contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // nav.rs Sidebar: sidebar-default/default aria-label=title Sidebar; items 工作台/组件/模板 (active shared signal not asserted)
  const sidebar = page.locator('[data-component-id="sidebar-default"]');
  await expect(sidebar).toHaveAttribute('data-component-variant', 'default');
  await expect(sidebar).toHaveAttribute('aria-label', 'Sidebar');
  await expect(sidebar.locator('.sidebar-menu li')).toHaveCount(3);
  await expect(sidebar.getByRole('button', { name: '工作台' })).toBeVisible();
  await expect(sidebar.getByRole('button', { name: '模板' })).toBeVisible();

  // nav.rs Navbar: navbar-default/default brand one; items 工作台/组件/模板 + actions 新建新建同步任务? no: button 新建
  const navbar = page.locator('[data-component-id="navbar-default"]');
  await expect(navbar).toHaveAttribute('data-component-variant', 'default');
  await expect(navbar).toHaveAttribute('aria-label', '主导航');
  await expect(navbar).toContainText('one');
  await expect(navbar.getByRole('button', { name: '工作台' })).toBeVisible();
  await expect(navbar.getByRole('button', { name: '新建', exact: true })).toBeVisible();

  // nav.rs BottomNav: bottom-nav-default/default aria 底部导航; items 首页/组件/设置
  const bottomNav = page.locator('[data-component-id="bottom-nav-default"]');
  await expect(bottomNav).toHaveAttribute('data-component-variant', 'default');
  await expect(bottomNav).toHaveAttribute('aria-label', '底部导航');
  await expect(bottomNav.getByRole('button', { name: '首页' })).toBeVisible();
  await expect(bottomNav.getByRole('button', { name: '设置' })).toBeVisible();

  // nav.rs Anchor: anchor-default/default aria 页面目录; links 架构/组件/验证 hrefs
  const anchor = page.locator('[data-component-id="anchor-default"]');
  await expect(anchor).toHaveAttribute('data-component-variant', 'default');
  await expect(anchor).toHaveAttribute('aria-label', '页面目录');
  await expect(anchor.getByRole('link', { name: '架构' })).toHaveAttribute('href', '#architecture');
  await expect(anchor.getByRole('link', { name: '组件' })).toHaveAttribute('href', '#components');
  await expect(anchor.getByRole('link', { name: '验证' })).toHaveAttribute('href', '#verification');
});

test('AppShell BackTop FilterBar QuickFilterPills static contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // nav.rs AppShell: app-shell-default/default with sidebar/header/footer/content slots
  const shell = page.locator('[data-component-id="app-shell-default"]');
  await expect(shell).toHaveAttribute('data-component-variant', 'default');
  await expect(shell.locator('.app-shell-sidebar')).toBeVisible();
  await expect(shell.locator('.app-shell-header')).toContainText('AppShell');
  await expect(shell.locator('.app-shell-content')).toContainText('Content slot');
  await expect(shell.locator('.app-shell-footer')).toContainText('Footer');

  // nav.rs BackTop: back-top-default/default button aria/title 返回顶部; playground onclick -> terminal BackTop onclick
  const backTop = page.locator('[data-component-id="back-top-default"]');
  await expect(backTop).toHaveAttribute('data-component-variant', 'default');
  await expect(backTop).toHaveAttribute('aria-label', '返回顶部');
  await expect(backTop).toHaveText('↑');
  await backTop.click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('BackTop onclick');

  // nav.rs FilterBar: filter-bar-default/default, search input aria 搜索 placeholder 搜索…
  const filterBar = page.locator('[data-component-id="filter-bar-default"]');
  await expect(filterBar).toHaveAttribute('data-component-variant', 'default');
  await expect(filterBar.locator('input[type="search"]')).toHaveAttribute('aria-label', '搜索');
  await expect(filterBar.locator('input[type="search"]')).toHaveAttribute('placeholder', '搜索…');
  await expect(filterBar).toContainText('全部');
  await expect(filterBar).toContainText('已发布');
  await expect(filterBar).toContainText('草稿');

  // nav.rs QuickFilterPills: id quick-filter-pills-default/default role=group aria 快速筛选.
  // NOTE duplicate: FilterBar embeds QuickFilterPills (same id) earlier in DOM, so the standalone
  // instance is the second match; filtering by its 今天/本月 items pins it uniquely anyway.
  const pills = page.locator('[data-component-id="quick-filter-pills-default"]').filter({ hasText: '今天' });
  await expect(pills.first()).toHaveAttribute('data-component-variant', 'default');
  await expect(pills.first()).toHaveAttribute('role', 'group');
  await expect(pills.first()).toHaveAttribute('aria-label', '快速筛选');
  await expect(pills.first().getByRole('button', { name: '今天' })).toBeVisible();
  await expect(pills.first().getByRole('button', { name: '本周' })).toBeVisible();
  await expect(pills.first().getByRole('button', { name: '本月' })).toBeVisible();
});

test('Terminal LogStream AvatarGroup MetricRing static contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // data.rs Terminal: terminal-default/default aria-label=title dx serve; lines in pre
  const terminal = page.locator('[data-component-id="terminal-default"]');
  await expect(terminal).toHaveAttribute('data-component-variant', 'default');
  await expect(terminal).toHaveAttribute('aria-label', 'dx serve');
  await expect(terminal).toContainText('Compiled app_shell');
  await expect(terminal).toContainText('Client build completed successfully!');

  // data.rs LogStream: log-stream-default/default aria-label 构建日志, role=log body, 3 lines badge
  const logStream = page.locator('[data-component-id="log-stream-default"]');
  await expect(logStream).toHaveAttribute('data-component-variant', 'default');
  await expect(logStream).toHaveAttribute('aria-label', '构建日志');
  await expect(logStream.locator('.log-line')).toHaveCount(3);
  await expect(logStream.locator('.log-stream-body')).toHaveAttribute('role', 'log');
  await expect(logStream).toContainText('INFO Compiled service_mesh');
  await expect(logStream).toContainText('3 lines');

  // form.rs AvatarGroup: 6 names max=4 -> 4 .stitch-avatar + .avatar-extra +2 (aria 另有 2 人)
  const avatarGroup = page.locator('[data-component-id="avatar-group-default"]');
  await expect(avatarGroup).toHaveAttribute('data-component-variant', 'default');
  await expect(avatarGroup).toHaveAttribute('role', 'group');
  await expect(avatarGroup).toHaveAttribute('aria-label', '参与者');
  await expect(avatarGroup.locator('.stitch-avatar:not(.avatar-extra)')).toHaveCount(4);
  await expect(avatarGroup.locator('.stitch-avatar')).toHaveCount(5);
  await expect(avatarGroup.locator('.stitch-avatar.avatar-extra')).toHaveCount(1);
  await expect(avatarGroup.locator('.stitch-avatar.avatar-extra')).toHaveText('+2');
  await expect(avatarGroup.locator('.stitch-avatar.avatar-extra')).toHaveAttribute('aria-label', '另有 2 人');

  // data.rs MetricRing: metric-ring-default/default value72/max100 label 构建成功率 svg role=img aria 构建成功率 72%
  const metricRing = page.locator('[data-component-id="metric-ring-default"]');
  await expect(metricRing).toHaveAttribute('data-component-variant', 'default');
  await expect(metricRing.locator('svg')).toHaveAttribute('role', 'img');
  await expect(metricRing.locator('svg')).toHaveAttribute('aria-label', '构建成功率 72%');
  await expect(metricRing).toContainText('构建成功率');
});

test('SyncStatus ReleaseNotes Kbd FormField static contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // data.rs SyncStatus: status synced -> sync-status-synced/synced role=status class sync-synced
  const sync = page.locator('[data-component-id="sync-status-synced"]');
  await expect(sync).toHaveAttribute('data-component-variant', 'synced');
  await expect(sync).toHaveAttribute('role', 'status');
  await expect(sync).toHaveClass(/sync-synced/);
  await expect(sync).toContainText('SQLite WAL');
  await expect(sync).toContainText('2 条已同步');

  // data.rs ReleaseNotes: release-notes-default/default version v0.7.0 title 组件库更新 3 items
  const notes = page.locator('[data-component-id="release-notes-default"]');
  await expect(notes).toHaveAttribute('data-component-variant', 'default');
  await expect(notes).toContainText('v0.7.0');
  await expect(notes.getByRole('heading', { name: '组件库更新' })).toBeVisible();
  await expect(notes.locator('.release-notes-list li')).toHaveCount(3);
  await expect(notes).toContainText('新增 30+ 组件');

  // form.rs Kbd: kbd-combo/default aria Cmd K; keys ⌘ and K. Duplicate ids: ShortcutBar reuses Kbd (⌘+K/⌘+S), so pin by aria-label.
  const kbd = page.locator('[data-component-id="kbd-combo"][aria-label="Cmd K"]');
  await expect(kbd).toHaveAttribute('data-component-variant', 'default');
  await expect(kbd).toHaveAttribute('aria-label', 'Cmd K');
  await expect(kbd).toContainText('⌘');
  await expect(kbd.locator('.kbd')).toHaveCount(2);

  // form.rs FormField: form-field-default/default (error None); label 项目名称 + required span " *", help 可选说明
  const field = page.locator('[data-component-id="form-field-default"]');
  await expect(field.first()).toHaveAttribute('data-component-variant', 'default');
  await expect(field.first().locator('.field-label')).toContainText('项目名称');
  await expect(field.first().locator('.field-label .text-light-error')).toHaveText(' *');
  await expect(field.first()).toContainText('可选说明');
  await expect(field.first().locator('input')).toHaveAttribute('placeholder', '输入名称');
});

test('FAB and Countdown static contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // nav.rs FloatingActionButton: fab-default/default (type floating-action-button) button aria/title 新建
  const fab = page.locator('[data-component-id="fab-default"]');
  await expect(fab).toHaveAttribute('data-component-type', 'floating-action-button');
  await expect(fab).toHaveAttribute('data-component-variant', 'default');
  await expect(fab).toHaveAttribute('aria-label', '新建');
  await expect(fab).toHaveAttribute('title', '新建');
  await expect(fab.locator('svg')).toBeVisible();

  // feedback.rs Countdown: id countdown-blocks (NOT countdown-default), variant default, role=timer.
  // Per task: assert only id/variant/role, never the formatted ticking text.
  const countdown = page.locator('[data-component-id="countdown-blocks"]');
  await expect(countdown).toHaveAttribute('data-component-variant', 'default');
  await expect(countdown).toHaveAttribute('data-component-type', 'countdown');
  await expect(countdown).toHaveAttribute('role', 'timer');
  await expect(countdown).toHaveAttribute('aria-label', '发布倒计时');
  await expect(countdown.locator('.countdown-block')).toHaveCount(4);
});

test('Skeleton Loading Breadcrumb Tooltip existence on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // overlay.rs Skeleton: no data-*; class stitch-skeleton aria-hidden=true
  await expect(page.locator('.stitch-skeleton').first()).toBeVisible();
  await expect(page.locator('.stitch-skeleton').first()).toHaveAttribute('aria-hidden', 'true');
  // overlay.rs Loading: no data-*; class stitch-loading role=status text 加载中
  await expect(page.locator('.stitch-loading').first()).toBeVisible();
  await expect(page.locator('.stitch-loading').first()).toHaveAttribute('role', 'status');
  await expect(page.locator('.stitch-loading').first()).toContainText('加载中');
  // overlay.rs Breadcrumb: no data-*; class stitch-breadcrumb aria-label=breadcrumb crumbs 首页/组件/演练场
  await expect(page.locator('.stitch-breadcrumb')).toBeVisible();
  await expect(page.locator('.stitch-breadcrumb')).toContainText('演练场');
  // overlay.rs Tooltip: no data-*; class stitch-tooltip title=提示 text Tooltip
  await expect(page.locator('.stitch-tooltip')).toBeVisible();
  await expect(page.locator('.stitch-tooltip')).toHaveAttribute('title', '提示');
  await expect(page.locator('.stitch-tooltip')).toContainText('Tooltip');
});
