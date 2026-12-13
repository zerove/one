import { expect, test } from '@playwright/test';

test('Table standard variant contract on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
  const table = page.locator('[data-component-id="table-standard"]');
  await expect(table).toHaveAttribute('data-component-type', 'table');
  await expect(table).toHaveAttribute('data-component-variant', 'standard');
  await expect(table).toContainText('标准表格');
  await expect(table.locator('tbody tr')).toHaveCount(1);
  await expect(table).toContainText('Desktop');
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
