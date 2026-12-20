import { expect, test } from '@playwright/test';

test('Table standard variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const table = page.locator('[data-component-id="table-standard"]').filter({ hasText: '标准表格' }).first();
  await expect(table).toHaveAttribute('data-component-type', 'table');
  await expect(table).toHaveAttribute('data-component-variant', 'standard');
  await expect(table).toContainText('标准表格');
  await expect(table.locator('tbody tr')).toHaveCount(1);
  await expect(table).toContainText('Desktop');
});

test('Table pagination linkage contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const table = page.locator('[data-component-id="table-paged"]');
  const pager = page.locator('[data-component-id="pagination-table"]');
  await expect(table).toHaveAttribute('data-component-type', 'table');
  await expect(table).toContainText('分页联动表格');
  await expect(table.locator('tbody tr')).toHaveCount(2);
  await expect(table).toContainText('Desktop');
  await expect(table).toContainText('Web');
  await expect(table).not.toContainText('Mobile');
  await expect(pager).toContainText('第 1–2 条，共 4 条记录');
  await pager.getByRole('button', { name: '下一页' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Table Pagination onchange: 2');
  await expect(table.locator('tbody tr')).toHaveCount(2);
  await expect(table).toContainText('Mobile');
  await expect(table).toContainText('Server');
  await expect(table).not.toContainText('Desktop');
  await expect(pager).toContainText('第 3–4 条，共 4 条记录');
  await pager.getByRole('button', { name: '上一页' }).click();
  await expect(table).toContainText('Desktop');
  await expect(pager).toContainText('第 1–2 条，共 4 条记录');
});

test('Table compact density contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const table = page.locator('[data-component-id="table-compact"]');
  await expect(table).toHaveAttribute('data-component-type', 'table');
  await expect(table).toHaveAttribute('data-component-variant', 'standard');
  await expect(table).toHaveAttribute('data-component-density', 'compact');
  await expect(table).toHaveClass(/stitch-table-compact/);
  await expect(table).toContainText('紧凑表格');
  await expect(table.locator('tbody tr')).toHaveCount(2);
  await expect(table.locator('tbody td').first()).toHaveCSS('padding-top', '4px');
  const standard = page.locator('[data-component-id="table-standard"]').filter({ hasText: '标准表格' });
  await expect(standard).toHaveAttribute('data-component-density', 'comfortable');
  await expect(standard.locator('tbody td').first()).toHaveCSS('padding-top', '8px');
});

test('Accordion group variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const accordion = page.locator('[data-component-id="accordion-group"]');
  await expect(accordion).toHaveAttribute('data-component-type', 'accordion');
  await expect(accordion).toHaveAttribute('data-component-variant', 'group');
  const trigger = accordion.locator('button.stitch-accordion-trigger');
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
  await expect(trigger).toContainText('Accordion Group');
  await expect(accordion.locator('.stitch-accordion-body')).toHaveCount(0);
});

test('Accordion disabled variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const accordion = page.locator('[data-component-id="accordion-disabled"]');
  await expect(accordion).toHaveAttribute('data-component-type', 'accordion');
  await expect(accordion).toHaveAttribute('data-component-variant', 'single');
  const trigger = accordion.locator('button.stitch-accordion-trigger');
  await expect(trigger).toBeDisabled();
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
  await expect(accordion).toContainText('Accordion Disabled');
  await expect(accordion.locator('.stitch-accordion-body')).toHaveCount(0);
});

test('Tabs disabled variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const tabs = page.locator('[data-component-id="tabs-disabled"]');
  await expect(tabs).toHaveAttribute('data-component-type', 'tabs');
  await expect(tabs).toHaveAttribute('data-component-variant', 'horizontal');
  const tabButtons = tabs.locator('[role="tab"]');
  await expect(tabButtons).toHaveCount(3);
  await expect(tabButtons.nth(0)).toBeDisabled();
  await expect(tabButtons.nth(1)).toBeDisabled();
  await expect(tabButtons.nth(2)).toBeDisabled();
  await expect(tabButtons.nth(0)).toHaveAttribute('aria-selected', 'true');
});

