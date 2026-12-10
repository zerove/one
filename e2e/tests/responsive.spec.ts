import { expect, test } from '@playwright/test';

const PAGES = [
  '/portal',
  '/playground',
  '/docs',
  '/templates',
  '/diagnostics',
  '/workbench',
  '/scaffold',
  '/orders',
];

const VIEWPORTS = [
  { name: 'mobile-390', width: 390, height: 844 },
  { name: 'tablet-768', width: 768, height: 1024 },
  { name: 'desktop-1280', width: 1280, height: 800 },
];

for (const viewport of VIEWPORTS) {
  test.describe(viewport.name, () => {
    test.use({ viewport: { width: viewport.width, height: viewport.height } });

    for (const path of PAGES) {
      test(`${path} has no horizontal overflow`, async ({ page }) => {
        await page.goto(path, { waitUntil: 'domcontentloaded' });
        // wait for shell content
        await expect(page.locator('.app-shell, .wb-root, main').first()).toBeVisible({ timeout: 15_000 });

        const { scrollWidth, clientWidth, offenders, codeBlockStyles, codeStyles, gridStyles, styleTags, htmlPrefix } = await page.evaluate(() => {
          const el = document.documentElement;
          const width = el.clientWidth;
          const offenders = Array.from(document.querySelectorAll('body *'))
            .filter((node) => {
              const rect = node.getBoundingClientRect();
              return rect.right > width + 1 || rect.left < -1;
            })
            .slice(0, 12)
            .map((node) => {
              const rect = node.getBoundingClientRect();
              return {
                tag: node.tagName.toLowerCase(),
                cls: (node.getAttribute('class') || '').slice(0, 80),
                left: Math.round(rect.left),
                right: Math.round(rect.right),
                scrollWidth: node.scrollWidth,
                clientWidth: node.clientWidth,
                whiteSpace: getComputedStyle(node).whiteSpace,
                overflowWrap: getComputedStyle(node).overflowWrap,
                parents: (() => {
                  const parents = [];
                  let parent = node.parentElement;
                  while (parent && parents.length < 6) {
                    parents.push(`${parent.tagName.toLowerCase()}.${(parent.getAttribute('class') || '').slice(0, 60)}`);
                    parent = parent.parentElement;
                  }
                  return parents;
                })(),
                text: (node.textContent || '').trim().slice(0, 50),
              };
            });
          const pickStyles = (selector: string) => {
            const node = document.querySelector(selector);
            if (!node) return null;
            const cs = getComputedStyle(node);
            return {
              display: cs.display,
              flexDirection: cs.flexDirection,
              whiteSpace: cs.whiteSpace,
              overflowX: cs.overflowX,
              overflowWrap: cs.overflowWrap,
              width: cs.width,
              minWidth: cs.minWidth,
              maxWidth: cs.maxWidth,
            };
          };
          return {
            scrollWidth: el.scrollWidth,
            clientWidth: el.clientWidth,
            offenders,
            codeBlockStyles: pickStyles('.code-block'),
            codeStyles: pickStyles('.code-block code'),
            gridStyles: pickStyles('.wb-grid'),
            styleTags: Array.from(document.querySelectorAll('style')).map((s) => ({
              len: (s.textContent || '').length,
              hasWbGrid: (s.textContent || '').includes('.wb-grid'),
              hasCodeBlock: (s.textContent || '').includes('.code-block'),
            })),
            htmlPrefix: document.documentElement.outerHTML.slice(0, 2000),
          };
        });

        expect(
          scrollWidth,
          `${viewport.name} ${path}: scrollWidth=${scrollWidth} clientWidth=${clientWidth}\n${JSON.stringify({ offenders, codeBlockStyles, codeStyles, gridStyles, styleTags, htmlPrefix }, null, 2)}`,
        ).toBeLessThanOrEqual(clientWidth + 1);
      });
    }
  });
}
