import { expect, test } from '@playwright/test';

// data/nav extended primitives instantiated in playground.rs extended-demo area.
// Each assertion derived from source: data.rs, nav.rs, form.rs (Avatar),
// lib.rs (EmptyState), feedback.rs (VirtualList) + playground.rs instance args.

test('Descriptions KeyValue StatCard StatisticTrend contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // data.rs Descriptions: section.stitch-descriptions descriptions-default/descriptions/default, title h3, dl.descriptions-grid > div.description-item (dt+dd) x2
  // playground: title 项目信息, items (平台, Desktop + Mobile + Web), (状态, Ready)
  const descriptions = page.locator('[data-component-id="descriptions-default"]');
  await expect(descriptions).toHaveAttribute('data-component-type', 'descriptions');
  await expect(descriptions).toHaveAttribute('data-component-variant', 'default');
  await expect(descriptions).toHaveClass(/stitch-descriptions/);
  await expect(descriptions.locator('h3')).toHaveText('项目信息');
  await expect(descriptions.locator('.description-item')).toHaveCount(2);
  await expect(descriptions.locator('.description-item').first().locator('dt')).toHaveText('平台');
  await expect(descriptions.locator('.description-item').first().locator('dd')).toHaveText('Desktop + Mobile + Web');
  await expect(descriptions.locator('.description-item').nth(1).locator('dt')).toHaveText('状态');
  await expect(descriptions.locator('.description-item').nth(1).locator('dd')).toHaveText('Ready');

  // data.rs KeyValue: section.stitch-key-value key-value-default/key-value/default, div.key-value-list > div.key-value-row x2 (span.key-value-key/value)
  // playground: title 版本, items (Rust, 1.85+), (Dioxus, 0.7)
  const keyValue = page.locator('[data-component-id="key-value-default"]');
  await expect(keyValue).toHaveAttribute('data-component-type', 'key-value');
  await expect(keyValue).toHaveAttribute('data-component-variant', 'default');
  await expect(keyValue.locator('h3')).toHaveText('版本');
  await expect(keyValue.locator('.key-value-row')).toHaveCount(2);
  await expect(keyValue.locator('.key-value-row').first().locator('.key-value-key')).toHaveText('Rust');
  await expect(keyValue.locator('.key-value-row').first().locator('.key-value-value')).toHaveText('1.85+');
  await expect(keyValue.locator('.key-value-row').nth(1).locator('.key-value-key')).toHaveText('Dioxus');
  await expect(keyValue.locator('.key-value-row').nth(1).locator('.key-value-value')).toHaveText('0.7');

  // data.rs StatCard: article.stitch-stat-card stat-card-default/stat-card/default, span.field-label, strong.stat-card-value, span.kpi-note, span.stat-card-trend
  // playground: label WASM Gzip, value 1.42 MB, note release, trend -8%
  const statCard = page.locator('[data-component-id="stat-card-default"]');
  await expect(statCard).toHaveAttribute('data-component-type', 'stat-card');
  await expect(statCard).toHaveAttribute('data-component-variant', 'default');
  await expect(statCard).toHaveClass(/stitch-stat-card/);
  await expect(statCard.locator('.field-label')).toHaveText('WASM Gzip');
  await expect(statCard.locator('.stat-card-value')).toHaveText('1.42 MB');
  await expect(statCard.locator('.kpi-note')).toHaveText('release');
  await expect(statCard.locator('.stat-card-trend')).toHaveText('-8%');

  // data.rs StatisticTrend direction=down -> trend=down, id statistic-trend-down, class trend-down, icon ↓, delta span aria-label "down 12%"
  // playground: label 构建耗时, value 14.2s, delta 12%, note 本周
  const statTrend = page.locator('[data-component-id="statistic-trend-down"]');
  await expect(statTrend).toHaveAttribute('data-component-type', 'statistic-trend');
  await expect(statTrend).toHaveAttribute('data-component-variant', 'down');
  await expect(statTrend).toHaveClass(/stitch-statistic-trend/);
  await expect(statTrend).toHaveClass(/trend-down/);
  await expect(statTrend.locator('.field-label')).toHaveText('构建耗时');
  await expect(statTrend.locator('.stat-card-value')).toHaveText('14.2s');
  await expect(statTrend.locator('.statistic-trend-delta')).toHaveText('↓ 12%');
  await expect(statTrend.locator('.statistic-trend-delta')).toHaveAttribute('aria-label', 'down 12%');
  await expect(statTrend.locator('.kpi-note')).toHaveText('本周');
});

