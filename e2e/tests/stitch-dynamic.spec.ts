import { expect, test } from '@playwright/test';

// Round13: the six former gap tests below are now positive contracts;
// dedicated per-branch contracts live in stitch-gaps13.spec.ts.
// Round12 dynamic variants: independently lock dynamic branches that earlier
// specs only mentioned in passing. Every interactive test does its own
// goto('/playground') to isolate shared signals (open_dropdown etc.).
// Source basis (read 2026-12-13, HEAD 38a128b + other lane's on-disk changes):
// - overlay.rs Popover: open -> popover-dark/open, closed -> popover-default/default
// - nav.rs SplitPane: vertical -> split-pane-dark/vertical, horizontal -> default
// - feedback.rs Affix: sticky -> affix-default/sticky, else affix-dark/static
// - feedback.rs ImagePreview: open -> image-preview-dark/open
// - feedback.rs SwipeAction: open -> swipe-action-dark/open, content button toggles
// - feedback.rs PullToRefresh: refreshing -> pull-to-refresh-loading/loading
// - feedback.rs InfiniteScroll: loading -> infinite-scroll-loading/loading
// - overlay.rs ConfirmDialog: destructive -> confirm-dialog-dark, else default
// - feedback.rs PricingCard: featured -> pricing-card-featured, else default
// - form.rs Combobox: listbox only when open (shared open_dropdown signal)
// - playground main onkeydown: Ctrl OR Meta + k toggles palette_open

async function gotoPlayground(page: import('@playwright/test').Page) {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
}

test('Popover open state switches id and variant and shows panel', async ({ page }) => {
  await gotoPlayground(page);
  // Closed: overlay.rs:360 popover-default / variant default, no panel.
  const closed = page.locator('[data-component-id="popover-default"]');
  await expect(closed).toHaveAttribute('data-component-variant', 'default');
  await expect(closed).toHaveAttribute('data-component-type', 'popover');
  await expect(closed.locator('.stitch-popover-panel')).toHaveCount(0);
  const trigger = closed.getByRole('button', { name: '显示 Popover' });
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
  await expect(trigger).toHaveAttribute('aria-haspopup', 'dialog');

  await trigger.click();

  // Open: id flips to popover-dark, variant open, panel with content appears.
  const open = page.locator('[data-component-id="popover-dark"]');
  await expect(open).toHaveAttribute('data-component-variant', 'open');
  await expect(open).toHaveAttribute('data-component-type', 'popover');
  await expect(page.locator('[data-component-id="popover-default"]')).toHaveCount(0);
  const panel = open.locator('.stitch-popover-panel');
  await expect(panel).toHaveAttribute('role', 'dialog');
  await expect(panel).toContainText('Popover content');
  await expect(open.getByRole('button', { name: '显示 Popover' })).toHaveAttribute('aria-expanded', 'true');
});

test('SplitPane dark branch: vertical instance renders dark/vertical', async ({ page }) => {
  await gotoPlayground(page);
  // nav.rs:337-338 vertical -> split-pane-dark/vertical, class vertical.
  // Round13: playground now has a vertical instance ("Split Pane Vertical").
  const pane = page.locator('[data-component-id="split-pane-dark"]');
  await expect(pane).toHaveAttribute('data-component-variant', 'vertical');
  await expect(pane).toHaveAttribute('data-component-type', 'split-pane');
  await expect(pane).toHaveClass(/vertical/);
  await expect(pane).toContainText('Split Pane Vertical');
  await expect(pane).toContainText('Vertical left');
  await expect(pane).toContainText('Vertical right');
  await expect(pane.locator('.split-pane-side')).toHaveCount(2);
});

test('Affix dark branch: static instance renders dark/static without top style', async ({ page }) => {
  await gotoPlayground(page);
  // feedback.rs:221-233 sticky=false -> affix-dark/static, style String::new()
  // (no top). Round13 static instance text "Static toolbar".
  const affix = page.locator('[data-component-id="affix-dark"]');
  await expect(affix).toHaveAttribute('data-component-variant', 'static');
  await expect(affix).toHaveAttribute('data-component-type', 'affix');
  await expect(affix).toContainText('Static toolbar');
  await expect(affix).not.toHaveAttribute('style', /top:/);
});

