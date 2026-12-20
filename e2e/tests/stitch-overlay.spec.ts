import { expect, test } from '@playwright/test';

// P1b (round10): A 组 data-* 契约 + B 组 class/role 定位契约。
// 断言依据见 ~/.jcode/scratch/swarm-round10-e2e-p1b/REPORT.md（逐条源码核对）。
// 每条交互 test 独立 goto，隔离 playground 共享信号
// （text / segmented / open_dropdown / open_drawer）。

test('ConfirmDialog destructive alertdialog contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // 未打开时 ConfirmDialog 返回空 (overlay.rs:405-407)；先点 playground:439 入口按钮
  await expect(page.locator('[data-component-id="confirm-dialog-dark"]')).toHaveCount(0);
  await page.getByRole('button', { name: '打开 ConfirmDialog' }).click();
  const dialog = page.locator('[data-component-id="confirm-dialog-dark"]');
  await expect(dialog).toHaveAttribute('data-component-variant', 'destructive');
  await expect(dialog).toHaveAttribute('data-component-type', 'confirm-dialog');
  await expect(dialog).toHaveAttribute('role', 'alertdialog');
  await expect(dialog).toHaveAttribute('aria-modal', 'true');
  await expect(dialog).toContainText('确认清空离线 WAL 队列？');
  await dialog.getByRole('button', { name: '确认清空' }).click();
  // 事件已核 playground:448 `ConfirmDialog onconfirm`
  await expect(page.locator('.scaffold-side .terminal')).toContainText('ConfirmDialog onconfirm');
});

test('CopyButton switches default to copied variant on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  const copyBtn = page.locator('[data-component-id="copy-button-default"]');
  await expect(copyBtn).toHaveAttribute('data-component-variant', 'default');
  await expect(copyBtn).toHaveAttribute('data-component-type', 'copy-button');
  await expect(copyBtn).toContainText('复制命令');
  await copyBtn.click();
  const copied = page.locator('[data-component-id="copy-button-copied"]');
  await expect(copied).toHaveAttribute('data-component-variant', 'copied');
  await expect(copied).toContainText('已复制');
  await expect(page.locator('[data-component-id="copy-button-default"]')).toHaveCount(0);
});

test('PricingCard ChatBubble List Combobox static contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // PricingCard featured: feedback.rs:207-213; playground:700 featured=true price=¥99
  const pricing = page.locator('[data-component-id="pricing-card-featured"]');
  await expect(pricing).toHaveAttribute('data-component-variant', 'featured');
  await expect(pricing).toHaveAttribute('data-component-type', 'pricing-card');
  await expect(pricing).toHaveClass(/featured/);
  await expect(pricing).toContainText('¥99');
  await pricing.getByRole('button', { name: '升级' }).click();
  // 事件已核 playground:700 `PricingCard onclick`
  await expect(page.locator('.scaffold-side .terminal')).toContainText('PricingCard onclick');

  // ChatBubble 双变体: data.rs:565-571; playground:634 user / 635 assistant
  const chatUser = page.locator('[data-component-id="chat-bubble-user"]');
  await expect(chatUser).toHaveAttribute('data-component-variant', 'user');
  await expect(chatUser).toContainText('帮我生成全栈 Dioxus 工程。');
  const chatAssistant = page.locator('[data-component-id="chat-bubble-assistant"]');
  await expect(chatAssistant).toHaveAttribute('data-component-variant', 'assistant');
  await expect(chatAssistant).toContainText('已生成工程并运行检查。');

  // List ordered: id 恒 list-default 但 variant=ordered (data.rs:271-273); playground:550 ordered=true, 3 项
  const list = page.locator('[data-component-id="list-default"]');
  await expect(list).toHaveAttribute('data-component-variant', 'ordered');
  await expect(list).toHaveAttribute('data-component-type', 'list');
  await expect(list.locator('ol.stitch-list-items li')).toHaveCount(3);
  await expect(list.locator('ol.stitch-list-items li').first()).toContainText('Dioxus');

  // Combobox 只测静态契约：初始 value=segmented()="desktop" 非空 -> combobox-dark/filled
  // (form.rs:684-690; playground:25,494)。不测下拉：open 绑 open_dropdown 与 Dropdown 共享。
  const combobox = page.locator('[data-component-id="combobox-dark"]');
  await expect(combobox).toHaveAttribute('data-component-variant', 'filled');
  await expect(combobox).toHaveAttribute('data-component-type', 'combobox');
  await expect(combobox.locator('input')).toHaveValue('desktop');
  await expect(combobox.locator('input')).toHaveAttribute('aria-expanded', 'false');
  await expect(combobox.locator('input')).toHaveAttribute('aria-haspopup', 'listbox');
});

test('SearchBar filled switches to default when cleared on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // 初始 value=text()="Dioxus" 非空 -> search-bar-filled (form.rs:1188-1199; playground:9,457)
  const search = page.locator('[data-component-id="search-bar-filled"]');
  await expect(search).toHaveAttribute('data-component-variant', 'filled');
  await expect(search).toHaveAttribute('data-component-type', 'search-bar');
  await expect(search.locator('input[type="search"]')).toHaveValue('Dioxus');
  await search.locator('input[type="search"]').fill('');
  const cleared = page.locator('[data-component-id="search-bar-default"]');
  await expect(cleared).toHaveAttribute('data-component-variant', 'default');
  await expect(cleared.locator('input[type="search"]')).toHaveValue('');
});