test('Select readonly variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const select = page.locator('[data-component-id="select-native-readonly"]');
  await expect(select).toHaveAttribute('data-component-type', 'select');
  await expect(select).toHaveAttribute('data-component-variant', 'readonly');
  const control = select.locator('select');
  await expect(control).not.toBeDisabled();
  await expect(control).toHaveAttribute('aria-readonly', 'true');
  await expect(control).toHaveValue('desktop');
  await control.selectOption('web');
  await expect(page.locator('.scaffold-side .terminal')).not.toContainText('Select Readonly onchange');
});

test('Select multiple variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const select = page.locator('[data-component-id="select-multiple"]');
  await expect(select).toHaveAttribute('data-component-type', 'select');
  await expect(select).toHaveAttribute('data-component-variant', 'multiple');
  const desktop = select.getByRole('checkbox', { name: 'desktop' });
  const web = select.getByRole('checkbox', { name: 'web' });
  const mobile = select.getByRole('checkbox', { name: 'mobile' });
  await expect(desktop).toBeChecked();
  await expect(web).toBeChecked();
  await expect(mobile).not.toBeChecked();
  await mobile.check();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Select Multiple onchange: desktop,web,mobile');
  await desktop.uncheck();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('Select Multiple onchange: web,mobile');
});

test('DatePicker error variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const picker = page.locator('[data-component-id="date-picker-error"]');
  await expect(picker).toHaveAttribute('data-component-type', 'date-picker');
  await expect(picker).toHaveAttribute('data-component-variant', 'error');
  await expect(picker).toHaveClass(/form-field-error/);
  await expect(picker).toContainText('日期超出可选范围');
  await expect(picker.locator('input[type="date"]')).toHaveAttribute('aria-invalid', 'true');
});

test('DatePicker disabled variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const picker = page.locator('[data-component-id="date-picker-disabled"]');
  await expect(picker).toHaveAttribute('data-component-type', 'date-picker');
  await expect(picker).toHaveAttribute('data-component-variant', 'disabled');
  await expect(picker).toHaveClass(/form-field-disabled/);
  await expect(picker.locator('input[type="date"]')).toBeDisabled();
});

test('TimePicker error variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const picker = page.locator('[data-component-id="time-picker-error"]');
  await expect(picker).toHaveAttribute('data-component-type', 'time-picker');
  await expect(picker).toHaveAttribute('data-component-variant', 'error');
  await expect(picker).toHaveClass(/form-field-error/);
  await expect(picker).toContainText('时间格式无效或超出可选范围');
  await expect(picker.locator('input[type="time"]')).toHaveAttribute('aria-invalid', 'true');
  await expect(picker.locator('.field-label')).toContainText('*');
});

test('TimePicker disabled variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const picker = page.locator('[data-component-id="time-picker-disabled"]');
  await expect(picker).toHaveAttribute('data-component-type', 'time-picker');
  await expect(picker).toHaveAttribute('data-component-variant', 'disabled');
  await expect(picker).toHaveClass(/form-field-disabled/);
  await expect(picker).toContainText('时间窗口已锁定');
  await expect(picker.locator('input[type="time"]')).toBeDisabled();
  await expect(picker.locator('input[type="time"]')).toHaveValue('08:15');
});

test('FileUpload default variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  // file-upload-default also renders in the main fileupload demo; pin the new
  // extended instance by its unique label/description.
  const upload = page.locator('[data-component-id="file-upload-default"]').filter({ hasText: 'Default upload' });
  await expect(upload).toHaveAttribute('data-component-type', 'file-upload');
  await expect(upload).toHaveAttribute('data-component-variant', 'default');
  await expect(upload).toContainText('请选择单个文件');
  await expect(upload.locator('input[type="file"]')).toHaveAttribute('aria-invalid', 'false');
});

test('FileUpload error variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const upload = page.locator('[data-component-id="file-upload-error"]');
  await expect(upload).toHaveAttribute('data-component-type', 'file-upload');
  await expect(upload).toHaveAttribute('data-component-variant', 'error');
  await expect(upload).toHaveClass(/form-field-error/);
  await expect(upload).toContainText('文件类型不支持');
  await expect(upload.locator('input[type="file"]')).toHaveAttribute('aria-invalid', 'true');
});