test('Sparkline Timeline SplitPane Carousel contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // data.rs Sparkline: svg.stitch-sparkline sparkline-default/sparkline/default role=img aria-label=构建耗时趋势, width/height 120/32, viewBox "0 0 120 32", one polyline
  const sparkline = page.locator('[data-component-id="sparkline-default"]');
  await expect(sparkline).toHaveAttribute('data-component-type', 'sparkline');
  await expect(sparkline).toHaveAttribute('data-component-variant', 'default');
  await expect(sparkline).toHaveAttribute('role', 'img');
  await expect(sparkline).toHaveAttribute('aria-label', '构建耗时趋势');
  await expect(sparkline).toHaveAttribute('width', '120');
  await expect(sparkline).toHaveAttribute('height', '32');
  await expect(sparkline).toHaveAttribute('viewBox', '0 0 120 32');
  await expect(sparkline.locator('polyline')).toHaveCount(1);
  await expect(sparkline.locator('polyline')).toHaveAttribute('points', /0\.00,/);

  // data.rs Timeline: section.stitch-timeline timeline-default/timeline/default, h3 交付步骤, ol.timeline-list > li x3 each span.timeline-dot[aria-hidden=true] + span.timeline-content
  const timeline = page.locator('[data-component-id="timeline-default"]');
  await expect(timeline).toHaveAttribute('data-component-type', 'timeline');
  await expect(timeline).toHaveAttribute('data-component-variant', 'default');
  await expect(timeline.locator('h3')).toHaveText('交付步骤');
  await expect(timeline.locator('ol.timeline-list > li')).toHaveCount(3);
  await expect(timeline.locator('.timeline-content')).toHaveText(['设计对齐', '组件实现', '测试验证']);
  await expect(timeline.locator('.timeline-dot').first()).toHaveAttribute('aria-hidden', 'true');

  // nav.rs SplitPane horizontal -> section.stitch-split-pane.horizontal split-pane-default/split-pane/horizontal, header.split-pane-head h3, div.split-pane-body > div.split-pane-side x2
  // playground: title Split Pane, left 左侧预览, right 右侧源码
  const splitPane = page.locator('[data-component-id="split-pane-default"]');
  await expect(splitPane).toHaveAttribute('data-component-type', 'split-pane');
  await expect(splitPane).toHaveAttribute('data-component-variant', 'horizontal');
  await expect(splitPane).toHaveClass(/stitch-split-pane/);
  await expect(splitPane).toHaveClass(/horizontal/);
  await expect(splitPane.locator('.split-pane-head h3')).toHaveText('Split Pane');
  await expect(splitPane.locator('.split-pane-side')).toHaveCount(2);
  await expect(splitPane.locator('.split-pane-side').first()).toContainText('左侧预览');
  await expect(splitPane.locator('.split-pane-side').nth(1)).toContainText('右侧源码');

  // nav.rs Carousel: section.stitch-carousel carousel-default/carousel/default role=region aria-label=平台轮播 aria-roledescription=carousel
  // playground: items Desktop/Mobile/Web, active signal init 0 -> stage Desktop, previous/next controls, 3 indicator tabs
  const carousel = page.locator('[data-component-id="carousel-default"]');
  await expect(carousel).toHaveAttribute('data-component-type', 'carousel');
  await expect(carousel).toHaveAttribute('data-component-variant', 'default');
  await expect(carousel).toHaveAttribute('role', 'region');
  await expect(carousel).toHaveAttribute('aria-label', '平台轮播');
  await expect(carousel).toHaveAttribute('aria-roledescription', 'carousel');
  await expect(carousel.locator('.carousel-stage')).toHaveText('Desktop');
  await expect(carousel.locator('.carousel-stage')).toHaveAttribute('aria-live', 'polite');
  await expect(carousel.getByRole('button', { name: '上一项' })).toBeVisible();
  await expect(carousel.getByRole('button', { name: '下一项' })).toBeVisible();
  await expect(carousel.locator('.carousel-indicators [role="tab"]')).toHaveCount(3);
  await expect(carousel.locator('.carousel-indicators [role="tab"]').first()).toHaveAttribute('aria-selected', 'true');
  await expect(carousel.locator('.carousel-indicators [role="tab"]').nth(1)).toHaveAttribute('aria-selected', 'false');
});

