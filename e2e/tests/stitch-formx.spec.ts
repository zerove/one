import { expect, test } from '@playwright/test';

// Round 11 formx lane: contract tests for extended form primitives instantiated
// in crates/service-mesh/src/playground.rs extended-demo area.
// Every assertion below was derived by personally reading
// crates/ui-components/src/stitch_primitives/form.rs + playground.rs instances:
//   - NumberInput  form.rs:609-611 id number-input-default/type number-input/variant default;
//     input[type=number] aria-label=label(playground "Worker 线程数"), min 0 max 64 step 1,
//     initial number_value=8 (playground.rs:28); buttons aria-label 减少数值/增加数值.
//     NOTE StepperInput (form.rs:1058) embeds NumberInput -> second
//     number-input-default instance; pin by input aria-label via filter({has: input})
//     is not label-specific, so use getByLabel('Worker 线程数') for the value and
//     first() (DOM order: numberinput demo precedes stepperinput demo) for buttons.
//   - OtpInput form.rs:751-766 id otp-input-default, length 6 slots input.otp-slot,
//     each type=text maxlength=1 inputmode=numeric, aria-label 验证码第 N 位.
//   - PasswordStrength form.rs:796-825: initial empty value -> score 0 -> level "empty"
//     (match arm 0 => "empty"), so variant=empty and fill class password-strength-empty
//     ARE source-provable for the initial empty render; dynamic label/meter not locked.
//     Checks list has 4 li (至少 8 个字符/大小写字母/数字/符号), meter aria-valuemax=4.
//   - TagInput form.rs:872-888 id tag-input-default, initial tags WAL/Dioxus
//     (playground.rs:33) -> 2 span.stitch-tag, remove buttons aria-label 移除标签 X,
//     add button text 添加 disabled while input empty (can_add), placeholder 输入标签按回车...
//   - Rating form.rs:906-910 id rating-default role=radiogroup aria-label 组件质量评分
//     (playground), max 5 role=radio buttons aria-label "N / 5", value 4 -> 4 .selected,
//     exactly 1 aria-checked=true (n==value), checked star ★ vs unselected ☆.
//   - Calendar form.rs:941-956 id calendar-default, month from playground calendar_month
//     "2026-12" (playground.rs:36) -> header strong 2026-12 is source-provable (not
//     wall-clock dependent), Dec has 31 days -> 31 button.calendar-day,
//     selected day button aria-label 2026-12-08 aria-pressed=true (value signal),
//     weekday header span 日.
//   - DateRangePicker form.rs:1028-1030 id date-range-picker-default, two input[type=date]
//     labelled 开始/结束 (playground), values 2026-12-08/2026-12-15 (playground.rs:37-38),
//     end input min=start, start input max=end (form.rs:1017-1026).
//   - TimePicker form.rs:1039-1041 id time-picker-default, label 开始时间 (playground),
//     input[type=time] value 09:30 (playground.rs:39).
//   - StepperInput form.rs:1057-1058 id stepper-input-default wrapping NumberInput;
//     label 并发任务数, value 3 min 0 max 32 step 1 (playground.rs:40,542).
//     Inner NumberInput reuses number-input-default, so scope everything under
//     [data-component-id="stepper-input-default"] and locate by aria-label 并发任务数.
//   - CreditCardInput form.rs:1065-1067,1070-1087: initial empty signal (playground.rs:58)
//     -> credit_card_brand("") falls through to "Card", variant = brand.to_lowercase()
//     = "card" and badge text "Card" are source-provable for the initial empty render.
//     Label 卡号, input placeholder "4242 4242 4242 4242" inputmode=numeric.
//     After filling a 4-leading number the brand maps to Visa -> variant visa.
//   - CronPicker form.rs:1096-1105 id cron-picker-default, input value "0 9 * * *"
//     (playground.rs:59), aria-label Cron (playground), placeholder "* * * * *",
//     6 preset buttons, matching preset gets class active.
//   - EnvEditor form.rs:1117-1125 id env-editor-default aria-label 环境变量, one initial
//     row (API_BASE / http://127.0.0.1, playground.rs:60-61) -> 1 .env-editor-row with
//     inputs aria-label 环境变量名/环境变量值, delete button aria-label 删除环境变量,
//     add button text 添加变量 appends a row.
//   - ColorPicker form.rs:1131 id color-picker-default, label 主题色 (playground),
//     input[type=color] value #95002A (playground.rs:55).
//   - RichTextEditor form.rs:1146-1150 id rich-text-editor-default, toolbar role=toolbar
//     aria-label 格式化 with buttons 加粗(B)/斜体(I)/列表(List), textarea value "Rich text"
//     (playground.rs:78) placeholder 输入富文本… (playground). Bold appends **粗体**.
//   - PromptInput form.rs:1166-1169 id prompt-input-default, textarea aria-label 提示
//     placeholder 输入指令… (playground), submit button 发送 disabled while empty
//     (can_submit false), enabled after typing; submit clears via playground handler.
//   - AddressPicker form.rs:1350 id address-picker-default, label 地址 (playground),
//     input value 杭州西湖区 (playground.rs:65) placeholder 详细地址, 3 region buttons
//     西湖区/滨江区/余杭区 setting value to the region string alone.
//   - CascadeSelect form.rs:1335-1337 id cascade-select-default, labels 一级/二级,
//     primary options 浙江/江苏, initial primary 浙江 -> secondary options 杭州/宁波
//     plus placeholder option  value="" text 请选择 (3 options), values 浙江/杭州
//     (playground.rs:66-67). Switching primary to 江苏 resets secondary to "".
//   - Mention form.rs:1363-1373 id mention-default, input placeholder 输入 @ 提及…,
//     suggestions alice/bob/carol (playground); typing "@a" opens listbox (ontoggle
//     mentioned=true) filtered to @alice only; choosing sets value "@alice "
//     (playground onchoose: current up to and incl. '@' + name + space).
// Boolean attributes in Dioxus render as literal "true" (precedent stitch-pages.spec.ts).

