// The Zcenery website with its library: serves apps/web/site, keeps the library at /api/library
// (D145) with accounts at /api/account (D148) and single sign-on at /api/sign-in.
// Library files are what people chose to share, kept in LIBRARY_DIR. Nothing is logged but the
// time, the route and the status; no cookies.
import { createReadStream, existsSync, statSync } from 'node:fs';
import { createServer, type IncomingMessage, type ServerResponse } from 'node:http';
import { extname, join, normalize, resolve, sep } from 'node:path';
import busboy from 'busboy';
import * as desk from './admin.ts';
import { drop, edit, enter, isAdmin, joinWith, link, openAccounts, pub, signIn, signOut, signUp, tokenFor, unsure, user, who, type User } from './accounts.ts';
import * as sso from './sso.ts';
import { find, forget, get, owns, starsGot, team, useNames, openLibrary, remove, removeAll, rename, report, restore, share, star, starsOf, type Asker } from './library.ts';
import { fileName, MAX_BYTES } from '../../../apps/web/site/library-core.mjs';
import { check, checkWaiting, firstReport } from './moderate.ts';
import { create, check as checkOrder, openOrders, ordersOn, refresh, startPayment, tellUnpaid, view, webhook, load } from './orders.ts';
import * as monitor from './monitor.ts';
import { count, isPage, openStats, report as statsReport, save as saveStats } from './stats.ts';

const ROOT = resolve(import.meta.dirname, '../../../apps/web/site');
const PORT = Number(process.env.PORT) || 8080;
const HOST = process.env.HOST || '127.0.0.1';
const MAX_TEXT = 20000;
const PER_MINUTE = 10, SHARES_PER_MINUTE = 10;
const LIBRARY = process.env.LIBRARY_DIR || resolve(import.meta.dirname, '../library');
openLibrary(LIBRARY);
openAccounts(LIBRARY);
openStats(LIBRARY);
monitor.openMonitor(LIBRARY);
desk.openAdmin(LIBRARY);
useNames((n) => user(n)?.display || n);
if (ordersOn()) openOrders(process.env.ORDERS_DIR || join(LIBRARY, 'orders'));

const MIME: Record<string, string> = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8', '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png',
  '.jpg': 'image/jpeg', '.webp': 'image/webp', '.glb': 'model/gltf-binary', '.ico': 'image/x-icon', '.woff2': 'font/woff2', '.txt': 'text/plain; charset=utf-8',
  '.pdf': 'application/pdf', '.xml': 'application/xml; charset=utf-8', '.zhow': 'application/json', '.zcene': 'application/json',
};
const SAFE = {
  'X-Content-Type-Options': 'nosniff', 'Referrer-Policy': 'no-referrer', 'X-Frame-Options': 'DENY',
  'Cross-Origin-Opener-Policy': 'same-origin',
};

/** At most `perMinute` calls a minute for each address. */
function limiter(perMinute: number) {
  const recent = new Map<string, number[]>();
  return (ip: string): boolean => {
    const now = Date.now(), list = (recent.get(ip) || []).filter((t) => now - t < 60_000);
    list.push(now);
    recent.set(ip, list);
    if (recent.size > 5000) for (const [k, v] of recent) if (now - v[v.length - 1] > 60_000) recent.delete(k);
    return list.length > perMinute;
  };
}
const tooMany = limiter(PER_MINUTE), tooManyShares = limiter(SHARES_PER_MINUTE), tooManySignIns = limiter(PER_MINUTE), tooManyReports = limiter(PER_MINUTE), tooManyStars = limiter(60), tooManyOrders = limiter(5);

function send(res: ServerResponse, status: number, body: unknown) {
  res.writeHead(status, { ...SAFE, 'Content-Type': 'application/json', 'Cache-Control': 'no-store' });
  res.end(JSON.stringify(body));
}

type Upload = { name: string; data: Uint8Array };