test('Checkbox standard unchecked variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const checkbox = page.locator('[data-component-id="checkbox-standard"]').filter({ hasText: 'Standard unchecked' });
  await expect(checkbox).toHaveAttribute('data-component-type', 'checkbox');
  await expect(checkbox).toHaveAttribute('data-component-variant', 'standard');
  await expect(checkbox.locator('input[type="checkbox"]')).not.toBeChecked();
});

test('SplitPane vertical/dark variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  // nav.rs:332-338 vertical -> stitch-split-pane vertical, split-pane-dark/vertical.
  const pane = page.locator('[data-component-id="split-pane-dark"]');
  await expect(pane).toHaveAttribute('data-component-type', 'split-pane');
  await expect(pane).toHaveAttribute('data-component-variant', 'vertical');
  await expect(pane).toHaveClass(/vertical/);
  await expect(pane).toContainText('Vertical left');
  await expect(pane).toContainText('Vertical right');
  await expect(pane.locator('.split-pane-side')).toHaveCount(2);
});

test('Affix static/dark variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  // feedback.rs:228-233 sticky=false -> style empty, affix-dark/static.
  const affix = page.locator('[data-component-id="affix-dark"]');
  await expect(affix).toHaveAttribute('data-component-type', 'affix');
  await expect(affix).toHaveAttribute('data-component-variant', 'static');
  await expect(affix).toContainText('Static toolbar');
  await expect(affix).not.toHaveAttribute('style', /top:/);
});

test('PricingCard default variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  // feedback.rs:201-213 featured=false -> pricing-card-default/default, no badge, btn-outline.
  const card = page.locator('[data-component-id="pricing-card-default"]');
  await expect(card).toHaveAttribute('data-component-type', 'pricing-card');
  await expect(card).toHaveAttribute('data-component-variant', 'default');
  await expect(card).not.toHaveClass(/featured/);
  await expect(card).toContainText('¥0');
  await expect(card.getByRole('button', { name: '开始使用' })).toHaveClass(/btn-outline/);
});

test('InfiniteScroll loading variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  // feedback.rs:341 loading=true wins over has_more=true: no load-more button.
  const root = page.locator('[data-component-id="infinite-scroll-loading"]');
  await expect(root).toHaveAttribute('data-component-type', 'infinite-scroll');
  await expect(root).toHaveAttribute('data-component-variant', 'loading');
  await expect(root.locator('.infinite-scroll-list p')).toHaveText(['Loading 1']);
  await expect(root).toContainText('加载中…');
  await expect(root.getByRole('button', { name: '加载更多' })).toHaveCount(0);
});

test('PullToRefresh loading variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  // feedback.rs:316 refreshing=true -> loading/loading, aria-busy=true, disabled.
  const root = page.locator('[data-component-id="pull-to-refresh-loading"]');
  await expect(root).toHaveAttribute('data-component-type', 'pull-to-refresh');
  await expect(root).toHaveAttribute('data-component-variant', 'loading');
  await expect(root).toHaveAttribute('aria-busy', 'true');
  await expect(root.locator('.pull-refresh-button')).toContainText('刷新中…');
  await expect(root.locator('.pull-refresh-button')).toBeDisabled();
});

test('ConfirmDialog default variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  // overlay.rs:405-428 closed renders empty; destructive=false -> default/default.
  await expect(page.locator('[data-component-id="confirm-dialog-default"]')).toHaveCount(0);
  await page.getByRole('button', { name: '打开默认 ConfirmDialog' }).click();
  const dialog = page.locator('[data-component-id="confirm-dialog-default"]');
  await expect(dialog).toHaveAttribute('data-component-type', 'confirm-dialog');
  await expect(dialog).toHaveAttribute('data-component-variant', 'default');
  await expect(dialog).toHaveAttribute('role', 'alertdialog');
  await expect(dialog).toHaveAttribute('aria-label', '确认继续？');
  await expect(dialog).toContainText('此操作将继续执行。');
});
