import { expect, test } from '@playwright/test';

// 服务端以 AUTH_ENABLED=0 启动，并植入 admin / admin-password；
// `POST /api/auth/login` 不随鉴权关闭，仍校验真实账号。
const ADMIN = { username: 'admin', password: 'admin-password' };

test('登录页显示', async ({ page }) => {
  await page.goto('/login', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '登录' })).toBeVisible({ timeout: 15_000 });
  await expect(page.getByLabel('用户名')).toBeVisible();
  await expect(page.getByLabel('密码')).toBeVisible();
  await expect(page.getByRole('button', { name: '登录' })).toBeVisible();
});

test('错误密码提示', async ({ page }) => {
  await page.goto('/login', { waitUntil: 'domcontentloaded' });
  await page.getByLabel('用户名').fill(ADMIN.username);
  await page.getByLabel('密码').fill('wrong-password');
  await page.getByRole('button', { name: '登录' }).click();
  await expect(page.getByText('登录失败')).toBeVisible({ timeout: 15_000 });
  // 仍在登录页
  await expect(page.getByRole('heading', { name: '登录' })).toBeVisible();
});

test('登录成功进入控制台，登出回到登录页', async ({ page }) => {
  await page.goto('/login', { waitUntil: 'domcontentloaded' });
  await page.getByLabel('用户名').fill(ADMIN.username);
  await page.getByLabel('密码').fill(ADMIN.password);
  await page.getByRole('button', { name: '登录' }).click();

  // 进入原有 Service 页
  await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
    timeout: 15_000,
  });
  // 导航栏显示当前用户与角色
  await expect(page.locator('.user-name')).toHaveText('admin');
  await expect(page.locator('.badge-role-admin')).toBeVisible();

  // 登出回到登录页
  await page.getByRole('button', { name: '登出' }).click();
  await expect(page.getByRole('heading', { name: '登录' })).toBeVisible({ timeout: 15_000 });
});
