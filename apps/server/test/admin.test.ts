import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { artists } from '../../../apps/web/site/library-core.mjs';
import { openAccounts } from '../src/accounts.ts';
import { activity, alerts, log, machine, openAdmin } from '../src/admin.ts';
import { openLibrary } from '../src/library.ts';
import { server } from '../src/main.ts';
import * as monitor from '../src/monitor.ts';
import { create, openOrders } from '../src/orders.ts';

const dir = mkdtempSync(join(tmpdir(), 'zc-admin-'));
after(() => rmSync(dir, { recursive: true, force: true }));
const example = JSON.parse(readFileSync(new URL('../../../data/examples/Koningsdag-2027.zhow', import.meta.url), 'utf8'));

test('The admin screen: only for admins, finds everything, gives no secrets, hides and closes', async () => {
  process.env.ADMINS = 'boss';
  openLibrary(dir); openAccounts(dir); openAdmin(dir); monitor.openMonitor(dir); openOrders(join(dir, 'orders'));
  await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok));
  const { port } = server.address() as { port: number };
  const at = (p: string, token = '', body?: unknown, method = body ? 'POST' : 'GET') => fetch(`http://127.0.0.1:${port}/api/${p}`, { method, body: body ? JSON.stringify(body) : undefined,
    headers: { ...(token ? { Authorization: `Bearer ${token}` } : {}), ...(body ? { 'Content-Type': 'application/json' } : {}) } });
  const get = async (p: string, token: string) => (await at(p, token)).json();
  const join_ = async (name: string) => (await (await at('account/signup', '', { name, password: 'lampen-123' })).json()).token as string;
  try {
    const [boss, lena, piet] = [await join_('boss'), await join_('lena'), await join_('piet')];
    const band = artists(example)[1];
    band.zinger.name = 'Testband';
    band.zinger.zongs[0].name = 'Zeldzaam liedje';
    const { meta } = await (await at('library', lena, { file: band, note: 'Two songs' })).json();

    // Every address, for nobody and for an ordinary account: no.
    for (const t of ['', lena]) {
      for (const p of ['overview', 'server', 'activity', 'search?q=lena', 'files', `files/${meta.id}`, 'accounts', 'accounts/lena', 'orders']) assert.equal((await at(`admin/${p}`, t)).status, 403, p);
      for (const p of [`files/${meta.id}/hide`, 'accounts/piet/signout', 'accounts/piet/close']) assert.equal((await at(`admin/${p}`, t, { password: 'lampen-123' })).status, 403, p);
    }

    // Looking things up, also a song inside a file.
    assert.equal((await get('admin/search?q=testband', boss)).files[0].id, meta.id);
    assert.equal((await get('admin/search?q=LENA', boss)).accounts[0].name, 'lena');
    assert.equal((await get('admin/files?q=zeldzaam', boss)).total, 0);
    const deep = await get('admin/files?q=zeldzaam&inside', boss);
    assert.deepEqual([deep.items[0].id, deep.items[0].hits], [meta.id, ['Zeldzaam liedje']]);
    assert.ok((await get(`admin/files/${meta.id}`, boss)).texts.includes('Zeldzaam liedje'));
    assert.equal((await at('admin/files/nope', boss)).status, 404);

    // Who reported a file stays unknown, and no hash, token or order key ever comes out.
    await at(`library/${meta.id}/report`, piet, {});
    await at(`library/${meta.id}/star`, piet, {});
    await at('account/login', '', { name: 'lena', password: 'wrong-pass' });
    process.env.ORDERS = 'on';
    const order = create({ lang: 'nl', kind: 'parts', config: '', summary: '1 × knob', prints: false, lines: '', ship: 'NL', pay: 'all', note: '',
      customer: { name: 'Jan Koper', email: 'jan@example.org', phone: '', street: 'Straat 1', postcode: '1234 AB', city: 'Bussum', country: 'NL' },
      price: { total: 10, deposit: 5, excl: 8.26, vat: 1.74, rows: [] } });
    assert.equal((await get('admin/search?q=koper', boss)).orders[0].id, order.id);
    let all = '';
    for (const p of ['overview', 'server', 'files', 'files?show=reported', `files/${meta.id}`, 'accounts', 'accounts/lena', 'orders', 'search?q=a']) all += await (await at(`admin/${p}`, boss)).text();
    const kept = JSON.parse(readFileSync(join(dir, 'users', 'lena.json'), 'utf8'));
    for (const secret of [kept.hash, kept.salt, kept.tokens[0].h, order.token]) assert.ok(!all.includes(secret), 'a secret came out');
    const card = await get(`admin/files/${meta.id}`, boss);
    assert.equal(card.reports, 1);
    assert.deepEqual(card.starred.map((s: { name: string }) => s.name), ['piet']);
    await at(`library/${meta.id}/star`, piet, {});
    assert.ok(!(await (await at(`admin/files/${meta.id}`, boss)).text()).includes('piet'), 'who reported it stays unknown');

    // Numbers and warnings.
    const o = await get('admin/overview?days=30', boss), today = o.days.at(-1);
    assert.deepEqual([o.days.length, today.signUps, today.shares, today.badSignIns, o.totals.files, o.totals.accounts], [30, 3, 1, 1, 1, 3]);
    assert.ok(o.alerts.some((a: { go: string }) => a.go === 'files/reported'));

    // Hiding: the owner sees the reason, others see nothing; the log knows, and it is no open decision.
    assert.equal((await at(`admin/files/${meta.id}/hide`, boss, { reason: 'Copied <b>show</b>' })).status, 200);
    assert.equal((await at(`library/${meta.id}`)).status, 404);
    assert.equal((await get(`library/${meta.id}`, lena)).moderation.reason, 'An admin hid this file. Copied bshow/b');
    assert.ok(!alerts().some((a) => a.go === 'files/hidden'));
    assert.equal((await at(`library/${meta.id}/restore`, boss, {})).status, 200);
    assert.equal((await at(`library/${meta.id}`)).status, 200);
    assert.equal((await at('admin/files/ex-koningsdag-2027/hide', boss, {})).status, 404, 'examples stay');
    assert.deepEqual((await get('admin/server', boss)).log.map((x: { what: string }) => x.what), ['showed again', 'hid']);

    // Signing out and closing an account: with the admin's password, never another admin.
    assert.equal((await at('admin/accounts/piet/signout', boss, {})).status, 200);
    assert.equal((await at('account', piet)).status, 401);
    assert.equal((await at('admin/accounts/lena/close', boss, { password: 'wrong-pass' })).status, 403);
    assert.equal((await at('account', lena)).status, 200);
    assert.equal((await at('admin/accounts/boss/close', boss, { password: 'lampen-123' })).status, 403);
    assert.equal((await at('admin/accounts/lena/close', boss, { password: 'lampen-123' })).status, 200);
    assert.equal((await at('account', lena)).status, 401);
    assert.equal((await at(`library/${meta.id}`)).status, 404, 'its files go too');
    assert.ok(!readFileSync(join(dir, 'admin-log.json'), 'utf8').includes('lena'), 'a closed account is forgotten');
    assert.ok(!activity().some((a) => a.who === 'lena'));
  } finally {
    delete process.env.ORDERS;
    server.close();
  }
});

