import { expect, test } from '@playwright/test';

// 真实鉴权浏览器路径：仅在服务端以 AUTH_ENABLED=1 启动时运行。
// 默认 config（playwright.config.ts）用 AUTH_ENABLED=0，故本 spec 默认跳过，
// 避免污染现有 e2e.sh 门禁；可重复运行方式（自启自清，推荐）：
//   bash scripts/e2e-auth.sh
// 原理：scripts/e2e-auth.sh 以 AUTH_E2E_DATABASE_PATH=<临时库> 调
//   e2e/playwright.auth.config.ts（后端 3100 AUTH_ENABLED=1 + 前端 9110
//   SPA_API_BASE_URL 重写到 3100），跑完 trap 删除临时库；实测于 2026-12-15:
//   target/release/server（2026-12-13 构建）+ dx 产物 public（2026-12-14），
//   两用例（错误密码/正确登录）均通过。手工等价命令见 playwright.auth.config.ts 顶部。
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

  test('未登录访问受保护页会跳转到登录页', async ({ page }) => {
    await page.goto('/', { waitUntil: 'domcontentloaded' });
    await expect(page.getByRole('heading', { name: '登录' })).toBeVisible({ timeout: 15_000 });
    await expect(page).toHaveURL(/\/login/);
  });
});
