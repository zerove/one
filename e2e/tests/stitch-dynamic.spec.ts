import { expect, test } from '@playwright/test';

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

test('SplitPane dark branch gap: only horizontal instance reachable, static default locked', async ({ page }) => {
  await gotoPlayground(page);
  // nav.rs SplitPane: vertical -> split-pane-dark/vertical exists in source,
  // but playground:582 only instantiates orientation=horizontal. No vertical
  // entry exists, so the dark branch is a documented gap (see REPORT), not
  // hard-tested. Lock the reachable horizontal contract independently here.
  const pane = page.locator('[data-component-id="split-pane-default"]');
  await expect(pane).toHaveAttribute('data-component-variant', 'horizontal');
  await expect(pane).toHaveAttribute('data-component-type', 'split-pane');
  await expect(pane).toHaveClass(/horizontal/);
  await expect(page.locator('[data-component-id="split-pane-dark"]')).toHaveCount(0);
  await expect(pane.locator('.split-pane-side')).toHaveCount(2);
});

test('Affix dark branch gap: playground fixes sticky=true, static sticky locked', async ({ page }) => {
  await gotoPlayground(page);
  // feedback.rs Affix: sticky=false -> affix-dark/static. Playground:692
  // passes sticky: Some(true) with no toggle, so affix-dark is unreachable
  // from existing entries. Lock reachable sticky contract + dark absence.
  const affix = page.locator('[data-component-id="affix-default"]');
  await expect(affix).toHaveAttribute('data-component-variant', 'sticky');
  await expect(affix).toHaveAttribute('data-component-type', 'affix');
  await expect(affix).toHaveAttribute('style', /top: 12px/);
  await expect(affix).toContainText('Sticky toolbar');
  await expect(page.locator('[data-component-id="affix-dark"]')).toHaveCount(0);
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

test('PullToRefresh idle contract locked; loading state is transient by source', async ({ page }) => {
  await gotoPlayground(page);
  // feedback.rs: refreshing=true -> pull-to-refresh-loading/loading,
  // aria-busy=true, button disabled + "刷新中…". Playground onrefresh does
  // set(true) then set(false) synchronously in the same handler, so the
  // loading render is transient and not stably capturable. We lock the idle
  // contract and assert the loading id never persists (no timing-fragile
  // assertion on the transient frame). See REPORT.
  const root = page.locator('[data-component-id="pull-to-refresh-default"]');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toHaveAttribute('data-component-type', 'pull-to-refresh');
  await expect(root).toHaveAttribute('aria-busy', 'false');
  const button = root.locator('.pull-refresh-button');
  await expect(button).toContainText('下拉刷新 / 点击刷新');
  await expect(button).toBeEnabled();
  await expect(page.locator('[data-component-id="pull-to-refresh-loading"]')).toHaveCount(0);

  await button.click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('PullToRefresh onrefresh');
  // After the synchronous set(true)->set(false), idle contract holds again.
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toHaveAttribute('aria-busy', 'false');
  await expect(page.locator('[data-component-id="pull-to-refresh-loading"]')).toHaveCount(0);
});

test('InfiniteScroll loading branch gap: playground fixes loading=false', async ({ page }) => {
  await gotoPlayground(page);
  // feedback.rs: loading=true -> infinite-scroll-loading/loading + "加载中…".
  // Playground:803 passes loading: false literally with no signal, so the
  // loading branch is unreachable. Lock reachable default contract + absence.
  const root = page.locator('[data-component-id="infinite-scroll-default"]');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toHaveAttribute('data-component-type', 'infinite-scroll');
  await expect(root.locator('.infinite-scroll-list p')).toHaveText(['Item 1', 'Item 2', 'Item 3']);
  await expect(page.locator('[data-component-id="infinite-scroll-loading"]')).toHaveCount(0);
  await expect(root).not.toContainText('加载中…');
});

test('ConfirmDialog non-destructive branch gap: playground fixes destructive=true', async ({ page }) => {
  await gotoPlayground(page);
  // overlay.rs ConfirmDialog: destructive=false -> confirm-dialog-default.
  // Playground:444-448 passes destructive: Some(true); the only open entry
  // ("打开 ConfirmDialog") therefore reaches confirm-dialog-dark. The
  // default branch has no reachable entry: documented gap, not hard-tested.
  await expect(page.locator('[data-component-id="confirm-dialog-default"]')).toHaveCount(0);
  await page.getByRole('button', { name: '打开 ConfirmDialog' }).click();
  const dark = page.locator('[data-component-id="confirm-dialog-dark"]');
  await expect(dark).toHaveAttribute('data-component-variant', 'destructive');
  await expect(page.locator('[data-component-id="confirm-dialog-default"]')).toHaveCount(0);
});

test('PricingCard default branch gap: playground fixes featured=true', async ({ page }) => {
  await gotoPlayground(page);
  // feedback.rs PricingCard: featured=false -> pricing-card-default/default.
  // Playground:704 passes featured: Some(true); no non-featured instance
  // exists: documented gap, not hard-tested. Lock reachable featured contract.
  const featured = page.locator('[data-component-id="pricing-card-featured"]');
  await expect(featured).toHaveAttribute('data-component-variant', 'featured');
  await expect(featured).toHaveAttribute('data-component-type', 'pricing-card');
  await expect(page.locator('[data-component-id="pricing-card-default"]')).toHaveCount(0);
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
