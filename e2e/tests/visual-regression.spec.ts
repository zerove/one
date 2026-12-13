import { expect, test } from '@playwright/test';

// Playground previously kept off volatile screenshots; now baselined at the same 0.05 threshold — see REPORT if event-terminal/clock lines jitter.
const PAGES = ['/portal', '/docs', '/templates', '/diagnostics', '/workbench', '/orders', '/scaffold', '/login', '/playground'];

// Portal-family pages mount WebSubnav; Shell pages use AppNav, and Login has no Shell.
const READY_SELECTORS: Record<string, string> = {
  '/portal': '.web-subnav',
  '/docs': '.web-subnav',
  '/templates': '.web-subnav',
  '/diagnostics': '.web-subnav',
  '/workbench': '.app-nav',
  '/orders': '.app-nav',
  '/scaffold': '.app-nav',
  '/login': '.login-card',
  // playground.rs:130 main.playground.scaffold-shell.playground-shell is the hydrated shell; also contains .web-subnav, so compatible with portal-family ready wait.
  '/playground': '.scaffold-shell',
};
const VIEWPORTS = [
  { name: 'mobile-390', width: 390, height: 844 },
  { name: 'desktop-1280', width: 1280, height: 800 },
];

for (const viewport of VIEWPORTS) {
  test.describe(viewport.name, () => {
    test.use({ viewport: { width: viewport.width, height: viewport.height } });

    for (const path of PAGES) {
      test(`${path} visual`, async ({ page }) => {
        await page.emulateMedia({ reducedMotion: 'reduce' });
        await page.addInitScript(() => {
          localStorage.setItem('one.theme', 'one');
          document.documentElement.setAttribute('data-theme', 'one');
        });
        await page.goto(path, { waitUntil: 'domcontentloaded' });
        await expect(page.locator('.app-shell, main').first()).toBeVisible({ timeout: 15_000 });
        const ready = page.locator(READY_SELECTORS[path]).first();
        await expect(ready).toBeVisible({ timeout: 15_000 });
        if (path === '/workbench') {
          await expect(page.locator('.wb-root')).toBeVisible({ timeout: 15_000 });
          await expect(page.getByRole('heading', { name: 'one-ui · 跨端统一组件原语' })).toBeVisible({ timeout: 15_000 });
        }
        if (path === '/orders') {
          await expect(page.locator('.orders-shell')).toBeVisible({ timeout: 15_000 });
          await expect(page.getByRole('heading', { name: '全栈订单队列' })).toBeVisible({ timeout: 15_000 });
          await expect(page.locator('tr.sc-row.active')).toHaveCount(1, { timeout: 15_000 });
        }
        if (path === '/scaffold') {
          await expect(page.getByRole('heading', { name: '全端工程脚手架向导' }).first()).toBeVisible({ timeout: 15_000 });
          await expect(page.locator('#project-name')).toBeVisible({ timeout: 15_000 });
          await expect(page.locator('.command-bar code')).toContainText('one new my-one-app', { timeout: 15_000 });
        }
        if (path === '/login') {
          await expect(page.locator('.login-card')).toBeVisible({ timeout: 15_000 });
          await expect(page.getByRole('heading', { name: '登录' })).toBeVisible({ timeout: 15_000 });
          // Lock the submit button to the filled btn-primary contract; the
          // 5% pixel tolerance cannot see this small element regress.
          const loginButton = page.locator('.login-actions button');
          await expect(loginButton).toHaveClass(/btn-primary/);
          const buttonStyle = await loginButton.evaluate((el) => {
            const style = getComputedStyle(el);
            return { backgroundColor: style.backgroundColor, padding: style.padding };
          });
          expect(buttonStyle.backgroundColor).not.toBe('rgba(0, 0, 0, 0)');
          expect(buttonStyle.backgroundColor).not.toBe('transparent');
          expect(buttonStyle.padding).toBe('10px 14px');
        }

        if (path === '/playground') {
          await expect(page.locator('.scaffold-shell')).toBeVisible({ timeout: 15_000 });
          await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
        }
        if (path === '/templates') {
          await expect(page.locator('.templates-grid')).toBeVisible({ timeout: 15_000 });
          await expect(page.locator('.tpl-card')).toHaveCount(4, { timeout: 15_000 });
        }
        await page.waitForLoadState('networkidle');
        await page.evaluate(() => document.fonts.ready);
        // Dioxus wasm 水合可能在首帧之后才完成布局/样式切换；等待两帧稳定
        // 再截图，避免在未水合的中间态采样（CI 快速机上尤其容易命中）。
        await page.evaluate(() => new Promise<void>((resolve) => {
          requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
        }));
        await expect(ready).toBeVisible({ timeout: 5_000 });

        await expect(page).toHaveScreenshot(`${viewport.name}-${path.slice(1) || 'home'}.png`, {
          fullPage: false,
          animations: 'disabled',
          maxDiffPixelRatio: 0.05,
          mask: [
            page.locator('.stitch-image-preview'),
            page.locator('.stitch-video-player'),
            page.locator('.stitch-audio-player'),
          ],
        });
      });
    }
  });
}
