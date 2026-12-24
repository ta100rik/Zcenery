import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { createRequire } from 'node:module';
import { useMailer } from '../src/mail.ts';
import { openOrders } from '../src/orders.ts';
import { server } from '../src/main.ts';

const ZC = createRequire(import.meta.url)('../../web/site/console.js');
const dir = mkdtempSync(join(tmpdir(), 'zc-orders-'));
after(() => rmSync(dir, { recursive: true, force: true }));

/* a pretend Mollie: makes payments and says what they are */
const pays = new Map<string, { status: string; metadata: { order: string }; amount: { value: string }; webhookUrl?: string }>();
const mollie = createServer((req, res) => {
  let body = '';
  req.on('data', (d) => (body += d));
  req.on('end', () => {
    assert.equal(req.headers.authorization, 'Bearer test_key');
    if (req.method === 'POST' && req.url === '/payments') {
      const p = JSON.parse(body), id = 'tr_test' + (pays.size + 1);
      pays.set(id, { ...p, status: 'open' });
      res.end(JSON.stringify({ id, status: 'open', _links: { checkout: { href: 'https://mollie.test/pay/' + id } } }));
    } else {
      const p = pays.get((req.url || '').split('/').pop() || '');
      res.statusCode = p ? 200 : 404;
      res.end(JSON.stringify(p || {}));
    }
  });
});

const customer = { name: 'Lena de Vries', email: 'lena@example.org', phone: '', street: 'Lampstraat 12', postcode: '1234 AB', city: 'Bussum', country: 'NL' };

test('ordering: off by default, price from the server, Mollie deposit, webhook, mails', async () => {
  await new Promise<void>((ok) => mollie.listen(0, '127.0.0.1', ok));
  await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok));
  const mport = (mollie.address() as { port: number }).port, { port } = server.address() as { port: number };
  const at = (p: string, o: RequestInit = {}) => fetch(`http://127.0.0.1:${port}${p}`, o);
  const post = (p: string, body: unknown) => at(p, { method: 'POST', body: JSON.stringify(body), headers: { 'Content-Type': 'application/json' } });
  const hook = (id: string) => at('/api/mollie/webhook', { method: 'POST', body: 'id=' + id, headers: { 'Content-Type': 'application/x-www-form-urlencoded' } });
  const mails: { to: string; subject: string; text: string }[] = [];
  useMailer(async (m) => { mails.push(m); });
  try {
    // off: the addresses do not exist
    delete process.env.ORDERS;
    assert.equal((await at('/api/order/open')).status, 404);
    assert.equal((await post('/api/order', {})).status, 404);
    assert.equal((await hook('tr_x1234')).status, 404);

    process.env.ORDERS = 'on';
    process.env.MOLLIE_KEY = 'test_key';
    process.env.MOLLIE_API = `http://127.0.0.1:${mport}`;
    process.env.SITE_URL = 'https://test.zcenery.nl';
    openOrders(dir);
    assert.deepEqual(await (await at('/api/order/open')).json(), { open: true, payments: true, test: true });

    const cfg = ZC.toQuery(ZC.PRESETS.minimal);
    const good = { kind: 'built', config: cfg, ship: 'NL', customer, terms: true, total: 1 };
    for (const [bad, why] of [[{ terms: false }, 'terms'], [{ website: 'http://spam' }, 'robot'], [{ ship: 'DE' }, 'country'],
      [{ customer: { ...customer, country: 'DE' } }, 'country'], [{ customer: { ...customer, postcode: '12345' } }, 'postcode'],
      [{ customer: { ...customer, email: 'lena' } }, 'email'], [{ ship: 'BE' }, 'ship and address differ'], [{ config: 'n=0' }, 'no console'],
      [{ kind: 'parts', lines: 'nope:3' }, 'no parts']] as const) {
      assert.equal((await post('/api/order', { ...good, ...bad })).status, 400, why);
    }

    // a console, half now: the amount comes from console.js, never from the body ("total: 1")
    let r = await post('/api/order', good);
    assert.equal(r.status, 201);
    const { id, t, checkout } = await r.json();
    assert.match(id, /^ZC-\d{8}-[A-Z0-9]{6}$/);
    assert.equal(checkout, 'https://mollie.test/pay/tr_test1');
    const P = ZC.price(ZC.PRESETS.minimal, { route: 'built', ship: 'NL' });
    const p1 = pays.get('tr_test1')!;
    assert.equal(p1.amount.value, P.deposit.toFixed(2), 'half of the server price');
    assert.equal(p1.metadata.order, id);
    assert.equal(p1.webhookUrl, 'https://test.zcenery.nl/api/mollie/webhook');
    assert.deepEqual(readdirSync(dir), [id + '.json']);

    assert.equal((await at(`/api/order/${id}?t=wrong`)).status, 404, 'the token is needed');
    let v = await (await at(`/api/order/${id}?t=${t}`)).json();
    assert.equal(v.status, 'waiting');
    assert.equal(v.total, P.total);

    // Mollie calls: a stranger's call changes nothing, the real one marks it paid and mails both
    assert.equal((await hook('tr_unknown1')).status, 200);
    assert.equal(mails.length, 0);
    p1.status = 'paid';
    assert.equal((await hook('tr_test1')).status, 200);
    assert.equal((await hook('tr_test1')).status, 200, 'twice mails only once');
    assert.equal(mails.length, 2);
    assert.equal(mails[0].to, 'info@zcenery.nl');
    assert.match(mails[0].subject, /deposit paid/);
    assert.match(mails[0].text, /Lampstraat 12/);
    assert.equal(mails[1].to, 'lena@example.org');
    assert.match(mails[1].text, /14 days/);
    v = await (await at(`/api/order/${id}?t=${t}`)).json();
    assert.equal(v.status, 'deposit-paid');
    assert.equal(Math.round((v.paid + v.due) * 100) / 100, P.total);

    // the rest
    r = await post(`/api/order/${id}/pay?t=${t}`, {});
    assert.equal((await r.json()).checkout, 'https://mollie.test/pay/tr_test2');
    assert.equal(pays.get('tr_test2')!.amount.value, v.due.toFixed(2));
    pays.get('tr_test2')!.status = 'paid';
    await hook('tr_test2');
    v = await (await at(`/api/order/${id}?t=${t}`)).json();
    assert.equal(v.status, 'paid');
    assert.equal(v.due, 0);
    assert.match(mails[2].subject, /paid in full/);

    // the parts store, all at once, pickup
    r = await post('/api/order', { kind: 'parts', lines: 'fader:2,pico:1', ship: 'pickup', pay: 'all', customer: { ...customer, country: 'BE', postcode: '2000' }, terms: true, lang: 'nl' });
    assert.equal(r.status, 201);
    assert.equal(pays.get('tr_test3')!.amount.value, ZC.storePrice(ZC.parseLines('fader:2,pico:1'), { ship: 'pickup' }).total.toFixed(2));
  } finally {
    delete process.env.ORDERS;
    await new Promise((ok) => server.close(ok));
    await new Promise((ok) => mollie.close(ok));
  }
});