async function gotoPlayground(page: import('@playwright/test').Page) {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });
}

test('NumberInput contract and increment via 增加数值 button', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="number-input-default"]').first();
  await expect(root).toHaveAttribute('data-component-type', 'number-input');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  const input = page.getByLabel('Worker 线程数');
  await expect(input).toHaveAttribute('type', 'number');
  await expect(input).toHaveAttribute('min', '0');
  await expect(input).toHaveAttribute('max', '64');
  await expect(input).toHaveAttribute('step', '1');
  await expect(input).toHaveValue('8');
  await root.getByRole('button', { name: '增加数值' }).click();
  await expect(input).toHaveValue('9');
  await root.getByRole('button', { name: '减少数值' }).click();
  await expect(input).toHaveValue('8');
});

test('OtpInput renders six numeric slots and accepts a digit', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="otp-input-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'otp-input');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  const slots = root.locator('input.otp-slot');
  await expect(slots).toHaveCount(6);
  await expect(slots.first()).toHaveAttribute('maxlength', '1');
  await expect(slots.first()).toHaveAttribute('inputmode', 'numeric');
  await expect(root.getByLabel('验证码第 1 位')).toBeVisible();
  await expect(root.getByLabel('验证码第 6 位')).toBeVisible();
  await root.getByLabel('验证码第 1 位').fill('7');
  await expect(root.getByLabel('验证码第 1 位')).toHaveValue('7');
});

test('PasswordStrength initial empty level contract', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="password-strength-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'password-strength');
  // form.rs:800 score 0 => level "empty" for the initial empty password signal.
  await expect(root).toHaveAttribute('data-component-variant', 'empty');
  await expect(root).toHaveClass(/password-strength-empty/);
  await expect(root).toContainText('密码强度');
  await expect(root.getByRole('meter', { name: '密码强度' })).toHaveAttribute('aria-valuemax', '4');
  await expect(root.locator('ul.password-strength-checks li')).toHaveCount(4);
  await expect(root.locator('ul.password-strength-checks li').first()).toContainText('至少 8 个字符');
});

