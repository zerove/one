import { expect, test } from '@playwright/test';

const service = {
  id: 'svc-e2e',
  name: 'Auth Service E2E',
  category: 'Security',
  platforms: ['web'],
  status: 'healthy',
  latency_ms: 12,
  description: 'End-to-end smoke service',
};

test.beforeAll(async ({ request }) => {
  const response = await request.post('http://127.0.0.1:3000/api/services', {
    data: service,
  });
  expect(response.ok()).toBe(true);
});

test('services page lists live services and links to tickets', async ({ page }) => {
  await page.goto('/', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '统一服务网格控制台' })).toBeVisible({
    timeout: 15_000,
  });
  await expect(page.getByText('Auth Service E2E')).toBeVisible({ timeout: 15_000 });

  await page.getByRole('link', { name: '工单' }).click();
  await expect(page.getByRole('heading', { name: '工单视图' })).toBeVisible({
    timeout: 15_000,
  });
  await expect(page.getByText('暂无工单。')).toBeVisible({ timeout: 15_000 });
});