test('monitoring counts what happened, keeps 90 days and never the part behind the ?', () => {
  const now = new Date('2026-12-22T10:00:00Z');
  monitor.openMonitor(dir);
  monitor.add('requests', new Date('2026-09-01T10:00:00Z'));
  monitor.note('GET', '/api/library/abc', true, 200, 12, now);
  monitor.note('POST', '/api/account/login', false, 403, 80, now);
  monitor.note('GET', '/api/order/x', false, 429, 1, now);
  monitor.note('GET', '/wp-login.php', false, 404, 1, now);
  monitor.note('GET', '/index.html', false, 500, 1, now);
  const d = monitor.daily(1, now)[0];
  assert.deepEqual([d.requests, d.downloads, d.badSignIns, d.limited, d.errors], [5, 1, 1, 1, 1]);
  assert.equal(monitor.hourly(now).at(-1)?.requests, 5);
  assert.deepEqual(monitor.recent().missing, [{ path: '/wp-login.php', n: 1 }]);
  assert.equal(monitor.recent().calls.length, 4);
  monitor.save();
  assert.deepEqual(Object.keys(JSON.parse(readFileSync(join(dir, 'monitor.json'), 'utf8'))), ['2026-12-22']);
});

test('the admin log keeps 90 days; the machine numbers are there', () => {
  openAdmin(dir);
  log('boss', 'hid', 'Old', new Date('2026-01-01'));
  log('boss', 'hid', 'New', new Date('2026-12-22'));
  const kept = JSON.parse(readFileSync(join(dir, 'admin-log.json'), 'utf8')).map((x: { on: string }) => x.on);
  assert.ok(kept.includes('New') && !kept.includes('Old'));
  const m = machine();
  assert.ok(m.disk > 0 && m.memory > 0 && m.memoryLimit >= m.memory && m.data > 0);
});
