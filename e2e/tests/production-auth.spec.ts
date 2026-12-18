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

  test('本地失效 token 会被清理并跳转到登录页', async ({ page }) => {
    await page.addInitScript(() => {
      window.localStorage.setItem('app.session', 'expired-or-invalid-token');
    });
    await page.goto('/', { waitUntil: 'domcontentloaded' });
    await expect(page.getByRole('heading', { name: '登录' })).toBeVisible({ timeout: 15_000 });
    await expect(page).toHaveURL(/\/login/);
  });

  test('服务端已撤销 token 会被清理并跳转到登录页', async ({ page }) => {
    const apiBase = process.env.E2E_API_BASE_URL || 'http://127.0.0.1:3100';
    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await page.getByLabel('用户名').fill(ADMIN.username);
    await page.getByLabel('密码').fill(ADMIN.password);
    await page.getByRole('button', { name: '登录' }).click();
    await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
      timeout: 15_000,
    });

    const token = await page.evaluate(() => window.localStorage.getItem('app.session'));
    expect(token).toBeTruthy();
    const logout = await page.request.post(`${apiBase}/api/auth/logout`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    expect(logout.status()).toBe(204);

    await page.goto('/', { waitUntil: 'domcontentloaded' });
    await expect(page.getByRole('heading', { name: '登录' })).toBeVisible({ timeout: 15_000 });
    await expect(page).toHaveURL(/\/login/);
  });

  test('服务列表后端 5xx 时显示错误提示', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await page.getByLabel('用户名').fill(ADMIN.username);
    await page.getByLabel('密码').fill(ADMIN.password);
    await page.getByRole('button', { name: '登录' }).click();
    await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
      timeout: 15_000,
    });

    await page.route('**/api/services*', async (route) => {
      await route.fulfill({
        status: 500,
        contentType: 'application/json',
        body: JSON.stringify({ error: { code: 'internal_error', message: 'boom' } }),
      });
    });
    await page.goto('/', { waitUntil: 'domcontentloaded' });
    await expect(page.getByText('无法加载服务列表', { exact: true })).toBeVisible({ timeout: 15_000 });
  });

  test('服务列表后端 403 时显示错误提示且不跳转登录', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await page.getByLabel('用户名').fill(ADMIN.username);
    await page.getByLabel('密码').fill(ADMIN.password);
    await page.getByRole('button', { name: '登录' }).click();
    await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
      timeout: 15_000,
    });

    await page.route('**/api/services*', async (route) => {
      await route.fulfill({
        status: 403,
        contentType: 'application/json',
        body: JSON.stringify({ error: { code: 'forbidden', message: 'forbidden' } }),
      });
    });
    await page.goto('/', { waitUntil: 'domcontentloaded' });
    await expect(page.getByText('无法加载服务列表', { exact: true })).toBeVisible({ timeout: 15_000 });
    await expect(page).not.toHaveURL(/\/login/);
  });

  test('工单列表后端 5xx 时显示错误提示', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await page.getByLabel('用户名').fill(ADMIN.username);
    await page.getByLabel('密码').fill(ADMIN.password);
    await page.getByRole('button', { name: '登录' }).click();
    await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
      timeout: 15_000,
    });

    await page.route('**/api/tickets*', async (route) => {
      await route.fulfill({
        status: 500,
        contentType: 'application/json',
        body: JSON.stringify({ error: { code: 'internal_error', message: 'boom' } }),
      });
    });
    await page.goto('/tickets', { waitUntil: 'domcontentloaded' });
    await expect(page.getByText('无法加载工单列表', { exact: true })).toBeVisible({ timeout: 15_000 });
  });

  test('工单列表后端 403 时显示错误提示且不跳转登录', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await page.getByLabel('用户名').fill(ADMIN.username);
    await page.getByLabel('密码').fill(ADMIN.password);
    await page.getByRole('button', { name: '登录' }).click();
    await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
      timeout: 15_000,
    });

    await page.route('**/api/tickets*', async (route) => {
      await route.fulfill({
        status: 403,
        contentType: 'application/json',
        body: JSON.stringify({ error: { code: 'forbidden', message: 'forbidden' } }),
      });
    });
    await page.goto('/tickets', { waitUntil: 'domcontentloaded' });
    await expect(page.getByText('无法加载工单列表', { exact: true })).toBeVisible({ timeout: 15_000 });
    await expect(page).not.toHaveURL(/\/login/);
  });

  test('viewer 真实角色登录后写操作被 403 拒绝', async ({ page }) => {
    const apiBase = process.env.E2E_API_BASE_URL || 'http://127.0.0.1:3100';
    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await page.getByLabel('用户名').fill(ADMIN.username);
    await page.getByLabel('密码').fill(ADMIN.password);
    await page.getByRole('button', { name: '登录' }).click();
    await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
      timeout: 15_000,
    });

    const adminToken = await page.evaluate(() => window.localStorage.getItem('app.session'));
    expect(adminToken).toBeTruthy();

    const username = `viewer-${Date.now()}`;
    const password = 'viewer-password-123';
    const createUser = await page.request.post(`${apiBase}/api/users`, {
      headers: { Authorization: `Bearer ${adminToken}` },
      data: { username, password, role: 'viewer' },
    });
    expect(createUser.status()).toBe(201);

    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await page.getByLabel('用户名').fill(username);
    await page.getByLabel('密码').fill(password);
    await page.getByRole('button', { name: '登录' }).click();
    await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
      timeout: 15_000,
    });

    const viewerToken = await page.evaluate(() => window.localStorage.getItem('app.session'));
    expect(viewerToken).toBeTruthy();

    const forbidden = await page.request.post(`${apiBase}/api/services`, {
      headers: { Authorization: `Bearer ${viewerToken}` },
      data: { id: `svc-${Date.now()}`, name: 'x', category: 'demo' },
    });
    expect(forbidden.status()).toBe(403);
    const body = await forbidden.json();
    expect(body.error.code).toBe('forbidden');
  });
});