test('ImagePreview open state switches id to dark and shows dialog', async ({ page }) => {
  await gotoPlayground(page);
  // Closed: image-preview-default/default. Trigger button calls ontoggle(true).
  const closed = page.locator('[data-component-id="image-preview-default"]');
  await expect(closed).toHaveAttribute('data-component-variant', 'default');
  await expect(closed).toHaveAttribute('data-component-type', 'image-preview');
  await expect(closed.locator('.image-preview-overlay')).toHaveCount(0);

  await closed.getByRole('button', { name: '预览 示例图片' }).click();

  // Open: image-preview-dark/open with role=dialog overlay.
  const open = page.locator('[data-component-id="image-preview-dark"]');
  await expect(open).toHaveAttribute('data-component-variant', 'open');
  await expect(open).toHaveAttribute('data-component-type', 'image-preview');
  await expect(page.locator('[data-component-id="image-preview-default"]')).toHaveCount(0);
  const overlay = open.locator('.image-preview-overlay');
  await expect(overlay).toHaveAttribute('role', 'dialog');
  await expect(overlay).toHaveAttribute('aria-label', '示例图片');
  // Large img src is external (picsum.photos): per precedent assert src
  // contract only, never network load / visibility of the remote image.
  const largeImg = overlay.locator('img.image-preview-large');
  await expect(largeImg).toHaveCount(1);
  expect(await largeImg.getAttribute('src')).toContain('picsum.photos');
  expect(await largeImg.getAttribute('alt')).toBe('示例图片');

  // Close button returns to default id.
  await open.getByRole('button', { name: '关闭预览' }).click();
  await expect(page.locator('[data-component-id="image-preview-default"]')).toHaveAttribute('data-component-variant', 'default');
  await expect(page.locator('[data-component-id="image-preview-dark"]')).toHaveCount(0);
});

test('SwipeAction open state via content click switches id to dark', async ({ page }) => {
  await gotoPlayground(page);
  // feedback.rs SwipeAction: content button onclick ontoggle(!open), so a
  // plain click (no gesture) reaches the open branch.
  const closed = page.locator('[data-component-id="swipe-action-default"]');
  await expect(closed).toHaveAttribute('data-component-variant', 'default');
  await expect(closed).toHaveAttribute('data-component-type', 'swipe-action');
  await expect(closed.locator('.swipe-action-actions')).toHaveCount(0);

  await closed.getByRole('button', { name: '左滑/点击查看操作' }).click();

  const open = page.locator('[data-component-id="swipe-action-dark"]');
  await expect(open).toHaveAttribute('data-component-variant', 'open');
  await expect(open).toHaveClass(/open/);
  await expect(page.locator('[data-component-id="swipe-action-default"]')).toHaveCount(0);
  const actions = open.locator('.swipe-action-actions');
  await expect(actions.getByRole('button', { name: '归档' })).toBeVisible();
  await expect(actions.getByRole('button', { name: '删除' })).toBeVisible();

  // Choosing an action closes (ontoggle(false)) and emits onchoose.
  await actions.getByRole('button', { name: '归档' }).click();
  await expect(page.locator('[data-component-id="swipe-action-default"]')).toBeVisible();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('SwipeAction onchoose: 归档');
});

test('PullToRefresh loading branch: static refreshing instance locks loading contract', async ({ page }) => {
  await gotoPlayground(page);
  // feedback.rs:316 refreshing=true -> pull-to-refresh-loading/loading,
  // aria-busy=true, button disabled + "刷新中…". Round13 static
  // refreshing=true instance makes this stably reachable (the interactive
  // instance's transient set(true)->set(false) remains covered by idle test below via stitch-pages).
  const root = page.locator('[data-component-id="pull-to-refresh-loading"]');
  await expect(root).toHaveAttribute('data-component-variant', 'loading');
  await expect(root).toHaveAttribute('data-component-type', 'pull-to-refresh');
  await expect(root).toHaveAttribute('aria-busy', 'true');
  const button = root.locator('.pull-refresh-button');
  await expect(button).toContainText('刷新中…');
  await expect(button).toBeDisabled();
  await expect(root).toContainText('Loading refresh content');
});

test('InfiniteScroll loading branch: static loading instance locks loading contract', async ({ page }) => {
  await gotoPlayground(page);
  // feedback.rs:341 loading=true -> infinite-scroll-loading/loading + "加载中…",
  // items still listed, no "加载更多" button (loading branch wins over has_more).
  const root = page.locator('[data-component-id="infinite-scroll-loading"]');
  await expect(root).toHaveAttribute('data-component-variant', 'loading');
  await expect(root).toHaveAttribute('data-component-type', 'infinite-scroll');
  await expect(root.locator('.infinite-scroll-list p')).toHaveText(['Loading 1']);
  await expect(root).toContainText('加载中…');
  await expect(root.getByRole('button', { name: '加载更多' })).toHaveCount(0);
});

