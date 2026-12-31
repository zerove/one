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
  await expect(page.getByText('REST 端点健康度')).toBeVisible();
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

test('Progress default variant pairs with dark on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const def = page.locator('[data-component-id="progress-default"]');
  await expect(def).toHaveAttribute('data-component-variant', 'default');
  await expect(def).not.toHaveClass(/stitch-progress-dark/);
  await expect(def).toContainText('72%');
  const bar = def.getByRole('progressbar', { name: 'WASM Release 压缩中' });
  await expect(bar).toHaveAttribute('aria-valuenow', '72');
  await expect(bar).toHaveAttribute('aria-valuemax', '100');
});

test('Input Select Checkbox Radio Toggle Slider variant contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // Static contract assertions first: Checkbox/Toggle share one signal (checked),
  // which later interactions would flip.
  const inputTextInputs = page.locator('[data-component-id="input-field-text"]');
  await expect(inputTextInputs.first()).toHaveAttribute('data-component-variant', 'text');
  await expect(inputTextInputs.first().locator('input')).toHaveValue('Dioxus');
  const inputError = page.locator('[data-component-id="input-field-error"]').filter({ hasText: '此字段必填' });
  await expect(inputError).toHaveClass(/form-field-error/);
  await expect(inputError.getByRole('alert')).toContainText('此字段必填');
  await expect(inputError.locator('input')).toHaveAttribute('aria-invalid', 'true');
  await expect(page.locator('[data-component-id="input-field-disabled"]').first().locator('input')).toBeDisabled();
  await expect(page.locator('[data-component-id="input-field-readonly"]').first().locator('input')).toHaveAttribute('readonly', 'true');

  // Two 'select-native' instances exist (main demo + required variant);
  // the main demo is first in DOM order.
  const select = page.locator('[data-component-id="select-native"]').first();
  await expect(select).toHaveAttribute('data-component-variant', 'native');
  await expect(select).toHaveAttribute('data-component-type', 'select');
  await expect(select.locator('select')).toHaveValue('desktop');
  const selectError = page.locator('[data-component-id="select-native-error"]').filter({ hasText: '请选择有效选项' });
  await expect(selectError).toHaveClass(/form-field-error/);
  await expect(selectError).toContainText('请选择有效选项');
  await expect(page.locator('[data-component-id="select-native-disabled"]').first().locator('select')).toBeDisabled();

  // Three 'checkbox-checked' instances share the checked signal; pin the main demo by its label.
  const checkbox = page.locator('[data-component-id="checkbox-checked"]').filter({ hasText: '启用' });
  await expect(checkbox).toHaveAttribute('data-component-variant', 'checked');
  await expect(checkbox.locator('input[type="checkbox"]')).toBeChecked();

  const radioDesktop = page.locator('[data-component-id="radio-standard"]').filter({ hasText: 'Desktop' });
  await expect(radioDesktop).toHaveAttribute('data-component-type', 'radio');
  await expect(radioDesktop.locator('input[type="radio"]')).toBeChecked();

  // Two 'toggle-standard-on' instances: main 深色模式 demo and variants Disabled toggle (checked, no description).
  const toggle = page.locator('[data-component-id="toggle-standard-on"]').filter({ hasText: '深色模式' });
  await expect(toggle).toHaveAttribute('data-component-variant', 'on');
  await expect(toggle.locator('input[type="checkbox"]')).toBeChecked();
  await expect(page.locator('[data-component-id="toggle-with-description"]')).toContainText('补充说明');

  const slider = page.locator('[data-component-id="slider-discrete"]');
  await expect(slider).toHaveAttribute('data-component-variant', 'discrete');
  await expect(slider.locator('.slider-value')).toHaveText('42');

  // Behavior: main Input demo echoes into the terminal (playground Input oninput).
  await inputTextInputs.first().locator('input').fill('Round9');
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Input oninput: Round9');
});

