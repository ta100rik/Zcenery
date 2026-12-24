// The library (D145): shows (.zhow), artists (.zinger) and scenes (.zcene) people share, like a
// package hub. Each shared file is one JSON file on disk ({ meta, file }); the example shows of the
// repository and their artists and scenes are in it from the start and can't be removed.
// Sharing takes an account (D148, accounts.ts): a file belongs to whoever shared it, who can take it
// out again. Anyone signed in can report a file; at REPORTS reports it is hidden until an
// admin looks; moderate.ts notes on the card what it found.
import { createHash, randomBytes } from 'node:crypto';
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { about, artists, kindOf, KINDS, MAX_BYTES, scenes } from '../../../apps/web/site/library-core.mjs';

export type Kind = keyof typeof KINDS;
export type Meta = {
  id: string; kind: Kind; name: string; by: string; note: string; tags: string[];
  at: string; size: number; info: Record<string, number | string>; pulls: number; seed?: boolean;
  owner: string; hidden?: boolean; stars: number;
  /** Who look after it together (D153): the venue's people for a .zhow, the artist's lighting
   * technician(s) for a .zinger. Account names, the first is who shared it; `team` their names. */
  owners: string[]; team: string[];
  /** A newer version was shared (D151): when, and which version this is (1 = the first). */
  updated?: string; version?: number;
  /** What changed in this version, in the sharer's words (D152). */
  changes?: string;
  /** Built on another designer's file (D152): that file, and how many files were built on this one. */
  fork?: { id: string; name: string; by: string }; forks?: number;
  /** What the check found in a hidden file (moderate.ts), for its owners and the admins; `admin`: an
   * admin hid it, so nobody has to decide on it any more. */
  moderation?: Verdict & { at: string; admin?: boolean };
};
/** The check's result: remove = it clearly breaks the rules, unsure = a person should look. */
export type Verdict = { decision: 'remove' | 'unsure'; reason: string };
/** Stars: account name → when it starred (for Trending, D151). */
type Stars = Record<string, string>;
type Item = { meta: Meta; hash: string; reports: string[]; stars: Stars; file?: unknown };
const TREND_DAYS = 30;
/** Who asks: an account name, and whether it may look after the library. */
export type Asker = { name: string; admin: boolean } | null;

const EXAMPLES = resolve(import.meta.dirname, '../../../data/examples');
const MAX_ITEMS = 5000, REPORTS = 3;
const items = new Map<string, Item>();
let dir = '';