/** The files and the fields of a multipart form, in memory, within the limits. */
function readForm(req: IncomingMessage, maxFiles: number, maxFile: number): Promise<{ files: Upload[]; fields: Record<string, string> }> {
  return new Promise((ok, fail) => {
    const files: Upload[] = [];
    const fields: Record<string, string> = {};
    let bad = '';
    let bb: busboy.Busboy;
    try {
      bb = busboy({ headers: req.headers, limits: { files: maxFiles, fileSize: maxFile, fields: 6, fieldSize: MAX_TEXT, parts: 12 } });
    } catch {
      return fail(new Error('Send the files as a form (multipart/form-data).'));
    }
    bb.on('file', (_name, stream, info) => {
      const parts: Buffer[] = [];
      stream.on('data', (d: Buffer) => parts.push(d));
      stream.on('limit', () => { bad = `${info.filename} is bigger than ${Math.round(maxFile / 1024 / 1024)} MB.`; });
      stream.on('end', () => { if (!bad) files.push({ name: String(info.filename || 'file').slice(0, 120), data: new Uint8Array(Buffer.concat(parts)) }); });
    });
    bb.on('field', (name, value) => { fields[name] = value.slice(0, MAX_TEXT); });
    bb.on('filesLimit', () => { bad = `At most ${maxFiles} files at once.`; });
    bb.on('error', () => fail(new Error('The upload was cut off.')));
    bb.on('close', () => (bad ? fail(new Error(bad)) : ok({ files, fields })));
    req.pipe(bb);
  });
}

/** A show from the library says who made it (D151) and which library file it is (D152), so a
 * show built on it and shared again links back to it. */
function credited(meta: { kind: string; by: string; id: string }, file: unknown): unknown {
  if (meta.kind !== 'zhow' || !file || typeof file !== 'object') return file;
  return { ...(file as object), by: meta.by, from: meta.id };
}

/** A JSON body: small (sign up, sign in, profile) unless `max` says otherwise (a file from Studio). */
function readJson(req: IncomingMessage, max = 4000): Promise<Record<string, unknown>> {
  return new Promise((ok) => {
    let text = '';
    req.setEncoding('utf8');
    req.on('data', (d: string) => { text += d; if (text.length > max) req.destroy(); });
    req.on('end', () => { try { const v = JSON.parse(text); ok(v && typeof v === 'object' ? v : {}); } catch { ok({}); } });
    req.on('error', () => ok({}));
  });
}

const asker = (u: User | null): Asker => (u ? { name: u.name, admin: isAdmin(u) } : null);
/** The visitor's address. Behind Traefik (TRUST_PROXY=1) that is the last X-Forwarded-For entry,
 *  the one Traefik itself added; otherwise every visitor would share Traefik's address and its limits. */
export const ip = (req: IncomingMessage) => {
  if (process.env.TRUST_PROXY === '1') {
    const xff = req.headers['x-forwarded-for'];
    const last = (Array.isArray(xff) ? xff.join(',') : xff || '').split(',').map((s) => s.trim()).filter(Boolean).pop();
    if (last) return last;
  }
  return req.socket.remoteAddress || '';
};

