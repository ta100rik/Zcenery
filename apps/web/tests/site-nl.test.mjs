// The Dutch website (D191): nl/index.html and nl/legal/*.html, made by build.py from index.html
// (nl_index.py) and docs/marketing/legal/nl/*.md, plus the getting-started page start.html (D202).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { dirname, resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
// Windows has python, not python3 (python.org installer).
const PYTHON = process.platform === 'win32' ? 'python' : 'python3';

const SITE = resolve(dirname(fileURLToPath(import.meta.url)), '../site');
const PAGES = ['index.html', 'nl/index.html', 'start.html', 'nl/start.html', 'whats-new.html', 'nl/whats-new.html', 'features.html', 'nl/features.html', 'help.html', 'nl/help.html', ...['privacy', 'licences', 'legal-notice', 'library-rules'].flatMap(p => [`legal/${p}.html`, `nl/legal/${p}.html`])];

test('nl/index.html is up to date with index.html', () => {
  const before = readFileSync(join(SITE, 'nl/index.html'), 'utf8');
  execFileSync(PYTHON, [resolve(SITE, '../nl_index.py')]);   // fails when an English text has no Dutch yet
  assert.equal(readFileSync(join(SITE, 'nl/index.html'), 'utf8'), before, 'run python3 apps/web/build.py nl and commit');
});

test('the getting-started and What\'s new pages are up to date with docs/marketing/pages (D202, D222)', () => {
  const PAGE_FILES = ['start.html', 'nl/start.html', 'whats-new.html', 'nl/whats-new.html', 'features.html', 'nl/features.html', 'help.html', 'nl/help.html'];
  const before = PAGE_FILES.map(p => readFileSync(join(SITE, p), 'utf8'));
  execFileSync(PYTHON, [resolve(SITE, '../build.py'), 'pages']);
  assert.deepEqual(PAGE_FILES.map(p => readFileSync(join(SITE, p), 'utf8')), before, 'run python3 apps/web/build.py pages and commit');
});

test('the Dutch pages say they are Dutch and link back to English', () => {
  for (const p of PAGES.filter(p => p.startsWith('nl/'))) {
    const html = readFileSync(join(SITE, p), 'utf8');
    assert.match(html, /<html lang="nl">/, p);
    assert.match(html, /hreflang="en"/, `${p} has a switch to English`);
  }
  assert.match(readFileSync(join(SITE, 'index.html'), 'utf8'), /href="nl\/index.html" hreflang="nl"/, 'the English page has a switch to Dutch');
});

test('every local link and picture on the English and Dutch pages exists', () => {
  for (const p of PAGES) {
    const html = readFileSync(join(SITE, p), 'utf8');
    for (const [, url] of html.matchAll(/(?:href|src)="([^"#:?]+)(?:[?#][^"]*)?"/g)) {
      assert.ok(existsSync(resolve(dirname(join(SITE, p)), url)), `${p} links to ${url}`);
    }
  }
});

test('every page with a footer links to the source code on GitHub', () => {
  for (const p of [...PAGES, 'library.html', 'configurator.html', 'order.html', 'store.html']) {
    const footer = readFileSync(join(SITE, p), 'utf8').split('<footer')[1];
    assert.ok(footer.includes('href="https://github.com/ta100rik/Zcenery"'), p);
  }
});