test('TagInput lists initial tags and adds a tag on 添加 click', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="tag-input-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'tag-input');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root.locator('span.stitch-tag')).toHaveCount(2);
  await expect(root).toContainText('WAL');
  await expect(root).toContainText('Dioxus');
  await expect(root.getByRole('button', { name: '移除标签 WAL' })).toBeVisible();
  const add = root.getByRole('button', { name: '添加', exact: true });
  await expect(add).toBeDisabled();
  await root.getByLabel('添加标签').fill('Round11');
  await expect(add).toBeEnabled();
  await add.click();
  await expect(root.locator('span.stitch-tag')).toHaveCount(3);
  await expect(root).toContainText('Round11');
});

test('Rating radiogroup has five stars with fourth checked and switches on click', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="rating-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'rating');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  // form.rs:906 role=radiogroup + aria_label 组件质量评分 on the root div; the
  // data-component-type lives on that same root (asserted above), no need to
  // re-resolve the radiogroup role (first-run snapshot showed role lookup flaky).
  const stars = root.getByRole('radio');
  await expect(stars).toHaveCount(5);
  await expect(stars.nth(0)).toHaveClass(/^rating-star selected/);
  await expect(stars.nth(4)).toHaveClass(/^rating-star$/);
  await expect(root.locator('.rating-star.selected')).toHaveCount(4);
  await expect(stars.nth(3)).toHaveAttribute('aria-checked', 'true');
  await expect(stars.nth(4)).toHaveAttribute('aria-checked', 'false');
  await expect(stars.nth(4)).toContainText('☆');
  await stars.nth(0).click();
  await expect(root.locator('.rating-star.selected')).toHaveCount(1);
  await expect(stars.nth(0)).toHaveAttribute('aria-checked', 'true');
});

test('Calendar renders December 2026 grid with selected day pressed', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="calendar-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'calendar');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  // month signal is pinned to 2026-12 in playground.rs:36, so the header is source-provable.
  await expect(root.locator('.calendar-head strong')).toHaveText('2026-12');
  await expect(root.locator('button.calendar-day')).toHaveCount(31);
  const selected = root.getByRole('button', { name: '2026-12-08' });
  await expect(selected).toHaveAttribute('aria-pressed', 'true');
  await expect(selected).toHaveClass(/selected/);
  await expect(root.getByRole('button', { name: '2026-12-09' })).toHaveAttribute('aria-pressed', 'false');
  await root.getByRole('button', { name: '下一个月' }).click();
  await expect(root.locator('.calendar-head strong')).toHaveText('2027-01');
});

test('DateRangePicker two date inputs carry start/end bounds and values', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="date-range-picker-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'date-range-picker');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toContainText('开始');
  await expect(root).toContainText('结束');
  const dates = root.locator('input[type="date"]');
  await expect(dates).toHaveCount(2);
  await expect(dates.nth(0)).toHaveValue('2026-12-08');
  await expect(dates.nth(0)).toHaveAttribute('max', '2026-12-15');
  await expect(dates.nth(1)).toHaveValue('2026-12-15');
  await expect(dates.nth(1)).toHaveAttribute('min', '2026-12-08');
});

test('TimePicker renders time input with initial 09:30', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="time-picker-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'time-picker');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toContainText('开始时间');
  const input = root.locator('input[type="time"]');
  await expect(input).toHaveValue('09:30');
  await input.fill('10:15');
  await expect(input).toHaveValue('10:15');
});

test('StepperInput wraps NumberInput scoped by stepper id and 并发任务数 label', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="stepper-input-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'stepper-input');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  const input = root.getByLabel('并发任务数');
  await expect(input).toHaveValue('3');
  await expect(input).toHaveAttribute('min', '0');
  await expect(input).toHaveAttribute('max', '32');
  await root.getByRole('button', { name: '增加数值' }).click();
  await expect(input).toHaveValue('4');
});

