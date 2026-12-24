import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { openAccounts } from '../src/accounts.ts';
import { openAdmin } from '../src/admin.ts';
import { openLibrary } from '../src/library.ts';
import { server } from '../src/main.ts';
import { useGoogle } from '../src/sso.ts';

const dir = mkdtempSync(join(tmpdir(), 'zc-sso-'));
after(() => rmSync(dir, { recursive: true, force: true }));
const sha = (s: string) => createHash('sha256').update(s).digest('hex');

test('Single sign-on: join, sign in, link an old account, Studio, and nothing for who has no secret', async () => {
  Object.assign(process.env, { ADMINS: 'boss,later', SITE_URL: 'https://site.test', TRUST_PROXY: '1' });
  openLibrary(dir); openAccounts(dir); openAdmin(dir);
  // A stand-in for Google: the code says which account it is, `change` what is wrong with the answer.
  let nonce = '', challenge = '', change: Record<string, unknown> = {};
  const google = createServer((req, res) => {
    let body = '';
    req.on('data', (d) => { body += d; });
    req.on('end', () => {
      const q = new URLSearchParams(body);
      assert.equal(q.get('client_secret'), 'shh');
      assert.equal(q.get('redirect_uri'), 'https://site.test/api/sign-in/google/back');
      assert.equal(createHash('sha256').update(q.get('code_verifier') || '').digest('base64url'), challenge);
      const t = { iss: 'https://accounts.google.com', aud: 'our-id', nonce, exp: Date.now() / 1000 + 60, sub: q.get('code'), email: 'lena@example.org', ...change };
      res.end(JSON.stringify({ id_token: `x.${Buffer.from(JSON.stringify(t)).toString('base64url')}.x` }));
    });
  });
  const listen = (s: typeof google) => new Promise<number>((ok) => s.listen(0, '127.0.0.1', () => ok((s.address() as { port: number }).port)));
  const [port, gport] = [await listen(server), await listen(google)];
  useGoogle({ sign: 'https://google.test/sign', token: `http://127.0.0.1:${gport}/token` });
  let n = 0; // every call from another address, so the limit on tries stays out of the way
  const at = (p: string, body?: unknown, token = '', method = body ? 'POST' : 'GET') => fetch(`http://127.0.0.1:${port}/api/${p}`, { method, redirect: 'manual', body: body ? JSON.stringify(body) : undefined,
    headers: { 'X-Forwarded-For': `10.0.0.${++n % 250}`, ...(token ? { Authorization: `Bearer ${token}` } : {}), ...(body ? { 'Content-Type': 'application/json' } : {}) } });
  const begin = async (secret: string, to = 'library') => {
    const u = new URL((await at(`sign-in/google?c=${sha(secret)}&to=${encodeURIComponent(to)}`)).headers.get('location')!);
    [nonce, challenge] = [u.searchParams.get('nonce')!, u.searchParams.get('code_challenge')!];
    return u;
  };
  const comeBack = async (who: string, secret: string, to = 'library') => {
    const state = (await begin(secret, to)).searchParams.get('state');
    return (await at(`sign-in/google/back?code=${who}&state=${state}`)).headers.get('location')!;
  };
  const ticket = async (who: string, secret: string) => (await comeBack(who, secret)).split('#sso=')[1];
  try {
    // Without a client ID it is off, and accounts work as before.
    assert.deepEqual(await (await at('sign-in')).json(), { google: false });
    assert.equal((await at(`sign-in/google?c=${sha('s')}`)).status, 404);
    const boss = (await (await at('account/signup', { name: 'boss', password: 'lampen-123' })).json()).token;
    const oude = (await (await at('account/signup', { name: 'oude', password: 'lampen-123' })).json()).token;
    Object.assign(process.env, { GOOGLE_CLIENT_ID: 'our-id', GOOGLE_CLIENT_SECRET: 'shh' });
    assert.deepEqual(await (await at('sign-in')).json(), { google: true });
    assert.equal((await at('account/signup', { name: 'nieuw', password: 'lampen-123' })).status, 410, 'no new passwords');
    assert.equal((await at('account/login', { name: 'oude', password: 'lampen-123' })).status, 410, 'a password signs nobody in');

    // To Google and back: only to our own pages.
    const u = await begin('s1', 'https://evil.test');
    assert.equal(u.origin + u.pathname, 'https://google.test/sign');
    assert.equal(u.searchParams.get('client_id'), 'our-id');
    assert.match(await comeBack('111', 's1', 'https://evil.test'), /^\/library\.html#sso=/);
    assert.match(await comeBack('111', 's1', 'admin'), /^\/admin\.html#sso=/);
    assert.equal((await at('sign-in/google/back?code=111&state=made-up')).headers.get('location'), '/library.html#sso-error=late');
    const state = (await begin('s1')).searchParams.get('state');
    assert.equal((await at(`sign-in/google/back?error=access_denied&state=${state}`)).headers.get('location'), '/library.html#sso-error=stopped');
    assert.equal((await at(`sign-in/google/back?code=111&state=${state}`)).headers.get('location'), '/library.html#sso-error=late', 'a state works once');
    for (const bad of [{ aud: 'another-site' }, { iss: 'https://evil.test' }, { nonce: 'x' }, { exp: 1 }, { sub: undefined }]) {
      change = bad;
      assert.equal(await comeBack('111', 's1'), '/library.html#sso-error=failed', JSON.stringify(bad));
    }
    change = {};

    // Someone new picks a name. The ticket is no use without the secret of the page that began.
    const t = await ticket('111', 's1');
    assert.equal((await at('sign-in', { ticket: t, secret: 'guess' })).status, 403);
    assert.equal((await at('sign-in', { ticket: t, secret: 's1' })).status, 202);
    for (const name of ['x', 'oude', 'zcenery', 'later']) assert.equal((await at('sign-in', { ticket: t, secret: 's1', name })).status, 400, name);
    let r = await at('sign-in', { ticket: t, secret: 's1', name: 'Lena', display: 'Lamp Lena' });
    assert.equal(r.status, 201);
    const lena = (await r.json()).token;
    assert.equal((await at('sign-in', { ticket: t, secret: 's1' })).status, 403, 'a ticket works once');
    const kept = readFileSync(join(dir, 'users', 'lena.json'), 'utf8');
    for (const x of ['111"', 'lena@example.org', lena]) assert.ok(!kept.includes(x), 'kept too much');
    assert.equal((await (await at('account', undefined, lena)).json()).password, false);

    // Again, also after a restart: the same account. A password never opens it.
    openAccounts(dir);
    r = await at('sign-in', { ticket: await ticket('111', 's2'), secret: 's2' });
    assert.deepEqual([r.status, (await r.json()).user.name], [200, 'lena']);
    const t0 = await ticket('999', 's9');
    for (const password of ['', 'lampen-123']) assert.equal((await at('sign-in', { ticket: t0, secret: 's9', link: true, name: 'lena', password })).status, 403);

    // An old account moves over with its password, once; the password is gone after that.
    const t2 = await ticket('222', 's3');
    assert.equal((await at('sign-in', { ticket: t2, secret: 's3', link: true, name: 'boss', password: 'wrong-pass' })).status, 403);
    r = await at('sign-in', { ticket: t2, secret: 's3', link: true, name: 'boss', password: 'lampen-123' });
    assert.deepEqual([r.status, (await r.clone().json()).user.admin], [200, true]);
    const bossNow = (await r.json()).token;
    assert.equal((await at('sign-in', { ticket: t0, secret: 's9', link: true, name: 'boss', password: 'lampen-123' })).status, 403, 'the password is gone');
    assert.equal((await at('account', undefined, boss)).status, 200, 'other computers stay signed in');

    // Studio gets its own sign-in by way of the page, only with its own secret.
    assert.equal((await at('sign-in/studio', { c: sha('studio') })).status, 401);
    const t3 = (await (await at('sign-in/studio', { c: sha('studio') }, lena)).json()).ticket;
    assert.equal((await at('sign-in/studio/token', { ticket: t3, secret: 'guess' })).status, 403);
    r = await at('sign-in/studio/token', { ticket: t3, secret: 'studio' });
    const studio = await r.json();
    assert.equal(studio.user.name, 'lena');
    assert.equal((await at('account', undefined, studio.token)).status, 200);
    assert.equal((await at('sign-in/studio/token', { ticket: t3, secret: 'studio' })).status, 403, 'once');

    // Closing an account can't be undone: the admin types its name, and signed in a moment ago.
    assert.equal((await at('admin/accounts/oude/close', { password: 'lampen-123' }, bossNow)).status, 403);
    const real = Date.now;
    try {
      Date.now = () => real() + 16 * 60_000;
      assert.equal((await at('admin/accounts/oude/close', { password: 'oude' }, bossNow)).status, 403, 'signed in too long ago');
      assert.equal((await at('account', {}, lena, 'DELETE')).status, 403);
    } finally { Date.now = real; }
    assert.equal((await at('admin/accounts/oude/close', { password: 'oude' }, bossNow)).status, 200);
    assert.equal((await at('account', undefined, oude)).status, 401);
    assert.equal((await at('account', {}, lena, 'DELETE')).status, 200);
    assert.equal((await at('sign-in', { ticket: await ticket('111', 's4'), secret: 's4' })).status, 202, 'closed is forgotten');

    // Lost the Google account: unlock.ts gives a password to link another one with.
    const out = execFileSync(process.execPath, ['--experimental-strip-types', '--no-warnings=ExperimentalWarning', new URL('../src/unlock.ts', import.meta.url).pathname, 'boss'], { env: { ...process.env, LIBRARY_DIR: dir }, encoding: 'utf8' });
    openAccounts(dir);
    assert.equal((await at('account', undefined, bossNow)).status, 401);
    r = await at('sign-in', { ticket: await ticket('333', 's5'), secret: 's5', link: true, name: 'boss', password: /: (\S{16})\n/.exec(out)![1] });
    assert.equal(r.status, 200);
  } finally {
    for (const k of ['GOOGLE_CLIENT_ID', 'GOOGLE_CLIENT_SECRET', 'SITE_URL', 'TRUST_PROXY']) delete process.env[k];
    server.close(); google.close();
  }
});
