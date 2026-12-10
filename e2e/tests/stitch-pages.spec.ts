import { expect, test } from '@playwright/test';

test('Stitch scaffold page renders', async ({ page }) => {
  await page.goto('/scaffold', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '全端工程脚手架向导' }).first()).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText('1. 工程名称 (Crate Name)')).toBeVisible();
  await expect(page.getByText('4. 预置 Dioxus 0.7.0 原语套件 (31 类核心 + extended)')).toBeVisible();
  await expect(page.getByText('实时生成命令').first()).toBeVisible();
  await page.locator('#project-name').fill('my-test-app');
  await expect(page.locator('.command-bar code')).toContainText('one new my-test-app');
  await page.getByRole('button', { name: '模拟执行脚手架' }).click();
  await expect(page.getByText(/已生成模拟工程：my-test-app/)).toBeVisible();
});

test('Stitch diagnostics page renders', async ({ page }) => {
  await page.goto('/diagnostics', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '构建产物与全栈性能诊断' }).first()).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText('WASM Gzip 体积')).toBeVisible();
  await expect(page.getByText('#[server] 端点健康度')).toBeVisible();
});

test('Stitch workbench page renders', async ({ page }) => {
  await page.goto('/workbench', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: 'one-ui · 跨端统一组件原语' })).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText('全栈实时信号计数演练')).toBeVisible();
  await expect(page.getByRole('button', { name: '扩容实例' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'rsx! 组件' })).toBeVisible();
  await page.getByRole('button', { name: '扩容实例' }).click();
  await expect(page.locator('.kpi-value')).toHaveText('13', { timeout: 15_000 });
  await expect(page.getByText('已同步 SQLite：13')).toBeVisible();
});

test('Stitch full-stack template library renders filters inspector and CLI', async ({ page }) => {
  await page.goto('/templates', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '全栈工程模板库' }).first()).toBeVisible({ timeout: 15_000 });
  const grid = page.locator('.templates-grid');
  await expect(grid.getByRole('heading', { name: '双端电商工作台模板' })).toBeVisible();
  await expect(grid.getByRole('heading', { name: 'AI 本地知识库套件' })).toBeVisible();
  await expect(grid.getByRole('heading', { name: 'SaaS 多租户控制台' })).toBeVisible();
  await expect(grid.getByRole('heading', { name: '实时遥测监控面板' })).toBeVisible();

  await page.getByRole('button', { name: /AI 与流式响应/ }).click();
  await expect(grid.getByRole('heading', { name: '双端电商工作台模板' })).not.toBeVisible();
  await expect(grid.getByRole('heading', { name: 'AI 本地知识库套件' })).toBeVisible();
  await grid.getByRole('button', { name: '使用模板' }).first().click();
  await expect(page.locator('.templates-inspector .command-bar code')).toContainText('one new my-kb --template ai-knowledge');
  await expect(page.getByRole('button', { name: '复制生成命令' })).toBeVisible();
});

test('Progress renders dark variant with progressbar state', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const progress = page.locator('[data-component-id="progress-dark"]');
  await expect(progress).toHaveAttribute('data-component-variant', 'dark');
  await expect(progress).toHaveClass(/stitch-progress-dark/);
  const bar = progress.getByRole('progressbar', { name: 'SQLite WAL 同步' });
  await expect(bar).toHaveAttribute('aria-valuenow', '100');
  await expect(bar).toHaveAttribute('aria-valuemax', '100');
});

test('Pagination renders ellipsis and preserves edge pages', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const pagination = page.locator('[data-component-id="pagination-default"]');
  const controls = pagination.locator('.pagination-controls');
  await expect(controls.locator('.pagination-ellipsis')).toContainText('…');
  await expect(controls.getByRole('button', { name: '1', exact: true })).toBeVisible();
  await expect(controls.getByRole('button', { name: '8', exact: true })).toBeVisible();
});

test('Textarea renders default variant and live character counter', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const textarea = page.locator('[data-component-id="textarea-default"]');
  await expect(textarea).toHaveAttribute('data-component-variant', 'default');
  const counter = textarea.locator('.textarea-counter');
  await textarea.locator('textarea').fill('');
  await expect(counter).toHaveText('0 / 200');
  await textarea.locator('textarea').fill('a'.repeat(24));
  await expect(counter).toHaveText('24 / 200');
  await expect(textarea.locator('textarea')).toHaveAttribute('maxlength', '200');
});