/** Accounts (D148): sign up, sign in and out, the own profile, and anyone's public profile. */
async function account(req: IncomingMessage, res: ServerResponse, url: string): Promise<number> {
  const answer = (s: number, body: unknown) => (send(res, s, body), s);
  const part = url.slice('/api/account'.length).replace(/^\//, '');
  const me = who(req.headers.authorization);
  if (req.method === 'POST' && (part === 'signup' || part === 'login')) {
    if (tooManySignIns(ip(req))) return answer(429, { error: 'Too many tries: wait a minute.' });
    // Studio up to 0.2.3 still asks for a password here: it shows this text.
    if (sso.googleOn()) return answer(410, { error: 'Zcenery signs in with Google now: update Studio, or sign in at zcenery.nl/library.html.' });
    const r = (part === 'signup' ? signUp : signIn)(await readJson(req));
    return 'error' in r ? answer(part === 'signup' ? 400 : 403, r) : answer(part === 'signup' ? 201 : 200, r);
  }
  if (part && part !== 'logout') {
    const u = /^[a-z0-9_-]{1,24}$/.test(part) ? user(part) : null;
    if (!u || req.method !== 'GET') return answer(404, { error: 'No such account.' });
    return answer(200, { ...pub(u), files: find('', '', 'new', null, u.name).length, starred: starsOf(u.name).length, got: starsGot(u.name) });
  }
  if (!me) return answer(401, { error: 'Sign in first.' });
  if (part === 'logout') return (signOut(me, req.headers.authorization), answer(200, { ok: true }));
  if (req.method === 'GET') return answer(200, { ...pub(me), stars: starsOf(me.name), password: !!me.hash });
  if (req.method === 'PATCH') {
    const p = edit(me, await readJson(req));
    rename(me.name, p.display);
    return answer(200, p);
  }
  if (req.method === 'DELETE') {
    const no = unsure(me, req.headers.authorization, (await readJson(req)).password);
    if (no) return answer(403, { error: no });
    drop(me);
    removeAll(me.name);
    forget(me.name);
    return answer(200, { ok: true });
  }
  return answer(405, { error: 'Use GET, PATCH or DELETE.' });
}

/** Single sign-on (sso.ts tells the whole way through): GET says what is on, GET /google and /google/back send
 * the browser to Google and back, POST trades a ticket for a sign-in. Someone new gets 202 first, and comes
 * back with the same ticket and a name, or with the name and password of the account to link. POST /studio
 * makes a ticket for Studio, which it trades at /studio/token. */
async function signingIn(req: IncomingMessage, res: ServerResponse, url: string): Promise<number> {
  const answer = (s: number, body: unknown) => (send(res, s, body), s);
  const go = (to: string) => (res.writeHead(302, { ...SAFE, Location: to, 'Cache-Control': 'no-store' }), res.end(), 302);
  const part = url.slice('/api/sign-in'.length).replace(/^\//, ''), q = new URL(req.url || '/', 'http://x').searchParams;
  if (req.method === 'GET' && !part) return answer(200, { google: sso.googleOn() });
  if (part.startsWith('google') && !sso.googleOn()) return answer(404, { error: 'Not found.' });
  if (tooManySignIns(ip(req))) return answer(429, { error: 'Too many tries: wait a minute.' });
  if (req.method === 'GET' && part === 'google') {
    const c = q.get('c');
    return sso.challengeOk(c) ? go(sso.toGoogle(c, q.get('to') || '')) : answer(400, { error: 'Bad address.' });
  }
  if (req.method === 'GET' && part === 'google/back') return go(await sso.fromGoogle(q));
  if (req.method !== 'POST') return answer(404, { error: 'Not found.' });
  const b = await readJson(req);
  if (part === 'studio') {
    const me = who(req.headers.authorization);
    if (!me) return answer(401, { error: 'Sign in first.' });
    return sso.challengeOk(b.c) ? answer(200, { ticket: sso.studioTicket(b.c, me.name) }) : answer(400, { error: 'Start again from Studio.' });
  }
  if (part && part !== 'studio/token') return answer(404, { error: 'Not found.' });
  const h = sso.holder(b.ticket, b.secret);
  if (!h) return answer(403, { error: 'This sign-in is too old: start again.' });
  if ('account' in h) {
    const u = user(h.account);
    sso.used(b.ticket);
    return u && part ? answer(200, tokenFor(u)) : answer(403, { error: 'This sign-in is too old: start again.' });
  }
  if (part) return answer(403, { error: 'This sign-in is not for Studio.' });
  const known = enter(h.google);
  const r = known || (b.link ? link(h.google, b.name, b.password) : b.name !== undefined ? joinWith(h.google, b) : null);
  if (!r) return answer(202, { new: true });
  if ('error' in r) return answer(b.link ? 403 : 400, r);
  sso.used(b.ticket);
  return answer(known || b.link ? 200 : 201, r);
}

/** A file of the website, never one outside it. */
function serveFile(req: IncomingMessage, res: ServerResponse) {
  let path: string;
  try {
    path = decodeURIComponent(new URL(req.url || '/', 'http://x').pathname);
  } catch {
    return send(res, 400, { error: 'Bad address.' });
  }
  if (path.includes('\0')) return send(res, 400, { error: 'Bad address.' });
  let file = normalize(join(ROOT, path));
  if (file !== ROOT && !file.startsWith(ROOT + sep)) return send(res, 403, { error: 'Not here.' });
  try {
    // A page address without .html (zcenery.nl/help, /nl/help) serves that page (D228).
    if (!extname(file) && !existsSync(file) && existsSync(file + '.html')) file += '.html';
    if (statSync(file).isDirectory()) file = join(file, 'index.html');
    const st = statSync(file);
    // Pages are checked on every visit (no-cache); files under /assets/ may be kept for a day.
    // The ETag lets a browser's check come back as a tiny 304 instead of the whole file.
    const etag = `"${st.size.toString(36)}-${Math.floor(st.mtimeMs).toString(36)}"`;
    const cache = path.startsWith('/assets/') ? 'public, max-age=86400' : 'no-cache';
    if (req.headers['if-none-match'] === etag) {
      res.writeHead(304, { ...SAFE, ETag: etag, 'Cache-Control': cache });
      return res.end();
    }
    res.writeHead(200, { ...SAFE, 'Content-Type': MIME[extname(file).toLowerCase()] || 'application/octet-stream', 'Content-Length': st.size, 'Cache-Control': cache, ETag: etag, 'Last-Modified': st.mtime.toUTCString() });
    if (req.method === 'HEAD') return res.end();
    createReadStream(file).pipe(res);
  } catch {
    res.writeHead(404, { ...SAFE, 'Content-Type': 'text/plain; charset=utf-8' });
    res.end('Not found');
  }
}

/** The library (D145, D148, D150): GET lists or gives a file; signed in, POST shares one, DELETE takes
 * your own out, …/team adds or takes off an owner (D153), …/star stars it or takes the star back, …/report reports one; admins …/restore a
 * hidden one. */
async function library(req: IncomingMessage, res: ServerResponse, url: string): Promise<number> {
  const q = new URL(req.url || '/', 'http://x').searchParams;
  const [id, act = ''] = url.slice('/api/library/'.length).split('/');
  const answer = (s: number, body: unknown) => (send(res, s, body), s);
  const me = who(req.headers.authorization), a = asker(me);
  if (url === '/api/library') {
    if (req.method === 'GET') {
      return answer(200, { items: find(q.get('q') || '', q.get('kind') || '', q.get('sort') || 'new', a, (q.get('by') || '').toLowerCase(), q.has('hidden'),
        (q.get('starred') || '').toLowerCase(), 200, { id: q.get('id') || '', forks: q.get('forks') || '' }) });
    }
    if (req.method !== 'POST') return answer(405, { error: 'Use GET or POST.' });
    if (!me) return answer(401, { error: 'Sign in to share.' });
    if (tooManyShares(me.name)) return answer(429, { error: 'Shared a lot already: try again in a minute.' });
    try {
      // Studio (D187) sends JSON: { file, name, note, tags, changes, id }; the website a form.
      if ((req.headers['content-type'] || '').startsWith('application/json')) {
        const body = await readJson(req, MAX_BYTES + 10_000);
        if (!body.file || typeof body.file !== 'object') return answer(400, { error: 'Add a .zhow, .zinger or .zcene file.' });
        const fields: Record<string, string> = {};
        for (const k of ['name', 'note', 'tags', 'changes', 'id']) if (typeof body[k] === 'string') fields[k] = body[k] as string;
        const r = share(JSON.stringify(body.file), fields, me);
        return 'error' in r ? answer(400, r) : answer(r.updated ? 200 : 201, r);
      }
      const { files, fields } = await readForm(req, 1, MAX_BYTES);
      if (!files.length) return answer(400, { error: 'Add a .zhow, .zinger or .zcene file.' });
      const r = share(new TextDecoder().decode(files[0].data), fields, me);
      return 'error' in r ? answer(400, r) : answer(r.updated ? 200 : 201, r);
    } catch (e) {
      return answer(400, { error: e instanceof Error ? e.message : 'That did not work.' });
    }
  }
  if (!/^[a-z0-9-]{1,80}$/.test(id) || !['', 'report', 'restore', 'star', 'team'].includes(act)) return answer(404, { error: 'Not in the library.' });
  if (act) {
    if (req.method !== 'POST') return answer(405, { error: 'Use POST.' });
    if (!me) return answer(401, { error: 'Sign in first.' });
    if (act === 'restore') {
      if (!restore(id, a)) return answer(403, { error: 'Only for admins.' });
      desk.log(me.name, 'showed again', get(id, false, a)?.meta.name);
      return answer(200, { ok: true });
    }
    if (act === 'team') {
      const r = team(id, me.name, await readJson(req) as { add?: string; remove?: string }, (n) => !!user(n));
      return 'error' in r ? answer(403, r) : answer(200, r);
    }
    if (act === 'star') {
      if (tooManyStars(ip(req))) return answer(429, { error: 'Too many stars at once: wait a minute.' });
      const r = star(id, a);
      return r ? answer(200, r) : answer(404, { error: 'Not in the library.' });
    }
    if (tooManyReports(ip(req))) return answer(429, { error: 'Too many reports: wait a minute.' });
    const r = report(id, a);
    if (!r) return answer(404, { error: 'Not in the library.' });
    if (r.news === 'first') firstReport(id);
    if (r.news === 'hid') check(id);
    return answer(200, { hidden: r.hidden });
  }
  if (req.method === 'DELETE') {
    if (!me) return answer(401, { error: 'Sign in first.' });
    const m = get(id, false, a)?.meta;
    if (!m || !remove(id, a)) return answer(403, { error: 'Not yours, or not in the library.' });
    if (!owns(m, me.name)) desk.log(me.name, 'took out', m.name);
    return answer(200, { ok: true });
  }
  if (req.method !== 'GET') return answer(405, { error: 'Use GET or DELETE.' });
  const x = get(id, q.has('download'), a);
  if (!x) return answer(404, { error: 'Not in the library.' });
  if (!q.has('download') && !q.has('file')) return answer(200, x.meta);
  res.writeHead(200, { ...SAFE, 'Content-Type': 'application/json', 'Cache-Control': 'no-store',
    ...(q.has('download') ? { 'Content-Disposition': `attachment; filename*=UTF-8''${encodeURIComponent(fileName(x.meta.name, x.meta.kind))}` } : {}) });
  res.end(JSON.stringify(credited(x.meta, x.file), null, 2));
  return 200;
}

/** A short form body (Mollie's webhook sends id=tr_…). */
function readText(req: IncomingMessage, max = 500): Promise<string> {
  return new Promise((ok) => {
    let text = '';
    req.setEncoding('utf8');
    req.on('data', (d: string) => { text += d; if (text.length > max) req.destroy(); });
    req.on('end', () => ok(text));
    req.on('error', () => ok(''));
  });
}

/** Ordering (orders.ts): only with ORDERS=on, else these addresses do not exist. */
async function orders(req: IncomingMessage, res: ServerResponse, url: string): Promise<number> {
  const answer = (s: number, body: unknown) => (send(res, s, body), s);
  if (!ordersOn()) return answer(404, { error: 'Not found.' });
  if (url === '/api/mollie/webhook') {
    if (req.method !== 'POST') return answer(405, { error: 'Use POST.' });
    const id = new URLSearchParams(await readText(req)).get('id') || '';
    try { await webhook(id); } catch (e) { console.log('mollie webhook:', e instanceof Error ? e.message : e); return answer(500, { error: 'Try again.' }); }
    return answer(200, { ok: true });
  }
  if (url === '/api/order/open') return answer(200, { open: true, payments: !!process.env.MOLLIE_KEY, test: !process.env.MOLLIE_KEY || process.env.MOLLIE_KEY.startsWith('test_') });
  if (url === '/api/order') {
    if (req.method !== 'POST') return answer(405, { error: 'Use POST.' });
    const r = checkOrder(await readJson(req, 6000));
    if ('error' in r) return answer(400, r);
    if (tooManyOrders(ip(req))) return answer(429, { error: 'Too many at once: wait a minute.' });
    const o = create(r.order);
    try {
      const checkout = await startPayment(o);
      if (!process.env.MOLLIE_KEY) await tellUnpaid(o).catch((e) => console.log('order mail:', e instanceof Error ? e.message : e));
      return answer(201, { id: o.id, t: o.token, checkout });
    } catch (e) {
      console.log('mollie:', e instanceof Error ? e.message : e);
      return answer(502, { id: o.id, t: o.token, error: 'The payment could not be started. Your order is saved: try paying again in a minute.' });
    }
  }
  const [id, act = ''] = url.slice('/api/order/'.length).split('/');
  const q = new URL(req.url || '/', 'http://x').searchParams;
  const token = String(q.get('t') || '');
  if (!view(id, token) || !['', 'pay'].includes(act)) return answer(404, { error: 'No such order.' });
  const o = load(id)!;
  if (act === 'pay') {
    if (req.method !== 'POST') return answer(405, { error: 'Use POST.' });
    if (tooManyOrders(ip(req))) return answer(429, { error: 'Too many at once: wait a minute.' });
    try { return answer(200, { checkout: await startPayment(o) }); } catch { return answer(502, { error: 'The payment could not be started: try again in a minute.' }); }
  }
  if (req.method !== 'GET') return answer(405, { error: 'Use GET.' });
  await refresh(o);
  return answer(200, view(id, token));
}

/** The admin screen (admin.ts, admin.html): only for admins, checked here on every call. */
async function admin(req: IncomingMessage, res: ServerResponse, url: string): Promise<number> {
  const answer = (s: number, body: unknown) => (send(res, s, body), s);
  const me = who(req.headers.authorization);
  if (!me || !isAdmin(me)) return answer(403, { error: 'Only for admins.' });
  const q = new URL(req.url || '/', 'http://x').searchParams, text = (q.get('q') || '').slice(0, 200);
  const [what, id = '', act = ''] = url.slice('/api/admin/'.length).split('/');
  const found = (x: unknown) => (x ? answer(200, x) : answer(404, { error: 'Not found.' }));
  if (req.method === 'GET' && !act) {
    if (what === 'overview' && !id) return answer(200, desk.overview(Math.min(90, Math.max(7, Number(q.get('days')) || 30))));
    if (what === 'server' && !id) return answer(200, desk.health());
    if (what === 'activity' && !id) return answer(200, { items: desk.activity(300) });
    if (what === 'search' && !id) return answer(200, desk.search(text));
    if (what === 'files') return id ? found(desk.file(id)) : answer(200, q.has('inside') ? await desk.inside(text) : desk.files(text, q.get('show') || ''));
    if (what === 'accounts') return id ? found(desk.person(id)) : answer(200, desk.people(text));
    if (what === 'orders' && !id) return answer(200, desk.sales(text));
    return answer(404, { error: 'Not found.' });
  }
  if (req.method !== 'POST') return answer(405, { error: 'Use GET or POST.' });
  const body = await readJson(req);
  if (what === 'files' && act === 'hide') return desk.hide(id, me.name, body.reason) ? answer(200, { ok: true }) : answer(404, { error: 'Only shared files can be hidden.' });
  if (what === 'accounts' && act === 'signout') return found(desk.signOut(id, me.name) && { ok: true });
  if (what === 'accounts' && act === 'close') {
    // This can't be undone, so a browser left signed in is not enough (accounts.ts, unsure).
    if (tooManySignIns(ip(req))) return answer(429, { error: 'Too many tries: wait a minute.' });
    if (!me.hash && String(body.password ?? '').trim().replace(/^@/, '').toLowerCase() !== id) return answer(403, { error: 'Type the name of the account you are closing.' });
    const no = unsure(me, req.headers.authorization, body.password);
    if (no) return answer(403, { error: no });
    const r = desk.close(id, me.name);
    return r === 'closed' ? answer(200, { ok: true }) : r === 'admin' ? answer(403, { error: 'An admin\'s account can only be closed by its owner.' }) : answer(404, { error: 'No such account.' });
  }
  return answer(404, { error: 'Not found.' });
}

export const server = createServer(async (req, res) => {
  const url = (req.url || '/').split('?')[0], from = performance.now();
  // Counted for the admin screen, without who asked. Left out: the cluster's own checks and the screen itself.
  if (!/^kube-probe/.test(req.headers['user-agent'] || '') && !url.startsWith('/api/admin/') && url !== '/api/health') {
    res.on('finish', () => monitor.note(req.method || '', url, /[?&]download\b/.test(req.url || ''), res.statusCode, performance.now() - from));
  }
  try {
    await handle(req, res, url);
  } catch (e) {
    // One broken request must not stop the site for everyone.
    console.log(new Date().toISOString(), req.method, url, 500, e instanceof Error ? e.stack : e);
    monitor.fault(url, e);
    if (res.headersSent) res.destroy(); else send(res, 500, { error: 'Something went wrong here: try again.' });
  }
});

async function handle(req: IncomingMessage, res: ServerResponse, url: string) {
  const done = (s: number) => console.log(new Date().toISOString(), req.method, url, s);
  if (url === '/api/health') { send(res, 200, { ok: true }); return; }
  if (url === '/api/library' || url.startsWith('/api/library/')) return done(await library(req, res, url));
  if (url === '/api/account' || url.startsWith('/api/account/')) return done(await account(req, res, url));
  if (url === '/api/sign-in' || url.startsWith('/api/sign-in/')) return done(await signingIn(req, res, url));
  if (url === '/api/order' || url.startsWith('/api/order/') || url === '/api/mollie/webhook') return done(await orders(req, res, url));
  if (url.startsWith('/api/admin/')) {
    const s = await admin(req, res, url);
    return req.method === 'GET' && s === 200 ? undefined : done(s); // the screen refreshes itself: only the rest is worth a line
  }
  if (url === '/api/stats') {
    // Visitor numbers (stats.ts): only for admins.
    if (!isAdmin(who(req.headers.authorization))) { send(res, 403, { error: 'Only for admins.' }); return done(403); }
    send(res, 200, { days: statsReport(Number(new URL(req.url || '/', 'http://x').searchParams.get('days')) || 30) });
    return done(200);
  }
  if (req.method !== 'GET' && req.method !== 'HEAD') { send(res, 405, { error: 'Not allowed.' }); return; }
  if (isPage(req.method, url)) count(url, ip(req), String(req.headers['user-agent'] || ''), req.headers.referer, req.headers.host?.split(':')[0]);
  serveFile(req, res);
}

if (import.meta.main ?? process.argv[1] === import.meta.filename) {
  checkWaiting();
  monitor.add('starts');
  for (const sig of ['SIGTERM', 'SIGINT'] as const) process.on(sig, () => { saveStats(); monitor.save(); process.exit(0); });
  server.listen(PORT, HOST, () => console.log(`Zcenery website on http://${HOST}:${PORT} (reported files wait for an admin)`));
}
