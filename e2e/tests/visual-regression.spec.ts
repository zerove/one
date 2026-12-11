import { expect, test } from '@playwright/test';

// Playground uses component assertions + responsive checks; full-page pixels are intentionally kept off volatile screenshots.
const PAGES = ['/portal', '/docs', '/templates', '/diagnostics'];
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
        await expect(page.locator('.web-subnav').first()).toBeVisible({ timeout: 15_000 });
        if (path === '/playground') {
          await expect(page.locator('.primitive-demo')).toHaveCount(31, { timeout: 15_000 });
          await expect(page.locator('.extended-demo').first()).toBeVisible({ timeout: 15_000 });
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
        await expect(page.locator('.web-subnav').first()).toBeVisible({ timeout: 5_000 });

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