test('Button variants lock btn-* contract and filled vs outline on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  const primary = page.locator('[data-component-id="button-primary"]').first();
  await expect(primary).toHaveAttribute('data-component-variant', 'primary');
  await expect(primary).toHaveClass(/btn-primary/);
  const secondary = page.locator('[data-component-id="button-secondary"]').filter({ hasText: '查看文档' });
  await expect(secondary).toHaveAttribute('data-component-variant', 'secondary');
  await expect(secondary).toHaveClass(/btn-outline/);
  await expect(secondary).not.toHaveClass(/btn-primary/);

  const iconButton = page.locator('[data-component-id="button-icon"]').first();
  await expect(iconButton).toHaveAttribute('data-component-variant', 'icon');
  await expect(iconButton).toHaveClass(/btn-outline/);
  await expect(iconButton).toHaveClass(/btn-icon/);
  await expect(iconButton.locator('svg')).toBeVisible();

  const withIcon = page.locator('[data-component-id="button-with-icon"]').filter({ hasText: '运行 dx serve' });
  await expect(withIcon).toHaveAttribute('data-component-variant', 'with-icon');
  await expect(withIcon).toHaveClass(/btn-primary/);
  await expect(withIcon.locator('svg')).toBeVisible();
  await expect(withIcon).toContainText('运行 dx serve');

  const disabled = page.locator('[data-component-id="button-primary-disabled"]');
  await expect(disabled).toHaveAttribute('data-component-variant', 'disabled');
  await expect(disabled).toBeDisabled();

  // Computed lock for the A1 core semantics (class assertions above guard the
  // Rust mapping; these two guard the CSS): primary must be filled, secondary
  // must stay transparent (outline). Padding is deliberately not locked here:
  // btn-* padding is shared viewport-sensitive chrome, unlike login's submit.
  const primaryBg = await primary.evaluate((el) => getComputedStyle(el).backgroundColor);
  expect(primaryBg).not.toBe('rgba(0, 0, 0, 0)');
  expect(primaryBg).not.toBe('transparent');
  const secondaryBg = await secondary.evaluate((el) => getComputedStyle(el).backgroundColor);
  expect(secondaryBg).toBe('rgba(0, 0, 0, 0)');

  await secondary.click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Button secondary');
  await iconButton.click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Button icon');
  await withIcon.click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Button with-icon');
});