const sha = (s: string) => createHash('sha256').update(s).digest('hex');
const clean = (s: unknown, n: number) => String(s ?? '').replace(/[\u0000-\u001f\u007f<>]/g, '').replace(/\s+/g, ' ').trim().slice(0, n).trim();
const slug = (s: string) => s.toLowerCase().normalize('NFKD').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 40) || 'x';
export const tagsOf = (s: unknown) => [...new Set(String(s ?? '').toLowerCase().split(/[\s,#]+/).map((t) => t.replace(/[^\p{L}\p{N}-]/gu, '').slice(0, 20)).filter(Boolean))].slice(0, 5);

function put(meta: Omit<Meta, 'size' | 'info' | 'kind' | 'name' | 'pulls' | 'stars' | 'owners' | 'team'> & { name?: string; pulls?: number; owners?: string[]; team?: string[] }, file: unknown): Meta {
  const kind = kindOf(file) as Kind;
  const text = JSON.stringify(file);
  const info = about(kind, file) as unknown as Record<string, number | string>;
  const m: Meta = { ...meta, kind, name: clean(meta.name, 40) || String(info.name), size: text.length, info, pulls: meta.pulls ?? 0, stars: 0,
    owners: meta.owners || [meta.owner], team: meta.team || [meta.by] };
  items.set(m.id, { meta: m, hash: sha(text), reports: [], stars: {}, file: meta.seed ? file : undefined });
  return m;
}

/** The examples: every show, its artists and the scenes of its first songs. */
function seed() {
  let files: string[] = [];
  try { files = readdirSync(EXAMPLES).filter((f) => f.endsWith('.zhow')).sort(); } catch { return; }
  const at = '2026-01-01T00:00:00.000Z';
  for (const f of files) {
    let show: { name?: string };
    try { show = JSON.parse(readFileSync(join(EXAMPLES, f), 'utf8')); } catch { continue; }
    if (kindOf(show) !== 'zhow') continue;
    const s = slug(show.name || f), base = { by: 'Zcenery', owner: 'zcenery', at, seed: true, tags: ['example'] };
    put({ ...base, id: `ex-${s}`, note: 'An example show of the console: the venue, its rig and a line-up to play.' }, show);
    artists(show).forEach((z, k) => put({ ...base, id: `ex-${s}-a${k}`, note: `An artist of the example show ${show.name}.` }, z));
    const seen = new Set<string>();
    scenes(show).forEach(({ artist, song, file }, k) => {
      if (seen.has(artist)) return;
      seen.add(artist);
      put({ ...base, id: `ex-${s}-c${k}`, note: `From ${song} by ${artist}, in ${show.name}.` }, file);
    });
  }
}

/** Reads the shared files in `at` (made when missing) and the examples. */
export function openLibrary(at: string) {
  dir = at;
  items.clear();
  seed();
  mkdirSync(dir, { recursive: true });
  for (const f of readdirSync(dir).filter((x) => /^[a-f0-9]{12}\.json$/.test(x))) {
    try {
      const { meta, hash, reports, stars } = JSON.parse(readFileSync(join(dir, f), 'utf8'));
      const st = starsFrom(stars);
      if (meta?.id + '.json' === f && KINDS[meta.kind as Kind] && meta.owner) {
        items.set(meta.id, { meta: { ...meta, owners: meta.owners || [meta.owner], team: meta.team || [meta.by], stars: Object.keys(st).length }, hash, reports: reports || [], stars: st });
      }
    } catch { /* a damaged file stays out */ }
  }
  // Stars on the examples are kept apart: the examples themselves come from the repository.
  try {
    const seen = JSON.parse(readFileSync(join(dir, 'example-stars.json'), 'utf8')) as Record<string, unknown>;
    for (const [id, who] of Object.entries(seen)) {
      const x = items.get(id);
      if (x?.meta.seed) { x.stars = starsFrom(who); x.meta.stars = Object.keys(x.stars).length; }
    }
  } catch { /* none yet */ }
  recount();
}

const SORT = {
  new: (a: Meta, b: Meta) => b.at.localeCompare(a.at),
  pulls: (a: Meta, b: Meta) => b.pulls - a.pulls || b.at.localeCompare(a.at),
  stars: (a: Meta, b: Meta) => b.stars - a.stars || b.pulls - a.pulls || b.at.localeCompare(a.at),
  name: (a: Meta, b: Meta) => a.name.localeCompare(b.name),
};

/** Does `name` look after this file (D153)? */
export const owns = (m: Meta, name: string) => m.owners.includes(name);

/** Account name → the name on their files; main.ts gives the accounts' own (D153). */
let nameOf = (n: string) => n;
export const useNames = (f: (n: string) => string) => { nameOf = f; };
function names(m: Meta) {
  m.team = m.owners.map(nameOf);
  m.by = m.team.join(', ');
}

/** How many files were built on each one (D152), counted again after every change. */
function recount() {
  const n = new Map<string, number>();
  for (const x of items.values()) if (x.meta.fork) n.set(x.meta.fork.id, (n.get(x.meta.fork.id) || 0) + 1);
  for (const x of items.values()) {
    const k = n.get(x.meta.id);
    if (k) x.meta.forks = k; else delete x.meta.forks;
  }
}

/** The library file a show came from (`from`, written on download), if it is another account's. */
function forkOf(file: unknown, owner: string): Meta['fork'] {
  const id = (file as { from?: unknown })?.from;
  const x = typeof id === 'string' ? items.get(id) : undefined;
  return x && !owns(x.meta, owner) ? { id: x.meta.id, name: x.meta.name, by: x.meta.by } : undefined;
}

/** Stars as kept on disk; a list of names (the first stars) counts as starred now. */
function starsFrom(v: unknown): Stars {
  const now = new Date().toISOString();
  if (Array.isArray(v)) return Object.fromEntries(v.map((n) => [String(n), now]));
  return v && typeof v === 'object' ? (v as Stars) : {};
}

/** Stars of the last TREND_DAYS days: what is Trending. */
const recent = (x: Item, since = new Date(Date.now() - TREND_DAYS * 86_400_000).toISOString()) =>
  Object.values(x.stars).filter((at) => at >= since).length;

/** May `who` see this card? Hidden ones only for their owner and the admins. */
const sees = (m: Meta, who: Asker) => !m.hidden || (!!who && (who.admin || owns(m, who.name)));

/** The cards: found by words in the name, who shared it, the note and the tags; newest first.
 * `by` keeps one account's files, `starred` the files an account starred; `hidden` only the hidden
 * ones (for the admins). */
export function find(q = '', kind = '', sort = 'new', who: Asker = null, by = '', hidden = false, starred = '', max = 200,
  only: { id?: string; forks?: string } = {}): Meta[] {
  const words = q.toLowerCase().split(/\s+/).filter(Boolean);
  const found = [...items.values()].filter((x) => !starred || starred in x.stars)
    .filter((x) => (!only.id || x.meta.id === only.id) && (!only.forks || x.meta.fork?.id === only.forks))
    .filter(({ meta: m }) => sees(m, who) && (!hidden || m.hidden))
    .filter(({ meta: m }) => (!kind || m.kind === kind) && (!by || owns(m, by)))
    .filter(({ meta: m }) => words.every((w) => [m.name, m.by, m.note, ...m.tags].join(' ').toLowerCase().includes(w)));
  if (sort === 'trending') {
    const since = new Date(Date.now() - TREND_DAYS * 86_400_000).toISOString();
    const r = new Map(found.map((x) => [x, recent(x, since)]));
    found.sort((a, b) => (r.get(b) as number) - (r.get(a) as number) || SORT.stars(a.meta, b.meta));
  } else found.sort((a, b) => (SORT[sort as keyof typeof SORT] || SORT.new)(a.meta, b.meta));
  return found.slice(0, max).map((x) => x.meta);
}

/** One file, with its card; counts a download when `pull`. */
export function get(id: string, pull = false, who: Asker = null): { meta: Meta; file: unknown } | null {
  const x = items.get(id);
  if (!x || !sees(x.meta, who)) return null;
  let file = x.file;
  if (file === undefined) {
    try { file = JSON.parse(readFileSync(join(dir, id + '.json'), 'utf8')).file; } catch { return null; }
  }
  if (pull) {
    x.meta.pulls++;
    if (!x.meta.seed) save(x, file);
  }
  return { meta: x.meta, file };
}

function save(x: Item, file: unknown) {
  if (x.meta.seed) return saveExampleStars();
  writeFileSync(join(dir, x.meta.id + '.json'), JSON.stringify({ meta: x.meta, hash: x.hash, reports: x.reports, stars: x.stars, file }));
}

function saveExampleStars() {
  const seen = Object.fromEntries([...items.values()].filter((x) => x.meta.seed && x.meta.stars).map((x) => [x.meta.id, x.stars]));
  writeFileSync(join(dir, 'example-stars.json'), JSON.stringify(seen));
}

/** Stars a file, or takes the star back (like GitHub): once per account. Gives the new state. */
export function star(id: string, who: Asker): { starred: boolean; stars: number } | null {
  const x = items.get(id);
  if (!x || !who || !sees(x.meta, who)) return null;
  const on = !(who.name in x.stars);
  if (on) x.stars[who.name] = new Date().toISOString(); else delete x.stars[who.name];
  x.meta.stars = Object.keys(x.stars).length;
  const f = get(id, false, { name: '', admin: true });
  if (f) save(x, f.file);
  return { starred: on, stars: x.meta.stars };
}

/** The ids of the files an account starred. */
export const starsOf = (name: string) => [...items.values()].filter((x) => name in x.stars).map((x) => x.meta.id);

/** All the stars on an account's own files (shown on the designer's page). */
export const starsGot = (owner: string) => [...items.values()].filter((x) => owns(x.meta, owner) && !x.meta.seed).reduce((n, x) => n + x.meta.stars, 0);

/** Takes an account's stars and reports back (when it is closed). */
export function forget(name: string) {
  for (const x of items.values()) {
    const had = name in x.stars || x.reports.includes(name);
    if (!had) continue;
    delete x.stars[name];
    x.reports = x.reports.filter((n) => n !== name);
    x.meta.stars = Object.keys(x.stars).length;
    const f = get(x.meta.id, false, { name: '', admin: true });
    if (f) save(x, f.file);
  }
}

/** Shares a file under an account. Shared again under the same name and kind by one of its owners,
 * or with `id` (an edit of that file, D153), it is a new version of the file (D151): same card,
 * link, downloads and stars. Gives the card (and whether it
 * was a new version), or says what is wrong. */
export function share(text: string, fields: Record<string, string>, owner: { name: string; display: string }): { meta: Meta; updated?: boolean } | { error: string } {
  if (text.length > MAX_BYTES) return { error: `Files of at most ${MAX_BYTES / 1_000_000} MB.` };
  let file: unknown;
  try { file = JSON.parse(text); } catch { return { error: 'This is not a Zcenery file (it is not JSON).' }; }
  if (!kindOf(file)) return { error: 'This is not a Zcenery show, artist or scene (.zhow, .zinger or .zcene).' };
  const hash = sha(JSON.stringify(file));
  const same = [...items.values()].find((x) => x.hash === hash);
  if (same) return { error: `This file is in the library already: ${same.meta.name}.` };
  const kind = kindOf(file) as Kind, name = (clean(fields.name, 40) || String(about(kind, file).name)).toLowerCase();
  const byId = fields.id ? items.get(fields.id) : undefined;
  if (fields.id && (!byId || byId.meta.seed || !owns(byId.meta, owner.name))) return { error: 'Only its owners can change this file.' };
  if (byId && byId.meta.kind !== kind) return { error: `This file is a .${byId.meta.kind}: keep its kind.` };
  const old = byId || [...items.values()].find((x) => owns(x.meta, owner.name) && !x.meta.seed && x.meta.kind === kind && x.meta.name.toLowerCase() === name);
  if (old) {
    const m = old.meta;
    const meta = put({ ...m, name: byId ? clean(fields.name, 40) || String(about(kind, file).name) : m.name, note: clean(fields.note, 300) || m.note, tags: fields.tags ? tagsOf(fields.tags) : m.tags,
      updated: new Date().toISOString(), version: (m.version || 1) + 1, changes: clean(fields.changes, 200) || undefined,
      fork: forkOf(file, owner.name) || m.fork }, file);
    const x = items.get(meta.id) as Item;
    Object.assign(x, { reports: old.reports, stars: old.stars });
    x.meta.stars = m.stars;
    names(x.meta);
    save(x, file);
    recount();
    return { meta, updated: true };
  }
  if (items.size >= MAX_ITEMS) return { error: 'The library is full for now: try again later.' };
  const meta = put({ id: randomBytes(6).toString('hex'), name: fields.name, by: owner.display, owner: owner.name, note: clean(fields.note, 300),
    tags: tagsOf(fields.tags), at: new Date().toISOString(), fork: forkOf(file, owner.name) }, file);
  names(meta);
  save(items.get(meta.id) as Item, file);
  recount();
  return { meta };
}

/** Takes a file out: its owner or an admin. */
export function remove(id: string, who: Asker): boolean {
  const x = items.get(id);
  if (!x || !who || x.meta.seed || (!owns(x.meta, who.name) && !who.admin)) return false;
  items.delete(id);
  rmSync(join(dir, id + '.json'), { force: true });
  recount();
  return true;
}

/** Takes out every file of an account (when it is closed). */
export function removeAll(owner: string) {
  for (const x of [...items.values()]) {
    if (!owns(x.meta, owner) || x.meta.seed) continue;
    // A file others look after too stays with them (D153).
    if (x.meta.owners.length > 1) team(x.meta.id, owner, { remove: owner });
    else remove(x.meta.id, { name: owner, admin: false });
  }
}

/** Writes the new display name on every card of an account. */
export function rename(owner: string, _display: string) {
  for (const x of items.values()) {
    if (!owns(x.meta, owner) || x.meta.seed) continue;
    names(x.meta);
    const f = get(x.meta.id, false, { name: owner, admin: true });
    if (f) save(x, f.file);
  }
}

/** Reports a file (once per account). At REPORTS reports it is hidden. Says whether it is hidden, and
 * what is new: its `first` report, or that this one `hid` it. */
export function report(id: string, who: Asker): { hidden: boolean; news: 'first' | 'hid' | null } | null {
  const x = items.get(id);
  if (!x || !who || x.meta.seed || !sees(x.meta, who)) return null;
  let news: 'first' | 'hid' | null = null;
  if (!x.reports.includes(who.name) && !owns(x.meta, who.name) && x.reports.push(who.name) === 1) news = 'first';
  if (x.reports.length >= REPORTS && !x.meta.hidden) {
    x.meta.hidden = true;
    news = 'hid';
  }
  const f = get(id, false, { name: '', admin: true });
  if (f) save(x, f.file);
  return { hidden: !!x.meta.hidden, news };
}

/** What an admin may know of a file (admin.ts): how many reported it, never who. */
export type Known = { meta: Meta; reports: number; stars: Stars };
export const all = (): Known[] => [...items.values()].map((x) => ({ meta: x.meta, reports: x.reports.length, stars: x.stars }));

/** An admin hides a file at once; its owners see the reason on the card. */
export function hide(id: string, reason: string): Meta | null {
  const x = items.get(id);
  if (!x || x.meta.seed) return null;
  x.meta.hidden = true;
  x.meta.moderation = { decision: 'remove', reason: `An admin hid this file.${reason.trim() ? ` ${clean(reason, 300)}` : ''}`, at: new Date().toISOString(), admin: true };
  const f = get(id, false, { name: '', admin: true });
  if (f) save(x, f.file);
  return x.meta;
}

/** An admin shows a hidden file again and forgets its reports, whatever the check found. */
export function restore(id: string, who: Asker): boolean {
  const x = items.get(id);
  if (!x || !who?.admin || x.meta.seed) return false;
  x.reports = [];
  delete x.meta.hidden;
  delete x.meta.moderation;
  const f = get(id, false, who);
  if (f) save(x, f.file);
  return true;
}

/** Its owners add someone to look after a file with them, or take someone off (themselves too);
 * a file always keeps one owner (D153). Gives the new team, or says what is wrong. */
export function team(id: string, by: string, change: { add?: string; remove?: string }, exists: (n: string) => boolean = () => true):
  { owners: string[]; team: string[] } | { error: string } {
  const x = items.get(id);
  if (!x || x.meta.seed || !owns(x.meta, by)) return { error: 'Only its owners can change who looks after it.' };
  const m = x.meta, add = (change.add || '').toLowerCase(), rm = (change.remove || '').toLowerCase();
  if (add) {
    if (!exists(add)) return { error: `There is no account ${add}.` };
    if (m.owners.length >= 10) return { error: 'At most 10 owners.' };
    if (!m.owners.includes(add)) m.owners.push(add);
  }
  if (rm) {
    if (m.owners.length === 1 && m.owners[0] === rm) return { error: 'A file keeps one owner: take it out instead.' };
    m.owners = m.owners.filter((n) => n !== rm);
    m.owner = m.owners[0];
  }
  names(m);
  const f = get(id, false, { name: '', admin: true });
  if (f) save(x, f.file);
  return { owners: m.owners, team: m.team };
}

/** Hidden files that were not checked yet. */
export const waiting = () => [...items.values()].filter((x) => x.meta.hidden && !x.meta.moderation && !x.meta.seed).map((x) => x.meta.id);

/** Keeps the check's result on a hidden file, for its owners and the admins to see. */
export function settle(id: string, v: Verdict): boolean {
  const x = items.get(id);
  if (!x || !x.meta.hidden || x.meta.seed) return false;
  x.meta.moderation = { ...v, at: new Date().toISOString() };
  const f = get(id, false, { name: '', admin: true });
  if (f) save(x, f.file);
  return true;
}