test('DiffViewer Masonry Kanban contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // data.rs DiffViewer: section.stitch-diff-viewer diff-viewer-default/diff-viewer/default aria-label "src/main.rs diff", header span.mono filename + span.badge diff, pre.diff-body
  // playground old/new share 2 lines except middle println: unified_diff gives context, remove, add, context = 4 code rows
  const diffViewer = page.locator('[data-component-id="diff-viewer-default"]');
  await expect(diffViewer).toHaveAttribute('data-component-type', 'diff-viewer');
  await expect(diffViewer).toHaveAttribute('data-component-variant', 'default');
  await expect(diffViewer).toHaveAttribute('aria-label', 'src/main.rs diff');
  await expect(diffViewer.locator('.diff-head .mono')).toHaveText('src/main.rs');
  await expect(diffViewer.locator('.diff-head .badge')).toHaveText('diff');
  await expect(diffViewer.locator('pre.diff-body code')).toHaveCount(4);
  await expect(diffViewer.locator('code.diff-context')).toHaveCount(2);
  await expect(diffViewer.locator('code.diff-remove')).toHaveCount(1);
  await expect(diffViewer.locator('code.diff-add')).toHaveCount(1);
  await expect(diffViewer.locator('code.diff-remove')).toContainText('println!("old")');
  await expect(diffViewer.locator('code.diff-add')).toContainText('println!("new")');

  // data.rs Masonry: div.stitch-masonry style "column-count: 2;" masonry-default/masonry/default, article.masonry-item x4
  const masonry = page.locator('[data-component-id="masonry-default"]');
  await expect(masonry).toHaveAttribute('data-component-type', 'masonry');
  await expect(masonry).toHaveAttribute('data-component-variant', 'default');
  await expect(masonry).toHaveAttribute('style', 'column-count: 2;');
  await expect(masonry.locator('.masonry-item')).toHaveCount(4);
  await expect(masonry.locator('.masonry-item').first()).toContainText('短内容');
  await expect(masonry.locator('.masonry-item').nth(1)).toContainText('包含多行');
  await expect(masonry.locator('.masonry-item').nth(2)).toHaveText('Card');
  await expect(masonry.locator('.masonry-item').nth(3)).toHaveText('More');

  // data.rs Kanban: section.stitch-kanban kanban-default/kanban/default aria-label=Kanban(title), h3 title, div.kanban-board > section.kanban-column x3 (h4 each)
  // playground columns: 待处理[设计,实现], 进行中[测试], 完成[] -> empty column renders p.kpi-note 暂无卡片, cards total 3
  const kanban = page.locator('[data-component-id="kanban-default"]');
  await expect(kanban).toHaveAttribute('data-component-type', 'kanban');
  await expect(kanban).toHaveAttribute('data-component-variant', 'default');
  await expect(kanban).toHaveAttribute('aria-label', 'Kanban');
  await expect(kanban.locator('h3')).toHaveText('Kanban');
  await expect(kanban.locator('.kanban-column')).toHaveCount(3);
  await expect(kanban.locator('.kanban-column h4')).toHaveText(['待处理', '进行中', '完成']);
  await expect(kanban.locator('.kanban-card')).toHaveCount(3);
  await expect(kanban.locator('.kanban-card')).toHaveText(['设计', '实现', '测试']);
  await expect(kanban.locator('.kanban-column').nth(2)).toContainText('暂无卡片');
});

