import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';

const read = (file) => readFileSync(new URL(file, import.meta.url), 'utf8').replace(/^\uFEFF/, '');
const css = read('designwiz.css');
const html = read('index.html');
const pkg = JSON.parse(read('package.json'));
const rust = process.argv[2] ? readFileSync(process.argv[2], 'utf8') : read('../../crates/wiz-ui/src/palette.rs');

function blend(from, to, p) {
  return [0, 2, 4].map((i) => {
    const a = Number.parseInt(from.slice(i, i + 2), 16);
    const b = Number.parseInt(to.slice(i, i + 2), 16);
    return Math.round((a * (100 - p) + b * p) / 100).toString(16).padStart(2, '0');
  }).join('');
}
const palettes = [...rust.matchAll(/Self::(\w+) => Palette::new\((.*?)\),/g)];
assert.ok(palettes.length > 0, 'Rust palette list exists');
const cssKeys = [...css.matchAll(/\.wiz-chrome\[data-wiz-product="([^"]+)"\]/g)].map((match) => match[1]);
const demoKeys = [...html.matchAll(/name="palette" value="([^"]+)"/g)].map((match) => match[1]);
assert.deepEqual(cssKeys, palettes.map((match) => match[1].toLowerCase()));
assert.deepEqual(demoKeys, cssKeys);
for (const [, product, channels] of palettes) {
  const values = channels.split(', ').map((hex) => hex.slice(2));
  const [bg, raised, line, muted, accent] = values;
  const surface = blend(raised, line, 35);
  const hover = blend(surface, accent, 12);
  const active = blend(surface, accent, 22);
  const block = css.split(`.wiz-chrome[data-wiz-product="${product.toLowerCase()}"] {`)[1].split('}')[0];
  for (const [name, value] of Object.entries({ bg, raised, line, muted, accent, surface, hover, active })) {
    assert.ok(block.includes(`--wiz-chrome-${name}: #${value};`), `${product} ${name}`);
  }
}
const ui = read('../../crates/wiz-ui/src/lib.rs');
const selection = read('../../crates/wiz-ui/src/selection.rs');
const px = (token) => Number(css.match(new RegExp('--wiz-' + token + ': (\\d+)px;'))[1]);
const units = (source, key) => Number(source.match(new RegExp('const ' + key + ': f32 = ([0-9.]+);'))[1]);
const space = ui.match(/const SPACE: \[f32; \d+\] = \[([^\]]+)\]/)[1].split(',').map(Number);
assert.deepEqual(space, Array.from({ length: 9 }, (_, i) => px('space-' + (i + 1))));
assert.equal(px('control-height'), units(ui, 'CONTROL_HEIGHT'));
assert.equal(px('type-body'), units(ui, 'BODY'));
assert.equal(px('type-caption'), units(ui, 'CAPTION'));
const markSize = units(selection, 'MARK_HEIGHT');
assert.ok(css.includes('inline-size: ' + markSize + 'px;\n  block-size: ' + markSize + 'px;') ||
  css.includes('inline-size: ' + markSize + 'px;\r\n  block-size: ' + markSize + 'px;'));
assert.ok(css.includes('.wiz-switch { inline-size: ' + units(selection, 'SWITCH_WIDTH') + 'px;'));
assert.equal(pkg.name, '@batchrouter/designwiz');
assert.equal(pkg.version, '0.1.0');
assert.equal(pkg.exports['.'], './designwiz.css');
assert.ok(pkg.files.includes('designwiz.css'));
console.log(`Matched ${palettes.length} Rust palettes, derived fills, spacing, type, control sizes and package export.`);