test('Dropdown expanded and menuitem contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // Dropdown 无 data-* (overlay.rs:16-27)；初始 open_dropdown=false (playground:16,158-163)，3 项 platforms
  const dropdown = page.locator('.stitch-dropdown').first();
  const trigger = dropdown.locator('.stitch-dropdown-trigger');
  await expect(trigger).toContainText('更多');
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
  await expect(trigger).toHaveAttribute('aria-haspopup', 'menu');
  await expect(dropdown.locator('.stitch-dropdown-menu [role="menuitem"]')).toHaveCount(0);
  await trigger.click();
  await expect(trigger).toHaveAttribute('aria-expanded', 'true');
  await expect(dropdown.locator('.stitch-dropdown-menu [role="menuitem"]')).toHaveCount(3);
  await expect(dropdown.locator('.stitch-dropdown-menu [role="menuitem"]').first()).toContainText('desktop');
  // 事件已核 playground:162 `Dropdown ontoggle: {value}`
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Dropdown ontoggle: true');
});

test('Drawer panel appears on toggle on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // Drawer 无 data-* (overlay.rs:233-241)；open 后 aside.stitch-drawer-panel[role=dialog]
  // 注：与 ContextMenu 共用 open_drawer 信号，本 test 不测 ContextMenu。
  const drawer = page.locator('.stitch-drawer');
  await expect(drawer).toHaveCount(1);
  await expect(drawer.locator('.stitch-drawer-panel')).toHaveCount(0);
  const trigger = drawer.getByRole('button', { name: 'Drawer' });
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
  await expect(trigger).toHaveAttribute('aria-haspopup', 'dialog');
  await trigger.click();
  await expect(trigger).toHaveAttribute('aria-expanded', 'true');
  const panel = drawer.locator('.stitch-drawer-panel');
  await expect(panel).toHaveAttribute('role', 'dialog');
  await expect(panel).toContainText('抽屉内容');
});

test('Modal non-modal variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const modal = page.locator('[data-component-id="modal-non-modal-md"]');
  await expect(modal).toHaveCount(1);
  await expect(modal).toHaveAttribute('data-component-type', 'modal');
  await expect(modal).toHaveAttribute('data-component-variant', 'md');
  await expect(modal.locator('[role="dialog"]')).toHaveCount(0);
  await modal.getByRole('button', { name: 'Modal Non-modal' }).click();
  const dialog = modal.locator('[role="dialog"]');
  await expect(dialog).toHaveAttribute('aria-modal', 'false');
  await expect(dialog).toHaveClass(/stitch-modal-non-modal/);
  await expect(dialog).toContainText('非模态对话框内容');
  await dialog.getByRole('button', { name: '关闭弹窗' }).click();
  await expect(modal.locator('[role="dialog"]')).toHaveCount(0);
});

test('Modal dialog aria-modal contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // Modal 默认 md（overlay.rs）暴露 data-component-id/type/variant；open 后 role=dialog + aria-modal=true。
  const modal = page.locator('[data-component-id="modal-md"]').filter({ hasText: 'Modal' }).first();
  await expect(modal).toHaveCount(1);
  await expect(modal).toHaveAttribute('data-component-type', 'modal');
  await expect(modal).toHaveAttribute('data-component-variant', 'md');
  await expect(modal.locator('[role="dialog"]')).toHaveCount(0);
  const trigger = modal.getByRole('button', { name: 'Modal' });
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
  await trigger.click();
  await expect(trigger).toHaveAttribute('aria-expanded', 'true');
  const dialog = modal.locator('[role="dialog"]');
  await expect(dialog).toHaveAttribute('aria-modal', 'true');
  await expect(dialog).toHaveClass(/stitch-modal/);
  await expect(dialog).toContainText('对话框内容');
});

test('ServerAction click disables button and emits onclick on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // ServerAction 无 data-* (nav.rs:502-514)；pending=false 时显示 label 且未 disabled
  const serverAction = page.locator('.stitch-server-action');
  await expect(serverAction).toHaveCount(1);
  const button = serverAction.locator('button');
  await expect(button).toContainText('运行体检');
  await expect(button).toHaveAttribute('aria-busy', 'false');
  await expect(button).toBeEnabled();
  await button.click();
  // 点击后 playground:434 toggle server_pending -> disabled 且文本「体检中…」
  await expect(button).toBeDisabled();
  await expect(button).toContainText('体检中…');
  await expect(button).toHaveAttribute('aria-busy', 'true');
  await expect(page.locator('.scaffold-side .terminal')).toContainText('ServerAction onclick');
});

test('CommandPalette opens via entry button and chooses option on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // 未开返回空 (overlay.rs:490-492)；入口按钮 playground:360「打开 Cmd+K」
  await expect(page.locator('.command-palette')).toHaveCount(0);
  await page.getByRole('button', { name: '打开 Cmd+K' }).click();
  const palette = page.locator('.command-palette');
  await expect(palette).toHaveAttribute('role', 'dialog');
  await expect(palette).toHaveAttribute('aria-modal', 'true');
  await expect(palette).toHaveClass(/stitch-modal/);
  // option 为 <button role="option"> (overlay.rs:538)，首项见 playground:111-116
  await palette.getByRole('option', { name: 'one doctor --web --wasm' }).click();
  // 事件已核 playground:367 `CommandPalette onchoose: {value}`
  await expect(page.locator('.scaffold-side .terminal')).toContainText('CommandPalette onchoose: one doctor --web --wasm');
});
