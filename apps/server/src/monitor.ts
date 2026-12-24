// How the site itself is doing, for the admin screen (admin.ts): requests, errors, sign-in failures,
// speed, and what people did (downloads, shares …). Only counts: never an address, an account or a
// browser. Totals per day are kept 90 days in monitor.json; the rest is in memory since the start.
import { readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export const COUNTS = ['requests', 'errors', 'limited', 'badSignIns', 'signIns', 'signUps', 'shares', 'downloads', 'stars', 'reports', 'starts'] as const;
export type Count = (typeof COUNTS)[number];
export type Totals = Record<Count, number>;
export type Seen = { at: string; method: string; path: string; status: number; ms: number };
const KEEP_DAYS = 90, KEEP_CALLS = 300, KEEP_SPEEDS = 1000, KEEP_MISSING = 200;

let file = '', dirty = false;
let days: Record<string, Partial<Totals>> = {};
let hours = new Map<string, { requests: number; errors: number }>();
let calls: Seen[] = [], speeds: number[] = [], faults: { at: string; path: string; what: string }[] = [];
const missing = new Map<string, number>();

const none = () => Object.fromEntries(COUNTS.map((k) => [k, 0])) as Totals;
const back = (now: Date, n: number) => new Date(now.getTime() - n * 86_400_000).toISOString().slice(0, 10);

export function openMonitor(dir: string) {
  file = join(dir, 'monitor.json');
  try { days = JSON.parse(readFileSync(file, 'utf8')); } catch { days = {}; }
  hours = new Map(); calls = []; speeds = []; faults = []; missing.clear();
  setInterval(save, 60_000).unref();
}

export function save() {
  if (!dirty || !file) return;
  writeFileSync(`${file}.tmp`, JSON.stringify(days));
  renameSync(`${file}.tmp`, file);
  dirty = false;
}

export function add(k: Count, now = new Date()) {
  const date = now.toISOString().slice(0, 10);
  if (!days[date]) {
    days[date] = {};
    for (const d of Object.keys(days)) if (d < back(now, KEEP_DAYS)) delete days[d];
  }
  days[date][k] = (days[date][k] || 0) + 1;
  dirty = true;
}

/** What a request that was answered did, besides being a request. */
export function meaning(method: string, path: string, download: boolean, status: number): Count | null {
  if (status === 429) return 'limited';
  if (path === '/api/account/login') return status === 200 ? 'signIns' : status === 403 ? 'badSignIns' : null;
  // Single sign-on: 200 signed in, 201 a new account, 202 still picks a name.
  if (path === '/api/sign-in' && method === 'POST') return status === 200 ? 'signIns' : status === 201 ? 'signUps' : status === 403 ? 'badSignIns' : null;
  if (status >= 300) return null;
  if (path === '/api/sign-in/studio/token') return 'signIns';
  if (path === '/api/account/signup') return 'signUps';
  if (path === '/api/library') return method === 'POST' ? 'shares' : null;
  if (!path.startsWith('/api/library/')) return null;
  if (method === 'POST' && path.endsWith('/star')) return 'stars';
  if (method === 'POST' && path.endsWith('/report')) return 'reports';
  return method === 'GET' && download ? 'downloads' : null;
}

/** Notes one answered request. `path` comes without what is behind the ?, which can hold an order's key. */
export function note(method: string, path: string, download: boolean, status: number, ms: number, now = new Date()) {
  add('requests', now);
  if (status >= 500) add('errors', now);
  const m = meaning(method, path, download, status);
  if (m) add(m, now);
  const h = now.toISOString().slice(0, 13), hour = hours.get(h) || { requests: 0, errors: 0 };
  hour.requests++;
  if (status >= 500) hour.errors++;
  hours.set(h, hour);
  while (hours.size > 25) hours.delete(hours.keys().next().value as string);
  speeds.push(ms);
  if (speeds.length > KEEP_SPEEDS) speeds.shift();
  if (path.startsWith('/api/') || status >= 500) {
    calls.push({ at: now.toISOString(), method, path: path.slice(0, 120), status, ms: Math.round(ms) });
    if (calls.length > KEEP_CALLS) calls.shift();
  } else if (status === 404) {
    const p = path.slice(0, 120);
    if (missing.has(p) || missing.size < KEEP_MISSING) missing.set(p, (missing.get(p) || 0) + 1);
  }
}

/** Something went wrong inside the server. */
export function fault(path: string, e: unknown) {
  faults.push({ at: new Date().toISOString(), path: path.slice(0, 120), what: (e instanceof Error ? e.message : String(e)).slice(0, 300) });
  if (faults.length > 50) faults.shift();
}

/** The last `n` days, oldest first, with the empty days in between. */
export const daily = (n: number, now = new Date()) =>
  Array.from({ length: n }, (_, i) => back(now, n - 1 - i)).map((date) => ({ date, ...none(), ...days[date] }));

/** The last 24 hours, oldest first (since the start: before it they are 0). */
export const hourly = (now = new Date()) =>
  Array.from({ length: 24 }, (_, i) => new Date(now.getTime() - (23 - i) * 3_600_000).toISOString().slice(0, 13))
    .map((h) => ({ at: h + ':00:00.000Z', ...(hours.get(h) || { requests: 0, errors: 0 }) }));

export function speed() {
  const s = [...speeds].sort((a, b) => a - b), at = (p: number) => Math.round(s[Math.min(s.length - 1, Math.floor(s.length * p))] ?? 0);
  return { of: s.length, half: at(0.5), slow: at(0.95), slowest: at(1) };
}

export const recent = () => ({
  calls: [...calls].reverse(), faults: [...faults].reverse(),
  missing: [...missing].sort((a, b) => b[1] - a[1]).slice(0, 20).map(([path, n]) => ({ path, n })),
});