test('Pagination renders ellipsis and preserves edge pages', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const pagination = page.locator('[data-component-id="pagination-default"]');
  await expect(pagination).toHaveAttribute('data-component-variant', 'default');
  const controls = pagination.locator('.pagination-controls');
  await expect(controls.locator('.pagination-ellipsis')).toContainText('…');
  await expect(controls.getByRole('button', { name: '1', exact: true })).toBeVisible();
  await expect(controls.getByRole('button', { name: '8', exact: true })).toBeVisible();
  // page=1 (playground) -> previous page disabled (nav.rs at_start).
  await expect(controls.getByRole('button', { name: '上一页' })).toBeDisabled();
  await controls.getByRole('button', { name: '8', exact: true }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Pagination onchange: 8');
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
  await expect(dropzone.locator('svg.file-upload-dropzone-icon[data-icon="cloud_upload"]')).toBeVisible();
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
  await expect(tabs.locator('svg[data-icon="laptop_mac"]')).toBeVisible();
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
  await expect(demos).toHaveCount(33);
  // Extended baseline (playground.rs `class: "card extended-demo"` articles):
  // pinning the exact count guards against silent drift when demo instances
  // are added or removed. When adding an extended-demo instance, update
  // this number in the same change. Initial value 95 is the source grep
  // count at round12 lane start; calibrate once against the live page.
  // Round13: +6 gaps13 instances (102 -> 108) in playground.rs tail.
  // Round14: +1 pagination dark-mobile instance (108 -> 109) in playground.rs tail.
  // Round15: +1 table standard empty-state instance (109 -> 110).
  // Round16: +2 slider error/disabled state demos (110 -> 112).
  // Round17: +2 timepicker error/disabled state demos (112 -> 114).
  // Round18: +2 accordion/tabs disabled state demos (114 -> 116).
  // Round19: +1 modal non-modal variant demo (116 -> 117).
  // Round20: +1 table pagination linkage demo (117 -> 118).
  const extended = page.locator('.extended-demo');
  await expect(extended).toHaveCount(118);
  await page.getByRole('button', { name: '触发事件', exact: true }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Button onclick');
  await page.getByRole('checkbox', { name: '启用' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Checkbox onchange');

  await page.goto('/docs', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '跨端组件库' }).first()).toBeVisible({ timeout: 15_000 });
  // 目录数随 Stitch 原语对齐扩展；新增条目时同步更新此计数（当前 129）。
  await expect(page.locator('.component-docs-grid h2')).toHaveCount(129);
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
  const root = page.locator('[data-component-id="signature-default"]');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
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

test('Alert Toast Badge tone variant contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // Alert: overlay.rs Alert variant mapping default->info; playground alert + alert variants.
  // alert-info has two instances (default + explicit info): use first()/filter, no unique assertion.
  const alertSuccess = page.locator('[data-component-id="alert-success"]');
  await expect(alertSuccess).toHaveAttribute('data-component-variant', 'success');
  await expect(alertSuccess).toHaveAttribute('data-component-type', 'alert');
  await expect(alertSuccess).toHaveAttribute('role', 'alert');
  await expect(alertSuccess).toContainText('全端构建通过。');
  await expect(page.locator('[data-component-id="alert-error"]')).toContainText('编译失败。');
  await expect(page.locator('[data-component-id="alert-warning"]')).toContainText('未配置生产数据库。');
  await page.locator('[data-component-id="alert-warning"]').getByRole('button', { name: '配置' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Alert action');
  await expect(page.locator('[data-component-id="alert-info"]').first()).toContainText('注意');

  // Toast: overlay.rs error->role=alert else role=status; playground toast + variants.
  // toast-default has two instances: do not assert uniqueness.
  const toastSuccess = page.locator('[data-component-id="toast-success"]');
  await expect(toastSuccess).toHaveAttribute('data-component-variant', 'success');
  await expect(toastSuccess).toHaveAttribute('role', 'status');
  await expect(toastSuccess).toContainText('已保存。');
  const toastError = page.locator('[data-component-id="toast-error"]').first();
  await expect(toastError).toHaveAttribute('data-component-variant', 'error');
  await expect(toastError).toHaveAttribute('role', 'alert');
  await toastError.getByRole('button', { name: '关闭通知' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Toast onclose');
  const toastAction = page.locator('[data-component-id="toast-default"]').filter({ hasText: '已复制。' });
  await toastAction.getByRole('button', { name: '撤销' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Toast action');

  // Badge: data.rs Badge variant mapping; badge-status has two instances (default + explicit status).
  const badgeNumeric = page.locator('[data-component-id="badge-numeric"]');
  await expect(badgeNumeric).toHaveAttribute('data-component-variant', 'numeric');
  await expect(badgeNumeric).toHaveClass(/badge-numeric/);
  await expect(badgeNumeric).toContainText('4');
  await expect(page.locator('[data-component-id="badge-success"]')).toHaveAttribute('data-component-variant', 'success');
  await expect(page.locator('[data-component-id="badge-dot"]')).toHaveAttribute('data-component-variant', 'dot');
  await expect(page.locator('[data-component-id="badge-status"]').first()).toContainText('31 core + extended');
});

test('Textarea error and Tabs horizontal secondary variants on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // Textarea error: form.rs has_error -> textarea-error/error + form-field-error; aria_invalid=true.
  const taError = page.locator('[data-component-id="textarea-error"]');
  await expect(taError).toHaveAttribute('data-component-variant', 'error');
  await expect(taError).toHaveAttribute('data-component-type', 'textarea');
  await expect(taError).toHaveClass(/form-field-error/);
  await expect(taError).toContainText('此字段为必填');
  await expect(taError.locator('textarea')).toHaveAttribute('aria-invalid', 'true');

  // Tabs horizontal: overlay.rs non-with-icon -> tabs-horizontal/horizontal; no panels -> no tabpanel.
  const tabs = page.locator('[data-component-id="tabs-horizontal"]');
  await expect(tabs).toHaveAttribute('data-component-variant', 'horizontal');
  await expect(tabs.getByRole('tabpanel')).toHaveCount(0);
  await tabs.getByRole('tab', { name: 'mobile' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Tabs onchange: mobile');
});

test('Accordion Card DatePicker and Banner contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // Accordion: overlay.rs renders body only when open; playground open_accordion init true.
  const acc = page.locator('[data-component-id="accordion-single"]');
  await expect(acc).toHaveAttribute('data-component-variant', 'single');
  await expect(acc.locator('.stitch-accordion-body')).toContainText('展开内容');
  await expect(acc.locator('.stitch-accordion-trigger')).toHaveAttribute('aria-expanded', 'true');
  await acc.locator('.stitch-accordion-trigger').click();
  await expect(acc.locator('.stitch-accordion-body')).toHaveCount(0);
  await expect(acc.locator('.stitch-accordion-trigger')).toHaveAttribute('aria-expanded', 'false');

  // Card: lib.rs default/explicit elevated -> card-elevated (two instances: main + variants);
  // pin variants instance by its title text via filter.
  await expect(page.locator('[data-component-id="card-elevated"]').filter({ hasText: 'Card Elevated' })).toHaveAttribute('data-component-variant', 'elevated');
  const cardAction = page.locator('[data-component-id="card-action"]');
  await expect(cardAction).toHaveAttribute('data-component-variant', 'action');
  await expect(cardAction).toContainText('action footer');

  // DatePicker: form.rs date-picker-default/default, input type=date, initial value 2026-12-07.
  const dp = page.locator('[data-component-id="date-picker-default"]');
  await expect(dp).toHaveAttribute('data-component-type', 'date-picker');
  await expect(dp).toHaveAttribute('data-component-variant', 'default');
  await expect(dp.locator('input[type="date"]')).toHaveValue('2026-12-07');
  await dp.locator('input[type="date"]').fill('2026-12-09');
  await expect(page.locator('.scaffold-side .terminal')).toContainText('DatePicker onchange: 2026-12-09');

  // Banner: feedback.rs status=success -> banner-success/success, role=status.
  const banner = page.locator('[data-component-id="banner-success"]');
  await expect(banner).toHaveAttribute('data-component-variant', 'success');
  await expect(banner).toHaveAttribute('role', 'status');
  await expect(banner).toContainText('Dioxus Fullstack Suite 已更新。');
});