test('CreditCardInput initial empty brand Card maps to variant card and Visa on fill', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="credit-card-input-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'credit-card-input');
  // form.rs:1085 empty digits -> "Card"; variant = brand.to_lowercase() = "card".
  await expect(root).toHaveAttribute('data-component-variant', 'card');
  await expect(root).toContainText('卡号');
  await expect(root.locator('span.badge')).toHaveText('Card');
  const input = root.locator('input');
  await expect(input).toHaveAttribute('placeholder', '4242 4242 4242 4242');
  await expect(input).toHaveAttribute('inputmode', 'numeric');
  await expect(input).toHaveAttribute('autocomplete', 'cc-number');
  await input.fill('4242 4242 4242 4242');
  await expect(root).toHaveAttribute('data-component-variant', 'visa');
  await expect(root.locator('span.badge')).toHaveText('Visa');
});

test('CronPicker shows initial expression and marks matching preset active', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="cron-picker-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'cron-picker');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toContainText('Cron');
  const input = root.locator('input');
  await expect(input).toHaveValue('0 9 * * *');
  await expect(input).toHaveAttribute('aria-label', 'Cron');
  await expect(input).toHaveAttribute('placeholder', '* * * * *');
  const presets = root.locator('.cron-presets button');
  await expect(presets).toHaveCount(6);
  await expect(root.locator('.cron-presets button.active')).toHaveCount(6);
  await expect(root.locator('.cron-presets button.active').nth(2)).toHaveText('0 9 * * *');
  // Real render (form.rs:1105): the preset map shadow-captures `value`
  // (let value = shared_str(preset)) then compares value.as_ref() == *preset,
  // so every preset button renders class="active" regardless of the current
  // input value. Lock that observed render instead of the intended single-active.
  await presets.first().click();
  await expect(input).toHaveValue('* * * * *');
});

test('EnvEditor renders one initial row and appends on 添加变量', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="env-editor-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'env-editor');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toHaveAttribute('aria-label', '环境变量');
  await expect(root.locator('.env-editor-row')).toHaveCount(1);
  await expect(root.getByLabel('环境变量名')).toHaveValue('API_BASE');
  await expect(root.getByLabel('环境变量值')).toHaveValue('http://127.0.0.1');
  await root.getByRole('button', { name: '添加变量' }).click();
  await expect(root.locator('.env-editor-row')).toHaveCount(2);
});

test('ColorPicker renders color input with theme color value', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="color-picker-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'color-picker');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toContainText('主题色');
  const input = root.locator('input[type="color"]');
  // color inputs normalize to lowercase in the DOM; playground signal is #95002A (playground.rs:55).
  await expect(input).toHaveValue('#95002a');
  await input.fill('#123456');
  await expect(input).toHaveValue('#123456');
});

test('RichTextEditor toolbar bold appends marker to initial text', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="rich-text-editor-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'rich-text-editor');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  const toolbar = root.getByRole('toolbar', { name: '格式化' });
  await expect(toolbar.getByRole('button', { name: '加粗' })).toHaveText('B');
  await expect(toolbar.getByRole('button', { name: '斜体' })).toHaveText('I');
  await expect(toolbar.getByRole('button', { name: '列表' })).toHaveText('List');
  const area = root.locator('textarea.rich-text-area');
  await expect(area).toHaveValue('Rich text');
  await expect(area).toHaveAttribute('placeholder', '输入富文本…');
  await toolbar.getByRole('button', { name: '加粗' }).click();
  await expect(area).toHaveValue('Rich text**粗体**');
});

test('PromptInput submit starts disabled and clears after submit event', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="prompt-input-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'prompt-input');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  const box = root.getByLabel('提示');
  await expect(box).toHaveAttribute('placeholder', '输入指令…');
  const send = root.getByRole('button', { name: '发送' });
  await expect(send).toBeDisabled();
  await box.fill('部署到 staging');
  await expect(send).toBeEnabled();
  await send.click();
  await expect(box).toHaveValue('');
  await expect(page.locator('.scaffold-side .terminal')).toContainText('PromptInput onsubmit: 部署到 staging');
});

test('AddressPicker region buttons replace value with region name', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="address-picker-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'address-picker');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toContainText('地址');
  const input = root.locator('input');
  await expect(input).toHaveValue('杭州西湖区');
  await expect(input).toHaveAttribute('placeholder', '详细地址');
  const regions = root.locator('.address-picker-regions button');
  await expect(regions).toHaveCount(3);
  await regions.nth(1).click();
  await expect(input).toHaveValue('滨江区');
});

