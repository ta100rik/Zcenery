import assert from 'node:assert/strict';
import { test } from 'node:test';
import { count, isPage, report } from '../src/stats.ts';

const UA = 'Mozilla/5.0 (Windows NT 10.0) Firefox/133.0';
const at = new Date('2026-12-20T12:00:00Z');

test('pages are counted, assets and the API are not', () => {
  assert.ok(isPage('GET', '/'));
  assert.ok(isPage('GET', '/nl/index.html'));
  assert.ok(!isPage('GET', '/styles.css'));
  assert.ok(!isPage('POST', '/index.html'));
  assert.ok(!isPage('GET', '/api/library'));
});

test('one visitor seen twice is one visitor; bots are left out; outside referrers are kept', () => {
  count('/', '203.0.113.9', UA, 'https://www.example.org/post', 'zcenery.test', at);
  count('/library.html', '203.0.113.9', UA, 'https://zcenery.test/', 'zcenery.test', at);
  count('/', '198.51.100.2', UA, undefined, 'zcenery.test', at);
  count('/', '198.51.100.3', 'Googlebot/2.1', undefined, 'zcenery.test', at);
  const d = report().find((x) => x.date === '2026-12-20');
  assert.ok(d);
  assert.equal(d.views['/index.html'], 2);
  assert.equal(d.views['/library.html'], 1);
  assert.equal(d.visitors, 2);
  assert.deepEqual(d.from, { 'example.org': 1 });
});

test('no address or browser string is stored', () => {
  const all = JSON.stringify(report());
  assert.ok(!all.includes('203.0.113.9') && !all.includes('Firefox'));
});
