// Run from a checkout with playwright-core available. No writes or analytics consent.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright-core');
const inventory = JSON.parse(readFileSync(new URL('../repositories.json', import.meta.url), 'utf8'));
const products = ['CoreWiz', ...[...inventory.projects, ...inventory.previewProjects].map(p => p.name)];
const sites = ['directory', ...products];
const targets = process.argv.slice(2);
for (const name of targets) assert.ok(sites.includes(name), 'Unknown site ' + name);
const origin = new URL(process.env.WIZ_SITE_ROOT || 'https://batchrouter.github.io/');
const shots = {
  ApiWiz: ['app-preview'], DiskWiz: ['app-preview'], KeyWiz: ['app-preview'],
  FileWiz: ['app-preview'], SpaceWiz: ['app-preview'], SearchWiz: ['app-preview'],
  ShellWiz: ['themes', 'snap'], ZipWiz: ['zipwiz-desktop', 'zipwiz-create'],
};
const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH });
const failures = [];
try {
  for (const name of targets.length ? targets : sites) {
    const page = await browser.newPage({ colorScheme: 'dark', reducedMotion: 'reduce' });
    try {
      await page.route('**/*', route => new URL(route.request().url()).origin === origin.origin
        ? route.continue() : route.abort());
      const url = new URL(name === 'directory' ? './' : name + '/', origin);
      const response = await page.goto(url.href);
      assert.ok(response.ok(), name + ' HTTP ' + response.status());
      await page.evaluate(() => { for (const img of document.images) img.loading = 'eager'; });
      for (const width of [320, 360, 768, 1400]) {
        await page.setViewportSize({ width, height: 900 });
        const result = await page.evaluate(async () => {
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          await Promise.all([...document.images].map(img => img.decode()));
          await document.fonts.ready;
          const header = document.querySelector('header.wiz-header');
          const footer = document.querySelector('footer.wiz-footer');
          const last = document.querySelector('.benchmark-summary .wiz-evidence, aside.companion p');
          return {
            font: getComputedStyle(document.querySelector('h1')).fontFamily,
            inter: [...document.fonts].some(font => font.family.includes('Wiz Inter') && font.status === 'loaded'),
            overflow: document.documentElement.scrollWidth - innerWidth,
            navigation: Boolean(header?.querySelector('nav') && footer?.querySelector('nav')),
            gap: last && footer ? footer.getBoundingClientRect().top - last.getBoundingClientRect().bottom : null,
            images: [...document.images].filter(img => img.alt.trim() && img.clientWidth > 0)
              .map(img => new URL(img.currentSrc).pathname.split('/').pop()),
          };
        });
        const label = name + ' at ' + width + 'px';
        assert.equal(result.overflow, 0, label + ' has horizontal overflow');
        if (name === 'directory') {
          // The organization homepage links to the two products and uses its own typography.
          for (const href of ['https://batchrouter.com/', 'https://batchrouter.github.io/StartWiz/']) {
            const card = page.locator(`main nav a[href="${href}"]`);
            assert.ok(await card.isVisible(), label + ' needs a visible link to ' + href);
            assert.ok((await card.innerText()).trim(), label + ' needs a label for ' + href);
          }
          continue;
        }
        assert.ok(result.navigation, label + ' needs suite navigation');
        assert.ok(result.inter && result.font.includes('Wiz Inter'), label + ' needs the suite font');
        if (['ZipWiz', 'SpaceWiz'].includes(name)) {
          assert.ok(result.gap >= 32, label + ' footer gap was ' + result.gap);
        }
        for (const shot of shots[name] || []) {
          const suffix = name === 'ZipWiz' && width <= 608 ? '-compact' : '';
          assert.ok(result.images.includes(shot + suffix + '.png'), label + ' missing accessible ' + shot);
        }
      }
      console.log('PASS', name);
    } catch (error) {
      failures.push(name + ' ' + error.message);
    } finally {
      await page.close();
    }
  }
} finally {
  await browser.close();
}
if (failures.length) {
  console.error(failures.join('\n'));
  process.exitCode = 1;
}