test('TreeView onchange event on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // data.rs TreeView: nav.stitch-tree-view tree-view-default/tree-view/default aria-label=项目树, ul.tree-root
  // playground: crates>[app-shell, ui-components], apps>[web-client]; active=ui-components -> that button .active + aria-current=true; parents with children aria-expanded=(selected)
  const tree = page.locator('[data-component-id="tree-view-default"]');
  await expect(tree).toHaveAttribute('data-component-type', 'tree-view');
  await expect(tree).toHaveAttribute('data-component-variant', 'default');
  await expect(tree).toHaveAttribute('aria-label', '项目树');
  await expect(tree.locator('ul.tree-root > li')).toHaveCount(2);
  await expect(tree.locator('button.tree-node')).toHaveCount(5);
  await expect(tree.getByRole('button', { name: 'crates' })).toHaveAttribute('aria-expanded', 'false');
  const activeNode = tree.getByRole('button', { name: 'ui-components' });
  await expect(activeNode).toHaveClass(/tree-node/);
  await expect(activeNode).toHaveClass(/active/);
  await expect(activeNode).toHaveAttribute('aria-current', 'true');

  await tree.getByRole('button', { name: 'app-shell' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('TreeView onchange: app-shell');
});

test('Heatmap JsonViewer MarkdownPreview contracts on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // data.rs Heatmap: div.stitch-heatmap heatmap-default/heatmap/default role=img aria-label=构建热力图, style grid-template-columns repeat(4,...), span.heatmap-cell x16 (values len)
  // max = max(values)=12; first cell value 0 -> level 0, title "0", aria-label "0 / 12"
  const heatmap = page.locator('[data-component-id="heatmap-default"]');
  await expect(heatmap).toHaveAttribute('data-component-type', 'heatmap');
  await expect(heatmap).toHaveAttribute('data-component-variant', 'default');
  await expect(heatmap).toHaveAttribute('role', 'img');
  await expect(heatmap).toHaveAttribute('aria-label', '构建热力图');
  await expect(heatmap).toHaveAttribute('style', /repeat\(4,/);
  await expect(heatmap.locator('.heatmap-cell')).toHaveCount(16);
  await expect(heatmap.locator('.heatmap-cell').first()).toHaveClass(/heatmap-level-0/);
  await expect(heatmap.locator('.heatmap-cell').first()).toHaveAttribute('title', '0');
  await expect(heatmap.locator('.heatmap-cell').first()).toHaveAttribute('aria-label', '0 / 12');

  // data.rs JsonViewer: section.stitch-json-viewer json-viewer-default/json-viewer/default aria-label=package(title), header span.mono package + span.badge json, pre.code-block.json-viewer-pre style max-height:180px
  const jsonViewer = page.locator('[data-component-id="json-viewer-default"]');
  await expect(jsonViewer).toHaveAttribute('data-component-type', 'json-viewer');
  await expect(jsonViewer).toHaveAttribute('data-component-variant', 'default');
  await expect(jsonViewer).toHaveAttribute('aria-label', 'package');
  await expect(jsonViewer.locator('header .mono')).toHaveText('package');
  await expect(jsonViewer.locator('header .badge')).toHaveText('json');
  await expect(jsonViewer.locator('pre.json-viewer-pre')).toHaveAttribute('style', /max-height: 180px/);
  await expect(jsonViewer.locator('pre code')).toContainText('"name": "one"');
  await expect(jsonViewer.locator('pre code')).toContainText('"version": "0.7.0"');

  // data.rs MarkdownPreview: article.stitch-markdown-preview markdown-preview-default/markdown-preview/default aria-label=Markdown(title), h3 title
  // playground value "# 标题\n\n- item\n\n```\ncode\n```" -> h4.markdown-heading-1 标题, ul>li item, pre.code-block>code code
  const markdown = page.locator('[data-component-id="markdown-preview-default"]');
  await expect(markdown).toHaveAttribute('data-component-type', 'markdown-preview');
  await expect(markdown).toHaveAttribute('data-component-variant', 'default');
  await expect(markdown).toHaveAttribute('aria-label', 'Markdown');
  await expect(markdown.locator('h3')).toHaveText('Markdown');
  await expect(markdown.locator('h4.markdown-heading-1')).toHaveText('标题');
  await expect(markdown.locator('ul li')).toHaveText('item');
  await expect(markdown.locator('pre.code-block code')).toHaveText('code');
});

test('VirtualList renders window container and first visible item on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // feedback.rs VirtualList: div.stitch-virtual-list virtual-list-default/virtual-list/default aria-label=虚拟列表, style height:192px;overflow:auto;
  // playground: 1000 items, item_height 32, height 192, scroll_top 320 -> start=320/32=10, visible=192/32+2=8, end=18
  // rendered .virtual-list-item x8, first is items[10] = "Virtual item 11" (not item 1: windowed by scroll_top). No scroll interaction per task.
  const virtualList = page.locator('[data-component-id="virtual-list-default"]');
  await expect(virtualList).toHaveAttribute('data-component-type', 'virtual-list');
  await expect(virtualList).toHaveAttribute('data-component-variant', 'default');
  await expect(virtualList).toHaveAttribute('aria-label', '虚拟列表');
  await expect(virtualList).toHaveAttribute('style', 'height:192px;overflow:auto;');
  await expect(virtualList.locator('.virtual-list-item')).toHaveCount(8);
  await expect(virtualList.locator('.virtual-list-item').first()).toHaveText('Virtual item 11');
  await expect(virtualList.locator('.virtual-list-item').first()).toHaveAttribute('style', 'height:32px;');
  await expect(virtualList.locator('.virtual-list-item').last()).toHaveText('Virtual item 18');
});

