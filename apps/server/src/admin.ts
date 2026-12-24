// The admin screen's side of the server (admin.html, /api/admin): look up accounts, files and orders,
// and see how the library and the site are doing. main.ts lets only admins in. What admins do is kept
// 90 days in admin-log.json. Deliberately never given out, also not to an admin: password hashes,
// sign-in tokens, order keys, and who reported a file (the privacy policy promises that).
import { readdirSync, readFileSync, renameSync, statfsSync, statSync, writeFileSync } from 'node:fs';
import { availableParallelism, freemem, loadavg, totalmem } from 'node:os';
import { join } from 'node:path';
import { monitorEventLoopDelay } from 'node:perf_hooks';
import * as accounts from './accounts.ts';
import * as library from './library.ts';
import { mailState } from './mail.ts';
import { judge, textOf } from './moderate.ts';
import * as monitor from './monitor.ts';
import * as orders from './orders.ts';
import { report as visitors } from './stats.ts';

const DAY = 86_400_000, KEEP_LOG_DAYS = 90, KEEP_LOG = 2000, MAX_ROWS = 500;
const ADMIN = { name: '', admin: true };
const LINKS = [
  { name: 'Helpdesk tickets', url: 'https://zcenery.atlassian.net/jira/servicedesk/projects/ZS/queues' },
  { name: 'Uptime monitor', url: 'https://dashboard.uptimerobot.com/monitors' },
  { name: 'Servers (Hetzner)', url: 'https://console.hetzner.cloud/projects' },
  { name: 'Domain and backups (Cloudflare)', url: 'https://dash.cloudflare.com/' },
  { name: 'Mailboxes (Migadu)', url: 'https://admin.migadu.com/' },
  { name: 'Studio downloads (GitHub)', url: 'https://github.com/ta100rik/zcenery-releases/releases' },
];

/* ---------- what admins did ---------- */
export type Did = { at: string; by: string; what: string; on: string };
let dir = '', did: Did[] = [];
const lag = monitorEventLoopDelay({ resolution: 50 });

export function openAdmin(at: string) {
  dir = at;
  try { did = JSON.parse(readFileSync(join(dir, 'admin-log.json'), 'utf8')); } catch { did = []; }
  lag.enable();
}

/** Keeps what an admin did. `on` is a file's name, never an account's: a closed account is forgotten. */
export function log(by: string, what: string, on = '', now = new Date()) {
  const oldest = new Date(now.getTime() - KEEP_LOG_DAYS * DAY).toISOString();
  did = [...did.filter((x) => x.at >= oldest), { at: now.toISOString(), by, what, on }].slice(-KEEP_LOG);
  writeFileSync(join(dir, 'admin-log.json.tmp'), JSON.stringify(did));
  renameSync(join(dir, 'admin-log.json.tmp'), join(dir, 'admin-log.json'));
}

/* ---------- looking things up ---------- */
const words = (q: string) => q.toLowerCase().split(/\s+/).filter(Boolean);
const has = (all: string[], ...parts: unknown[]) => { const t = parts.join(' ').toLowerCase(); return all.every((w) => t.includes(w)); };

const fileRow = (x: library.Known) => ({ ...x.meta, reports: x.reports });

export function files(q = '', show = '') {
  const w = words(q);
  const found = library.all().filter(({ meta: m, reports }) =>
    (show !== 'reported' || reports > 0 || m.hidden) && (show !== 'hidden' || m.hidden) && (show !== 'shared' || !m.seed) && (show !== 'examples' || m.seed)
    && has(w, m.id, m.name, m.by, ...m.owners, m.note, ...m.tags, m.changes || ''));
  found.sort((a, b) => (b.meta.updated || b.meta.at).localeCompare(a.meta.updated || a.meta.at));
  return { total: found.length, items: found.slice(0, MAX_ROWS).map(fileRow) };
}

/** Everything about one file: its card, who starred it, the words inside it and what the check says. */
export function file(id: string) {
  const x = library.all().find((k) => k.meta.id === id), f = library.get(id, false, ADMIN);
  if (!x || !f) return null;
  const texts = textOf(f.file);
  return { ...fileRow(x), starred: Object.entries(x.stars).map(([name, at]) => ({ name, at })).sort((a, b) => b.at.localeCompare(a.at)),
    builtOnIt: library.all().filter((k) => k.meta.fork?.id === id).map((k) => ({ id: k.meta.id, name: k.meta.name, by: k.meta.by })),
    texts: texts.slice(0, 500), textCount: texts.length, check: judge(x.meta, texts) };
}

/** Files with these words somewhere inside them (a song, a fixture, a note), read one by one. */
export async function inside(q: string) {
  const w = words(q), items: (ReturnType<typeof fileRow> & { hits: string[]; hitCount: number })[] = [];
  if (!w.length) return { total: 0, items };
  for (const x of library.all()) {
    const f = library.get(x.meta.id, false, ADMIN);
    const hits = f ? textOf(f.file).filter((t) => has(w, t)) : [];
    if (hits.length) items.push({ ...fileRow(x), hits: hits.slice(0, 5), hitCount: hits.length });
    if (items.length >= 100) break;
    await new Promise((ok) => setImmediate(ok)); // visitors go first
  }
  return { total: items.length, items };
}