test('ConfirmDialog non-destructive branch: default instance opens as default', async ({ page }) => {
  await gotoPlayground(page);
  // overlay.rs:405-428 !open -> empty; destructive=false -> confirm-dialog-default/default.
  await expect(page.locator('[data-component-id="confirm-dialog-default"]')).toHaveCount(0);
  await page.getByRole('button', { name: '打开默认 ConfirmDialog' }).click();
  const def = page.locator('[data-component-id="confirm-dialog-default"]');
  await expect(def).toHaveAttribute('data-component-variant', 'default');
  await expect(def).toHaveAttribute('data-component-type', 'confirm-dialog');
  await expect(def).toHaveAttribute('role', 'alertdialog');
  await expect(def).toHaveAttribute('aria-label', '确认继续？');
  await expect(def).toContainText('此操作将继续执行。');
  await expect(page.locator('[data-component-id="confirm-dialog-dark"]')).toHaveCount(0);
});

test('PricingCard default branch: non-featured renders default without badge', async ({ page }) => {
  await gotoPlayground(page);
  // feedback.rs:201-213 featured=false -> pricing-card-default/default,
  // class without "featured", no "推荐" badge, cta class btn-outline, period "/ month".
  const def = page.locator('[data-component-id="pricing-card-default"]');
  await expect(def).toHaveAttribute('data-component-variant', 'default');
  await expect(def).toHaveAttribute('data-component-type', 'pricing-card');
  await expect(def).not.toHaveClass(/featured/);
  await expect(def).not.toContainText('推荐');
  await expect(def).toContainText('Basic');
  await expect(def).toContainText('¥0');
  await expect(def).toContainText('Basic widgets');
  await expect(def.getByRole('button', { name: '开始使用' })).toHaveClass(/btn-outline/);
});

test('Combobox dropdown opens listbox via toggle with filtered option', async ({ page }) => {
  await gotoPlayground(page);
  // Static first (isolated goto avoids Dropdown shared-signal interference):
  // initial value=segmented()="desktop" -> combobox-dark/filled, aria-expanded=false.
  const combobox = page.locator('[data-component-id="combobox-dark"]');
  await expect(combobox).toHaveAttribute('data-component-variant', 'filled');
  await expect(combobox).toHaveAttribute('data-component-type', 'combobox');
  const input = combobox.locator('input');
  await expect(input).toHaveValue('desktop');
  await expect(input).toHaveAttribute('aria-expanded', 'false');
  await expect(combobox.locator('[role="listbox"]')).toHaveCount(0);

  // form.rs: toggle button ontoggle(!open) shares open_dropdown with
  // Dropdown (playground:16,162,498). Value "desktop" filters platforms
  // [desktop,mobile,web] by contains(query) -> exactly 1 visible option.
  await combobox.locator('.stitch-combobox-toggle').click();
  await expect(input).toHaveAttribute('aria-expanded', 'true');
  const listbox = combobox.locator('[role="listbox"]');
  await expect(listbox).toBeVisible();
  const options = listbox.getByRole('option');
  await expect(options).toHaveCount(1);
  await expect(options.first()).toHaveText('desktop');

  // Selecting the option calls onchange + ontoggle(false): listbox closes.
  await options.first().click();
  await expect(combobox.locator('[role="listbox"]')).toHaveCount(0);
  await expect(input).toHaveAttribute('aria-expanded', 'false');
});

test('CommandPalette opens via Ctrl+K keyboard path and Enter chooses', async ({ page }) => {
  await gotoPlayground(page);
  // playground main onkeydown: key=="k" && (CONTROL || META) toggles
  // palette_open. Playwright Control+k satisfies CONTROL on Linux.
  await expect(page.locator('.command-palette')).toHaveCount(0);

  // Dioxus onkeydown is bound on <main>; the event bubbles from the focused
  // element. Clicking a non-focusable area leaves focus on <body>, whose
  // bubble path never passes <main>. Focus a button inside main (focus()
  // does not click), then Ctrl+K bubbles main -> handler toggles palette.
  await page.getByRole('button', { name: '触发事件' }).first().focus();
  await page.keyboard.press('Control+k');

  const palette = page.locator('.command-palette');
  await expect(palette).toHaveAttribute('role', 'dialog');
  await expect(palette).toHaveAttribute('aria-label', '全局命令面板');
  const listbox = palette.locator('[role="listbox"]');
  await expect(listbox).toBeVisible();
  // command_items has 4 entries; empty query shows all.
  await expect(listbox.getByRole('option')).toHaveCount(4);

  // Enter on the palette div chooses the active (first) item:
  // onchoose sets last_event "CommandPalette onchoose: <first item>" and closes.
  await palette.locator('input').focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('.scaffold-side .terminal')).toContainText('CommandPalette onchoose: one doctor --web --wasm');
  await expect(page.locator('.command-palette')).toHaveCount(0);
});