test('CodeBlock copy button emits oncopy on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // nav.rs CodeBlock has no data-*: section.stitch-code-block.code-block-shell, header span.mono filename, span.badge language, button aria-label 复制代码 text 复制, pre.code-block code
  // playground: filename button.rs, language rust, code_sample contains pub fn Button
  const codeBlock = page.locator('section.stitch-code-block').first();
  await expect(codeBlock).toHaveClass(/code-block-shell/);
  // nav.rs CodeBlock emits no data-component-* attributes at all.
  expect(await codeBlock.evaluate((el) => el.hasAttribute('data-component-id'))).toBe(false);
  expect(await codeBlock.evaluate((el) => el.hasAttribute('data-component-type'))).toBe(false);
  await expect(codeBlock.locator('.stitch-code-head .mono')).toHaveText('button.rs');
  await expect(codeBlock.locator('.stitch-code-head .badge')).toHaveText('rust');
  await expect(codeBlock.locator('pre.code-block code')).toContainText('pub fn Button');

  await codeBlock.getByRole('button', { name: '复制代码' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('CodeBlock oncopy');
});

test('EmptyState renders message detail and action emits onclick on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // lib.rs EmptyState has no data-*: div.empty.empty-state, p.empty-title message, p.empty-detail detail, button.btn-primary action_label
  // playground: message 暂无数据, detail 运行体检或调整筛选条件。, action_label 重试, onclick sets terminal
  const emptyState = page.locator('div.empty.empty-state').first();
  await expect(emptyState).toHaveClass(/empty-state/);
  // lib.rs EmptyState emits no data-component-* attributes at all.
  expect(await emptyState.evaluate((el) => el.hasAttribute('data-component-id'))).toBe(false);
  await expect(emptyState.locator('.empty-title')).toHaveText('暂无数据');
  await expect(emptyState.locator('.empty-detail')).toHaveText('运行体检或调整筛选条件。');
  await expect(emptyState.getByRole('button', { name: '重试' })).toHaveClass(/btn-primary/);

  await emptyState.getByRole('button', { name: '重试' }).click();
  await expect(page.locator('.scaffold-side .terminal')).toContainText('EmptyState onclick');
});

test('Avatar singleton renders initials on playground', async ({ page }) => {
  await page.goto('/playground', { waitUntil: 'domcontentloaded' });
  await expect(page.getByRole('heading', { name: '在线演练场' }).first()).toBeVisible({ timeout: 15_000 });

  // form.rs Avatar: span.stitch-avatar aria-label=label, text=initials ?? first 2 chars of label. No data-*.
  // playground singleton (primitive-demo article h2 avatar, not AvatarGroup): label Alice, initials AL.
  // AvatarGroup also uses .stitch-avatar, so narrow to the singleton article not containing .stitch-avatar-group.
  const singletonArticle = page.locator('article.primitive-demo:has(> h2:text-is("avatar"))').first();
  const avatar = singletonArticle.locator('.stitch-avatar');
  await expect(avatar).toHaveCount(1);
  await expect(avatar).toHaveText('AL');
  await expect(avatar).toHaveAttribute('aria-label', 'Alice');
});
