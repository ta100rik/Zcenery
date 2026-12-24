import assert from 'node:assert/strict';
import { mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { artists } from '../../../apps/web/site/library-core.mjs';
import { openAccounts } from '../src/accounts.ts';
import { find, get, openLibrary, report, restore, share, waiting } from '../src/library.ts';
import { useMailer, type Mail } from '../src/mail.ts';
import { check, checkWaiting, judge, textOf } from '../src/moderate.ts';

const dir = mkdtempSync(join(tmpdir(), 'zc-mod-'));
after(() => rmSync(dir, { recursive: true, force: true }));
const shows = new URL('../../../data/examples/', import.meta.url);
const examples = readdirSync(shows).filter((f) => f.endsWith('.zhow')).sort().map((f) => JSON.parse(readFileSync(new URL(f, shows), 'utf8')));
const pool = examples.flatMap((s) => artists(s));
const owner = { name: 'lena', display: 'Lena' };
const lena = { name: 'lena', admin: false };
const admin = { name: 'boss', admin: true };

/** Shares one of the example's artists with this note and has three people report it. */
function sharedAndReported(k: number, note: string): string {
  const r = share(JSON.stringify({ ...pool[k], name: `Artist ${k}` }), { name: `Artist ${k}`, note }, owner);
  assert.ok('meta' in r);
  for (const who of ['a', 'b', 'c']) report(r.meta.id, { name: who, admin: false });
  assert.equal(r.meta.hidden, true);
  return r.meta.id;
}

test('A reported file is checked, stays hidden, info@ hears of it, and an admin decides', () => {
  const mails: Mail[] = [];
  useMailer(async (m) => { mails.push(m); });
  openLibrary(dir);
  const fine = sharedAndReported(0, 'A calm set.'), phone = sharedAndReported(1, 'Call Jan on 06-12345678'), hate = sharedAndReported(2, 'sieg heil');
  [fine, phone, hate].forEach(check);
  assert.deepEqual(waiting(), []);
  // One mail each for being hidden, also when it is checked again; no account names in it.
  check(phone);
  assert.equal(mails.length, 3);
  assert.equal(mails[1].to, 'info@zcenery.nl');
  assert.match(mails[1].subject, /Artist 1/);
  assert.ok(mails[1].text.includes(`https://zcenery.nl/library.html?id=${phone}`) && /a phone number in the note/.test(mails[1].text));
  assert.ok(!/lena/i.test(mails[1].text) && !mails[1].text.includes('12345678'));

  // Hidden for everyone else, also when nothing was found; its owner and an admin see the result.
  for (const id of [fine, phone, hate]) assert.equal(get(id), null);
  assert.equal(get(fine, false, admin)?.meta.moderation?.decision, 'unsure');
  assert.match(get(phone, false, lena)?.meta.moderation?.reason || '', /a phone number in the note/);
  assert.equal(get(hate, false, lena)?.meta.moderation?.decision, 'remove');

  // An admin's Show again wins, and only an admin's.
  assert.equal(restore(hate, lena), false);
  assert.ok(restore(hate, admin));
  assert.ok(find('', '', 'new', null).some((m) => m.id === hate) && !get(hate)?.meta.moderation);

  // Results are kept on disk, and what was not checked yet is checked when the server starts.
  const late = sharedAndReported(3, '');
  openLibrary(dir);
  assert.equal(get(phone, false, admin)?.meta.moderation?.decision, 'unsure');
  assert.deepEqual(waiting(), [late]);
  // A mail that can't be sent changes nothing else.
  useMailer(async () => { throw new Error('mailbox down'); });
  checkWaiting();
  assert.deepEqual(waiting(), []);
  useMailer(null);
});

const note = (text: string) => judge({ name: 'x', note: text, tags: [], changes: undefined }, []).reason;

test('The check recognises phone numbers, email addresses, links and hateful words', () => {
  for (const s of ['06-12345678', '06 12 34 56 78', '+31 6 1234 5678', '0031612345678', '+44 (0)20 7946 0958', '(020-1234567)']) assert.match(note(`Bel ${s}.`), /a phone number/, s);
  for (const s of ['01-02-2026 20:00', '2026-12-22 19:30', 'DMX 1.001 to 1.512', '24x 300 W', 'BPM 128.00', '10.0.0.12', 'id 0a1b2c3d4e5f60718293']) assert.match(note(s), /nothing/, s);
  assert.match(note('mail jan@example.nl'), /an email address/);
  assert.match(note('see https://example.com'), /a web link/);
  for (const s of ['SIEG  HEIL', 's1eg h3il', 'síeg heil']) assert.match(note(s), /a hateful word/, s);
  for (const s of ['Flikker effect', 'a chink of light', 'Dick van Dyke', 'Snigger']) assert.match(note(s), /nothing/, s);
});

test('Where it is found counts, and the result never repeats it', () => {
  const inside = judge({ name: 'x', note: '', tags: [], changes: undefined }, ['sieg heil', 'a@b.nl']);
  assert.deepEqual(inside, { decision: 'unsure', reason: 'The check found a hateful word inside the file, an email address inside the file.' });
  const tag = judge({ name: 'x', note: '', tags: ['nikker'], changes: undefined }, []);
  assert.equal(tag.decision, 'remove');
  assert.ok(!tag.reason.includes('nikker'));
  assert.deepEqual(textOf({ name: 'Stage', songs: [{ name: 'Song', note: ' ' }, { name: 'Stage' }], dim: 50 }), ['Stage', 'Song']);
});

test('Real shows give no false alarms, and very long texts are quick', () => {
  for (const s of examples) assert.match(judge({ name: 'x', note: '', tags: [], changes: undefined }, textOf(s)).reason, /nothing/, s.name);
  const from = Date.now();
  for (const c of ['a', '0', '1 ', '06', '+', 'www.', '@']) note(c.repeat(1_000_000 / c.length));
  assert.ok(Date.now() - from < 3000, `${Date.now() - from} ms`);
});

test('info@ hears of the first report and of the hiding, not of the reports between', async () => {
  const server = (await import('../src/main.ts')).server;
  // main.ts opened its own library: back to the test's folder.
  openLibrary(dir);
  openAccounts(dir);
  const mails: Mail[] = [];
  useMailer(async (m) => { mails.push(m); });
  await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok));
  const at = `http://127.0.0.1:${(server.address() as { port: number }).port}/api/`;
  const post = async (p: string, body: unknown, token = '') =>
    (await fetch(at + p, { method: 'POST', body: JSON.stringify(body), headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${token}` } })).json() as Promise<any>;
  try {
    const token: Record<string, string> = {};
    for (const name of ['mia', 'tom', 'eva', 'bob']) token[name] = (await post('account/signup', { name, password: 'long-enough-1' })).token;
    const { meta } = await post('library', { file: { ...pool[5], name: 'Night Tide' }, name: 'Night Tide' }, token.mia);
    const report = (who: string) => post(`library/${meta.id}/report`, {}, token[who]);
    assert.deepEqual(await report('mia'), { hidden: false }, 'its own owner does not count');
    assert.equal(mails.length, 0);
    assert.deepEqual(await report('tom'), { hidden: false });
    assert.match(mails[0].subject, /^Library file reported: Night Tide/);
    assert.match(mails[0].text, /Everyone can still see it/);
    await report('tom');
    await report('eva');
    assert.equal(mails.length, 1);
    assert.deepEqual(await report('bob'), { hidden: true });
    assert.equal(mails.length, 2);
    assert.match(mails[1].subject, /^Library file hidden after reports: Night Tide/);
    assert.ok(!/mia|tom|eva|bob/.test(mails.map((m) => m.text).join()));
  } finally {
    useMailer(null);
    server.close();
  }
});