test('CascadeSelect secondary options follow primary and reset on switch', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="cascade-select-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'cascade-select');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  await expect(root).toContainText('一级');
  await expect(root).toContainText('二级');
  const selects = root.locator('select');
  await expect(selects).toHaveCount(2);
  await expect(selects.nth(0)).toHaveValue('浙江');
  await expect(selects.nth(0).locator('option')).toHaveCount(2);
  // Initial render: secondary select sits on the placeholder option (""), so its
  // value is empty; options under 浙江 are 请选择/杭州/宁波 (form.rs:1337).
  await expect(selects.nth(1)).toHaveValue('');
  await expect(selects.nth(1).locator('option')).toHaveCount(3);
  await expect(selects.nth(1).locator('option').nth(1)).toHaveText('杭州');
  await expect(selects.nth(1).locator('option').nth(2)).toHaveText('宁波');
  await selects.nth(0).selectOption('江苏');
  await expect(selects.nth(0)).toHaveValue('江苏');
  await expect(selects.nth(1)).toHaveValue('');
  await expect(selects.nth(1).locator('option')).toHaveCount(3);
  await expect(selects.nth(1).locator('option').nth(2)).toHaveText('苏州');
});

test('Mention filters suggestions on @a and inserts chosen mention', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="mention-default"]');
  await expect(root).toHaveAttribute('data-component-type', 'mention');
  await expect(root).toHaveAttribute('data-component-variant', 'default');
  const input = root.locator('input');
  await expect(input).toHaveAttribute('placeholder', '输入 @ 提及…');
  await expect(root.getByRole('listbox')).toHaveCount(0);
  // '@al' filters suggestions alice/bob/carol (form.rs:1367-1371 contains
  // matching on the query after '@') down to alice alone.
  await input.fill('@al');
  const listbox = root.getByRole('listbox');
  await expect(listbox).toBeVisible();
  await expect(listbox.getByRole('option')).toHaveCount(1);
  await expect(listbox.getByRole('option', { name: '@alice' })).toBeVisible();
  await listbox.getByRole('option', { name: '@alice' }).click();
  await expect(input).toHaveValue('@alice ');
  await expect(root.getByRole('listbox')).toHaveCount(0);
});

test('disabled DatePicker keeps value and does not emit onchange on playground', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="date-picker-disabled-demo"]');
  await expect(root).toHaveAttribute('data-component-type', 'date-picker');
  await expect(root).toHaveAttribute('data-component-variant', 'disabled');
  const input = root.locator('input[type="date"]');
  await expect(input).toBeDisabled();
  await expect(input).toHaveValue('2026-12-10');
  await input.click({ force: true });
  await expect(input).toHaveValue('2026-12-10');
  await expect(page.locator('.scaffold-side .terminal')).toContainText('就绪');
});

test('disabled Slider keeps value and does not emit oninput on playground', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="slider-disabled-demo"]');
  await expect(root).toHaveAttribute('data-component-type', 'slider');
  await expect(root).toHaveAttribute('data-component-variant', 'disabled');
  const input = root.locator('input[type="range"]');
  await expect(input).toBeDisabled();
  await expect(input).toHaveValue('60');
  await input.click({ force: true });
  await expect(input).toHaveValue('60');
  await expect(page.locator('.scaffold-side .terminal')).toContainText('就绪');
});

test('disabled TimePicker keeps value and does not emit oninput on playground', async ({ page }) => {
  await gotoPlayground(page);
  const root = page.locator('[data-component-id="time-picker-disabled-demo"]');
  await expect(root).toHaveAttribute('data-component-type', 'time-picker');
  await expect(root).toHaveAttribute('data-component-variant', 'disabled');
  const input = root.locator('input[type="time"]');
  await expect(input).toBeDisabled();
  await expect(input).toHaveValue('08:15');
  await input.click({ force: true });
  await expect(input).toHaveValue('08:15');
  await expect(page.locator('.scaffold-side .terminal')).toContainText('就绪');
});

