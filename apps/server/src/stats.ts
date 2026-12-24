// Visitor numbers without cookies or outside services: page views per page, visitors per day and
// where visitors came from. A visitor is a hash of the address and the browser with a salt that is
// made new every day and never written down, so a visitor can't be followed from one day to the next
// and nobody, us included, can get an address back from the numbers. Bots are left out.
import { createHash, randomBytes } from 'node:crypto';
import { readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export type Day = { views: Record<string, number>; visitors: number; from: Record<string, number> };
const KEEP_DAYS = 90;
const BOT = /bot|crawl|spider|slurp|preview|monitor|curl|wget|python|headless|lighthouse/i;

let file = '';
let days: Record<string, Day> = {};
let today = '', salt = Buffer.alloc(0), seen = new Set<string>();
let dirty = false;

export function openStats(dir: string) {
  file = join(dir, 'stats.json');
  try { days = JSON.parse(readFileSync(file, 'utf8')); } catch { days = {}; }
  setInterval(save, 60_000).unref();
}

export function save() {
  if (!dirty || !file) return;
  writeFileSync(`${file}.tmp`, JSON.stringify(days));
  renameSync(`${file}.tmp`, file);
  dirty = false;
}

/** Our own pages: an admin looking at the numbers is no visitor. */
const OWN = new Set(['/admin.html', '/stats.html']);

/** Is this request a page someone looks at (not an asset, not the API)? */
export const isPage = (method: string | undefined, url: string) =>
  method === 'GET' && !OWN.has(url) && (url === '/' || url.endsWith('/') || url.endsWith('.html'));

/** Counts one page view. `ip` and `ua` are only hashed with today's salt, never kept. */
export function count(page: string, ip: string, ua: string, referer: string | undefined, ownHost: string | undefined, now = new Date()) {
  if (!ua || BOT.test(ua)) return;
  const d = now.toISOString().slice(0, 10);
  if (d !== today) { today = d; salt = randomBytes(16); seen = new Set(); prune(now); }
  const day = (days[d] ||= { views: {}, visitors: 0, from: {} });
  const path = page.endsWith('/') ? `${page}index.html` : page;
  day.views[path] = (day.views[path] || 0) + 1;
  const v = createHash('sha256').update(salt).update(ip).update('\0').update(ua).digest('base64url').slice(0, 16);
  if (!seen.has(v)) { seen.add(v); day.visitors++; }
  const host = refHost(referer);
  if (host && host !== ownHost && host !== `test.${ownHost}`) day.from[host] = (day.from[host] || 0) + 1;
  dirty = true;
}

const refHost = (r: string | undefined) => { try { return r ? new URL(r).hostname.replace(/^www\./, '') : ''; } catch { return ''; } };

function prune(now: Date) {
  const oldest = new Date(now.getTime() - KEEP_DAYS * 86_400_000).toISOString().slice(0, 10);
  for (const d of Object.keys(days)) if (d < oldest) delete days[d];
}

/** The numbers for the last `n` days, newest first. */
export const report = (n = 30) =>
  Object.keys(days).sort().reverse().slice(0, n).map((date) => ({ date, ...days[date] }));
