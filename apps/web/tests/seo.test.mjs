// Search basics: every public page has a description, its full address and both language versions,
// sitemap.xml lists every public page and is up to date, robots.txt points to it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { dirname, resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
// Windows has python, not python3 (python.org installer).
const PYTHON = process.platform === 'win32' ? 'python' : 'python3';

const SITE = resolve(dirname(fileURLToPath(import.meta.url)), '../site');
const read = (p) => readFileSync(join(SITE, p), 'utf8');
const BUILT = ['index.html', 'start.html', 'whats-new.html', 'features.html', 'help.html', 'showcase.html',
  ...['privacy', 'licences', 'legal-notice', 'library-rules'].map(p => `legal/${p}.html`)];
const PUBLIC = [...BUILT, ...BUILT.map(p => `nl/${p}`), 'configurator.html', 'library.html'];
const url = (p) => 'https://zcenery.nl/' + p.replace(/index\.html$/, '');

test('every public page has a title, a description, its own address and a link preview', () => {
  for (const p of PUBLIC) {
    const html = read(p);
    assert.match(html, /<title>[^<]{3,}<\/title>/, p);
    const d = html.match(/<meta name="description" content="([^"]+)">/);
    assert.ok(d && d[1].length >= 40 && d[1].length <= 200, `${p} needs a description of 40 to 200 characters`);
    assert.ok(html.includes(`<link rel="canonical" href="${url(p)}">`), `${p} canonical`);
    assert.ok(html.includes('<meta property="og:image" content="https://zcenery.nl/assets/og-image.png">'), `${p} og:image`);
    assert.doesNotMatch(html, /name="robots" content="noindex"/, p);
  }
});

test('English and Dutch pages point to each other', () => {
  for (const p of BUILT) for (const page of [p, `nl/${p}`]) {
    const html = read(page);
    assert.ok(html.includes(`hreflang="en" href="${url(p)}"`), `${page} en`);
    assert.ok(html.includes(`hreflang="nl" href="${url('nl/' + p)}"`), `${page} nl`);
  }
});

test('sitemap.xml lists every public page and is up to date', () => {
  const before = read('sitemap.xml');
  execFileSync(PYTHON, [resolve(SITE, '../build.py'), 'sitemap']);
  assert.equal(read('sitemap.xml'), before, 'run python3 apps/web/build.py sitemap and commit');
  for (const p of PUBLIC) assert.ok(before.includes(`<loc>${url(p)}</loc>`), `${p} in sitemap`);
  for (const p of ['order.html', 'store.html', 'stats.html', 'admin.html', 'show-maker.html', 'legal/terms.html'])
    assert.ok(!before.includes(url(p) + '<'), `${p} stays out`);
});

test('robots.txt allows the site and names the sitemap; hidden pages say noindex', () => {
  const robots = read('robots.txt');
  assert.match(robots, /^Sitemap: https:\/\/zcenery\.nl\/sitemap\.xml$/m);
  assert.doesNotMatch(robots, /^Disallow: \/$/m);
  for (const p of ['order.html', 'store.html', 'stats.html', 'admin.html', 'show-maker.html', 'legal/terms.html', 'nl/legal/terms.html'])
    assert.match(read(p), /name="robots" content="noindex"/, p);
});

test('the home page tells search engines what Zcenery is (structured data)', () => {
  const ld = JSON.parse(read('index.html').match(/<script type="application\/ld\+json">(.*?)<\/script>/s)[1]);
  const types = ld['@graph'].map(x => x['@type']);
  assert.deepEqual(types, ['Organization', 'WebSite', 'SoftwareApplication']);
});
