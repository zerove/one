import { expect, test } from '@playwright/test';

// Round14 last variants: the final two data-component-ids not covered by any e2e.
// Source contracts (verified by reading nav.rs):
// - Pagination (nav.rs L34, L52): rendered_variant = variant.unwrap_or("default");
//   id is "pagination-dark-mobile" iff rendered_variant == "dark-mobile", else
//   "pagination-default". Summary (nav.rs L37-45): with total_items and no
//   summary override, first = (page-1)*page_size+1, last = min(page*page_size,
//   total_items) -> "第 {first}–{last} 条，共 {total_items} 条记录".
//   Playground main instance (playground.rs L378) has no variant (default);
//   the tail appendix reuses the same page signal (init 1), total 8,
//   page_size 10, total_items 48, max_visible 4, so both render the summary
//   "第 1–10 条，共 48 条记录" and differ only by id/variant.
// - SplitButton (nav.rs L433-443): id/type/variant switch on `open`
//   (split-button-dark/open vs split-button-primary/default); when open it
//   renders ul.stitch-dropdown-menu[role=menu] with li > button[role=menuitem]
//   per item; choosing calls onchoose(value) then ontoggle(false).
//   Playground instance (playground.rs L678) is driven by the split_open
//   signal (init false, L51) with menu_items Web/Desktop/Mobile and label
//   "生成工程"; toggle button has aria-label "更多操作" (nav.rs L435) and
//   aria-expanded reflecting `open`.

test('Pagination dark-mobile variant locks id type variant and summary', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // Coexisting default instance on the same page: locate by id, not by type.
  const def = page.locator('[data-component-id="pagination-default"]');
  await expect(def).toHaveAttribute('data-component-type', 'pagination');
  await expect(def).toHaveAttribute('data-component-variant', 'default');
  await expect(def.locator('.pagination-summary')).toHaveText('第 1–10 条，共 48 条记录');

  const darkMobile = page.locator('[data-component-id="pagination-dark-mobile"]');
  await expect(darkMobile).toHaveCount(1);
  await expect(darkMobile).toHaveAttribute('data-component-type', 'pagination');
  await expect(darkMobile).toHaveAttribute('data-component-variant', 'dark-mobile');
  // Same rendering caliber as default (nav.rs L52 only changes the id):
  // same summary text, same controls (prev disabled at page=1, page 1 current).
  await expect(darkMobile.locator('.pagination-summary')).toHaveText('第 1–10 条，共 48 条记录');
  const controls = darkMobile.locator('.pagination-controls');
  await expect(controls.getByRole('button', { name: '上一页' })).toBeDisabled();
  await expect(controls.getByRole('button', { name: '1', exact: true })).toHaveAttribute('aria-current', 'page');
});

test('SplitButton open path switches to dark variant and menu, choose closes', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // The wrapper class is stable across open/close; the data-component-id flips.
  const split = page.locator('.stitch-split-button');
  await expect(split).toHaveCount(1);
  await expect(split).toHaveAttribute('data-component-id', 'split-button-primary');
  await expect(split).toHaveAttribute('data-component-type', 'split-button');
  await expect(split).toHaveAttribute('data-component-variant', 'default');
  await expect(split.locator('ul.stitch-dropdown-menu')).toHaveCount(0);
  const toggle = split.getByRole('button', { name: '更多操作' });
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  await expect(toggle).toHaveAttribute('aria-haspopup', 'menu');

  await toggle.click();
  await expect(split).toHaveAttribute('data-component-id', 'split-button-dark');
  await expect(split).toHaveAttribute('data-component-variant', 'open');
  await expect(toggle).toHaveAttribute('aria-expanded', 'true');
  const menu = split.locator('ul.stitch-dropdown-menu[role="menu"]');
  await expect(menu).toBeVisible();
  await expect(menu.getByRole('menuitem')).toHaveText(['Web', 'Desktop', 'Mobile']);

  await menu.getByRole('menuitem', { name: 'Desktop', exact: true }).click();
  await expect(split.locator('ul.stitch-dropdown-menu')).toHaveCount(0);
  await expect(split).toHaveAttribute('data-component-id', 'split-button-primary');
  await expect(split).toHaveAttribute('data-component-variant', 'default');
  await expect(page.locator('.scaffold-side .terminal')).toContainText('SplitButton onchoose: Desktop');

  await split.getByRole('button', { name: '生成工程', exact: true }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('SplitButton onclick');
});