function accountRow(u: accounts.User, known: library.Known[], now = Date.now()) {
  const mine = known.filter((x) => !x.meta.seed && library.owns(x.meta, u.name));
  const open = u.tokens.filter((t) => t.until > now);
  return { ...accounts.pub(u), files: mine.length, hidden: mine.filter((x) => x.meta.hidden).length, reported: mine.filter((x) => x.reports).length,
    got: mine.reduce((n, x) => n + x.meta.stars, 0), pulls: mine.reduce((n, x) => n + x.meta.pulls, 0),
    starred: known.filter((x) => u.name in x.stars).length, devices: open.length, signedIn: accounts.lastSignIn(u) };
}

export function people(q = '') {
  const w = words(q), known = library.all();
  const found = accounts.all().filter((u) => has(w, u.name, u.display, u.bio)).sort((a, b) => b.at.localeCompare(a.at));
  return { total: found.length, items: found.slice(0, MAX_ROWS).map((u) => accountRow(u, known)) };
}

export function person(name: string) {
  const u = accounts.user(name), known = library.all();
  if (!u) return null;
  return { ...accountRow(u, known),
    theirs: known.filter((x) => !x.meta.seed && library.owns(x.meta, u.name)).map(fileRow),
    starredFiles: known.filter((x) => u.name in x.stars).map((x) => ({ id: x.meta.id, name: x.meta.name, kind: x.meta.kind, at: x.stars[u.name] })) };
}

/** An order as an admin sees it: everything but the key that opens the buyer's own order page. */
const orderRow = ({ token: _key, ...o }: orders.Order) => ({ ...o, status: orders.status(o as orders.Order), paid: orders.paid(o as orders.Order), due: orders.due(o as orders.Order) });
export function sales(q = '') {
  if (!orders.ordersOn()) return { on: false, total: 0, items: [] };
  const w = words(q), found = orders.all().filter((o) => has(w, o.id, o.summary, o.customer.name, o.customer.email, o.customer.city, o.customer.postcode));
  return { on: true, total: found.length, items: found.slice(0, MAX_ROWS).map(orderRow) };
}

/** One search over everything. */
export const search = (q: string) => words(q).length
  ? { files: files(q).items.slice(0, 8), accounts: people(q).items.slice(0, 8), orders: sales(q).items.slice(0, 8) }
  : { files: [], accounts: [], orders: [] };

/* ---------- monitoring ---------- */
/** What happened in the library lately, newest first, from the dates the library keeps anyway. */
export function activity(max = 60) {
  const a: { at: string; what: string; who?: string; id?: string; on?: string }[] = [];
  for (const u of accounts.all()) a.push({ at: u.at, what: 'joined', who: u.name });
  for (const { meta: m, stars } of library.all()) {
    const on = { id: m.id, on: m.name };
    if (!m.seed) a.push({ at: m.at, what: 'shared', who: m.owner, ...on });
    if (m.updated) a.push({ at: m.updated, what: `shared version ${m.version} of`, who: m.owners.length === 1 ? m.owner : undefined, ...on });
    if (m.moderation && !m.moderation.admin) a.push({ at: m.moderation.at, what: 'was hidden after reports', ...on });
    for (const [who, at] of Object.entries(stars)) a.push({ at, what: 'starred', who, ...on });
  }
  for (const x of did) a.push({ at: x.at, what: x.what, who: x.by, on: x.on });
  return a.sort((x, y) => y.at.localeCompare(x.at)).slice(0, max);
}

/** Size of the files in the data folder (one level of folders deep: users, orders). */
function sizeOf(at: string, deep = true): number {
  let n = 0;
  try {
    for (const f of readdirSync(at, { withFileTypes: true })) {
      if (f.isFile()) n += statSync(join(at, f.name)).size;
      else if (f.isDirectory() && deep) n += sizeOf(join(at, f.name), false);
    }
  } catch { /* being changed right now: the next look has it */ }
  return n;
}

export function machine() {
  const disk = statfsSync(dir), size = disk.blocks * disk.bsize, free = disk.bavail * disk.bsize, m = process.memoryUsage();
  // In a container this is the container's own limit (1 GB on our server); 0 or huge when there is none.
  const cap = process.constrainedMemory(), limit = cap > 0 && cap < totalmem() ? cap : totalmem();
  return { version: process.env.VERSION || '', node: process.version, up: Math.round(process.uptime()), memory: m.rss, memoryLimit: limit, serverMemoryFree: freemem(),
    load: loadavg()[0], cpus: availableParallelism(), disk: size, diskFree: free, data: sizeOf(dir), lag: Math.round(lag.mean / 1e6 - 50) || 0, mail: mailState(), orders: orders.ordersOn() };
}

