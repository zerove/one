import { expect, test } from '@playwright/test';

// 真实鉴权浏览器路径：仅在服务端以 AUTH_ENABLED=1 启动时运行。
// 默认 config（playwright.config.ts）用 AUTH_ENABLED=0，故本 spec 默认跳过，
// 避免污染现有 e2e.sh 门禁；启用方式：
//   AUTH_ENABLED=1 SEED_ADMIN_USERNAME=admin SEED_ADMIN_PASSWORD=admin-password \
//     ../target/release/server &   # BIND_ADDR/DATABASE_PATH 自理
//   PRODUCTION_AUTH=1 npx playwright test production-auth.spec.ts --project=...（自备 webServer 时）
// 后端登录契约见 scripts/auth-smoke.sh（401 unauthorized / 403 forbidden）。
const ADMIN = { username: 'admin', password: 'admin-password' };
const ENABLED = process.env.PRODUCTION_AUTH === '1';

test.describe('production auth (AUTH_ENABLED=1)', () => {
  test.skip(!ENABLED, '需要 PRODUCTION_AUTH=1 且服务端以 AUTH_ENABLED=1 启动');

  test('错误密码提示并停留在登录页', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await page.getByLabel('用户名').fill(ADMIN.username);
    await page.getByLabel('密码').fill('wrong-password-once');
    await page.getByRole('button', { name: '登录' }).click();
    await expect(page.getByText('登录失败')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByRole('heading', { name: '登录' })).toBeVisible();
    await expect(page).toHaveURL(/\/login/);
  });

  test('登录成功进入控制台', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await page.getByLabel('用户名').fill(ADMIN.username);
    await page.getByLabel('密码').fill(ADMIN.password);
    await page.getByRole('button', { name: '登录' }).click();
    await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
      timeout: 15_000,
    });
    await expect(page.locator('.user-name')).toHaveText(ADMIN.username);
  });
});