test('FileUpload renders dropzone and opens native file chooser', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const dropzone = page.locator('[data-component-id="file-upload-dropzone"]');
  await expect(dropzone).toHaveAttribute('data-component-variant', 'dropzone');
  await expect(dropzone.locator('.file-upload-dropzone-icon', { hasText: 'cloud_upload' })).toBeVisible();
  await expect(dropzone.locator('.file-upload-dropzone-prompt')).toHaveText('点击选择或拖拽文件到此处');
  await expect(dropzone.locator('.file-upload-dropzone-hint')).toContainText('单文件最大 20 MB');

  const chooserPromise = page.waitForEvent('filechooser');
  await dropzone.locator('.file-upload-dropzone-prompt').click();
  const chooser = await chooserPromise;
  await expect(chooser.isMultiple()).toBe(true);
});

test('Tabs renders icons and switches rendered tabpanels', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const tabs = page.locator('[data-component-id="tabs-with-icon"]');
  await expect(tabs).toHaveAttribute('data-component-variant', 'with-icon');
  await expect(tabs.locator('.material-symbols-outlined', { hasText: 'laptop_mac' })).toBeVisible();
  await expect(tabs.getByRole('tabpanel')).toContainText('1280px');
  await tabs.getByRole('tab', { name: '移动端' }).click();
  await expect(tabs.getByRole('tabpanel')).toContainText('390px');
});

test('SortableSelectableTable sorts rows and tracks selection', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const table = page.locator('[data-component-id="table-sortable-selectable"]');
  const firstRow = table.locator('tbody tr').first();

  await expect(firstRow).toContainText('Desktop');
  await table.getByRole('checkbox', { name: '选择第 1 行' }).check();
  await expect(table.getByRole('checkbox', { name: '选择第 1 行' })).toBeChecked();

  await table.getByRole('button', { name: '平台' }).click();
  await table.getByRole('button', { name: '平台' }).click();
  await expect(firstRow).toContainText('Web');
  await expect(table.getByRole('checkbox', { name: '选择第 1 行' })).not.toBeChecked();

  await table.getByRole('checkbox', { name: '全选' }).check();
  await expect(table.locator('tbody input[type="checkbox"]:checked')).toHaveCount(3);
});

test('Stitch web portal playground and component docs render real primitives', async ({ page }) => {
  await page.goto('/portal', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '一套 Rust 代码，全端全栈极速交付' }).first()).toBeVisible({ timeout: 15_000 });
  await expect(page.getByRole('button', { name: '运行在线演练场' }).first()).toBeVisible();
  await expect(page.getByRole('button', { name: '立即开始' }).first()).toBeVisible();
  await expect(page.getByRole('heading', { name: '跨端组件库' }).first()).toBeVisible();

  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const demos = page.locator('.primitive-demo');
  await expect(demos).toHaveCount(31);
  await page.getByRole('button', { name: '触发事件' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Button onclick');
  await page.getByRole('checkbox', { name: '启用' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Checkbox onchange');

  await page.goto('/docs', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '跨端组件库' }).first()).toBeVisible({ timeout: 15_000 });
  await expect(page.locator('.component-docs-grid h2')).toHaveCount(31);
  await page.locator('#component-docs-search').fill('datepicker');
  await expect(page.locator('.component-docs-grid h2')).toHaveText(['DatePicker']);
  await page.locator('.component-docs-grid article').click();
  await expect(page.locator('.component-docs-inspector h2')).toHaveText('DatePicker');
  await expect(page.locator('.component-docs-inspector .code-block')).toContainText('DatePicker {');
  await expect(page.getByRole('button', { name: '复制示例' })).toBeVisible();
});

test('Signature clears painted canvas and emits onclear', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const root = page.locator('.stitch-signature').first();
  const canvas = root.locator('#stitch-signature');
  await expect(canvas).toBeVisible();

  await canvas.evaluate((node: HTMLCanvasElement) => {
    const ctx = node.getContext('2d')!;
    ctx.fillStyle = 'red';
    ctx.fillRect(0, 0, node.width, node.height);
  });
  const readPixel = () =>
    canvas.evaluate((node: HTMLCanvasElement) => {
      const ctx = node.getContext('2d')!;
      return Array.from(ctx.getImageData(0, 0, 1, 1).data);
    });

  expect(await readPixel()).toEqual([255, 0, 0, 255]);
  await root.getByRole('button', { name: '清空' }).click();
  expect(await readPixel()).toEqual([0, 0, 0, 0]);
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Signature onclear');
});