export type Alert = { level: 'bad' | 'warn'; text: string; go: string };
/** What needs an admin now. */
export function alerts(server = machine()): Alert[] {
  const out: Alert[] = [], n = (k: number, one: string, many = one + 's') => `${k} ${k === 1 ? one : many}`;
  const known = library.all(), hidden = known.filter((x) => x.meta.hidden && !x.meta.moderation?.admin).length, reported = known.filter((x) => !x.meta.hidden && x.reports).length;
  const today = monitor.daily(1)[0], errors = monitor.hourly().reduce((a, h) => a + h.errors, 0);
  if (hidden) out.push({ level: 'bad', text: `${n(hidden, 'hidden file')} to decide on`, go: 'files/hidden' });
  if (reported) out.push({ level: 'warn', text: `${n(reported, 'file')} reported, still visible`, go: 'files/reported' });
  if (errors) out.push({ level: 'bad', text: `${n(errors, 'server error')} in the last 24 hours`, go: 'server' });
  if (server.diskFree / server.disk < 0.15) out.push({ level: 'bad', text: `Disk almost full: ${Math.round((server.diskFree / server.disk) * 100)} % free`, go: 'server' });
  if (server.memory / server.memoryLimit > 0.85) out.push({ level: 'warn', text: 'The site uses most of its memory', go: 'server' });
  if (today.badSignIns >= 50) out.push({ level: 'warn', text: `${n(today.badSignIns, 'failed sign-in')} today: someone may be guessing passwords`, go: 'server' });
  if (today.starts >= 4) out.push({ level: 'warn', text: `The site started ${today.starts} times today`, go: 'server' });
  if (server.mail.failed) out.push({ level: 'bad', text: `Last mail failed: ${server.mail.failed}`, go: 'server' });
  else if (!server.mail.on) out.push({ level: 'warn', text: 'Mail is not set up: reports send no ticket', go: 'server' });
  const toShip = orders.ordersOn() ? orders.all().filter((o) => orders.status(o) !== 'waiting').length : 0;
  if (toShip) out.push({ level: 'warn', text: `${n(toShip, 'paid order')} to handle`, go: 'orders' });
  return out;
}

/** Things made per day, from the dates they carry. */
function perDay(dates: string[], n: number, now = Date.now()) {
  const c = new Map<string, number>();
  for (const d of dates) c.set(d.slice(0, 10), (c.get(d.slice(0, 10)) || 0) + 1);
  return Array.from({ length: n }, (_, i) => new Date(now - (n - 1 - i) * DAY).toISOString().slice(0, 10)).map((date) => c.get(date) || 0);
}

export function overview(n = 30) {
  const known = library.all(), shared = known.filter((x) => !x.meta.seed), us = accounts.all(), server = machine();
  const seen = new Map(visitors(90).map((d) => [d.date, d]));
  const made = { signUps: perDay(us.map((u) => u.at), n), shares: perDay(shared.map((x) => x.meta.at), n) };
  return {
    alerts: alerts(server), server, links: LINKS,
    totals: { accounts: us.length, files: shared.length, examples: known.length - shared.length, hidden: shared.filter((x) => x.meta.hidden).length,
      downloads: shared.reduce((a, x) => a + x.meta.pulls, 0), stars: known.reduce((a, x) => a + x.meta.stars, 0),
      devices: us.reduce((a, u) => a + u.tokens.filter((t) => t.until > Date.now()).length, 0) },
    kinds: { zhow: shared.filter((x) => x.meta.kind === 'zhow').length, zinger: shared.filter((x) => x.meta.kind === 'zinger').length, zcene: shared.filter((x) => x.meta.kind === 'zcene').length },
    days: monitor.daily(n).map((d, i) => {
      const v = seen.get(d.date);
      return { ...d, signUps: made.signUps[i], shares: made.shares[i], visitors: v?.visitors || 0, views: v ? Object.values(v.views).reduce((a, b) => a + b, 0) : 0 };
    }),
    activity: activity(12),
  };
}

export const health = () => ({ server: machine(), links: LINKS, hours: monitor.hourly(), days: monitor.daily(30), speed: monitor.speed(), ...monitor.recent(), log: [...did].reverse().slice(0, 100) });

/* ---------- doing something ---------- */
/** Hides a file at once, with an optional reason for its owners. */
export function hide(id: string, by: string, reason: unknown): boolean {
  const m = library.hide(id, String(reason ?? ''));
  if (m) log(by, 'hid', m.name);
  return !!m;
}

/** Signs an account out everywhere (a lost laptop, a stolen password). */
export function signOut(name: string, by: string): boolean {
  const u = accounts.user(name);
  if (!u) return false;
  accounts.signOutAll(u);
  log(by, 'signed an account out everywhere');
  return true;
}

/** Closes someone's account with its files and stars, as they could themselves. Never an admin's. */
export function close(name: string, by: string): 'closed' | 'admin' | null {
  const u = accounts.user(name);
  if (!u) return null;
  if (accounts.isAdmin(u)) return 'admin';
  accounts.drop(u);
  library.removeAll(u.name);
  library.forget(u.name);
  log(by, 'closed an account');
  return 'closed';
}
