// Zcenery library (D145), the logic shared by the library page and the server:
// what kind of file a shared file is, what is in it, the artists of a show as .zinger files, and a
// show composed from a venue and artists and scenes out of the library. Plain JSON in, plain JSON out.

/** The kinds of file the library holds: their extension, name and what the file's `format` says. */
export const KINDS = {
  zhow: { n: 'Venue', many: 'Venues', format: 'zcenery-show' },
  zinger: { n: 'Artist', many: 'Artists', format: 'zcenery-zinger' },
  zcene: { n: 'Scene', many: 'Scenes', format: 'zcenery-zcene' },
};
export const MAX_BYTES = 2_000_000;

const sv = (p) => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${p}</svg>`;
/** The kinds' icons, as on the console's line-up: a stage, an artist, a scene (a beam). */
export const ICON = {
  all: sv('<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>'),
  zhow: sv('<path d="M3 5h18"/><path d="M7 5l-3 12h6zM17 5l-3 12h6z"/><path d="M2 20h20"/>'),
  zinger: sv('<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3M8 21h8"/>'),
  zcene: sv('<circle cx="12" cy="5" r="2.5"/><path d="M10 7l-5 13h14L14 7"/>'),
  get: sv('<path d="M12 4v11M7 10l5 5 5-5M5 20h14"/>'),
  use: sv('<path d="M12 5v14M5 12h14"/>'),
  user: sv('<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/>'),
  out: sv('<path d="M15 4h4v16h-4M10 8l-4 4 4 4M6 12h10"/>'),
  flag: sv('<path d="M5 21V4M5 4h11l-2 4 2 4H5"/>'),
  bin: sv('<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"/>'),
  edit: sv('<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="M13 7l4 4"/>'),
  fork: sv('<circle cx="6" cy="5" r="2"/><circle cx="18" cy="5" r="2"/><circle cx="12" cy="19" r="2"/><path d="M6 7v2a3 3 0 0 0 3 3h6a3 3 0 0 0 3-3V7M12 12v5"/>'),
  star: sv('<path d="M12 3.5l2.6 5.3 5.9.9-4.3 4.1 1 5.8-5.2-2.8-5.2 2.8 1-5.8-4.3-4.1 5.9-.9z"/>'),
  team: sv('<circle cx="9" cy="8" r="3.5"/><path d="M2.5 20a6.5 6.5 0 0 1 13 0"/><circle cx="17" cy="9" r="2.5"/><path d="M16 14.2a5 5 0 0 1 5.5 5"/>'),
  show: sv('<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>'),
};

const obj = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
const list = (v) => (Array.isArray(v) ? v : []);
const clean = (s, n) => String(s ?? '').replace(/[\u0000-\u001f\u007f<>]/g, '').replace(/\s+/g, ' ').trim().slice(0, n).trim();

/** The kind of a file (`zhow`, `zinger` or `zcene`), or null when it is none of them. */
export function kindOf(d) {
  if (!obj(d) || (typeof d.version === 'number' && d.version > 1)) return null;
  const k = Object.keys(KINDS).find((x) => KINDS[x].format === d.format);
  if (k === 'zhow' && Array.isArray(d.fixtures) && Array.isArray(d.scenery)) return k;
  if (k === 'zinger' && obj(d.zinger) && Array.isArray(d.zinger.zongs)) return k;
  if (k === 'zcene' && obj(d.zcene)) return k;
  return null;
}

const fxCount = (zcenes) => list(zcenes).reduce((n, c) => n + list(c?.fx).length, 0);

/** Name and counts of a file, for its card in the library. */
export function about(kind, d) {
  if (kind === 'zhow') {
    const zs = list(d.festival?.zingers);
    const songs = zs.flatMap((z) => list(z?.zongs));
    return { name: clean(d.name, 40) || 'Untitled', fixtures: list(d.fixtures).length, artists: zs.length, songs: songs.length,
      scenes: songs.reduce((n, s) => n + list(s?.zcenes).length, 0) };
  }
  if (kind === 'zinger') {
    const z = d.zinger, songs = list(z.zongs);
    return { name: clean(z.name, 30) || 'Artist', fixtures: list(z.fixtures).length, songs: songs.length,
      scenes: songs.reduce((n, s) => n + list(s?.zcenes).length, 0), effects: songs.reduce((n, s) => n + fxCount(s?.zcenes), 0) };
  }
  const c = d.zcene;
  return { name: clean(c.name, 40) || 'Scene', groups: Object.keys(obj(c.g) ? c.g : {}).length, effects: list(c.fx).length };
}

/** One line about a file: "78 fixtures · 7 artists · 52 scenes". */
export function aboutText(a) {
  const say = (n, one, many) => (n ? `${n} ${n === 1 ? one : many}` : '');
  return [say(a.fixtures, 'fixture', 'fixtures'), say(a.artists, 'artist', 'artists'), say(a.songs, 'song', 'songs'),
    say(a.scenes, 'scene', 'scenes'), say(a.groups, 'group', 'groups'), say(a.effects, 'effect', 'effects')].filter(Boolean).join(' · ');
}

const copy = (v) => JSON.parse(JSON.stringify(v));

/**
 * The artists of a show as .zinger files, as the console writes them: their own fixtures without
 * placement (with the type when the show has it saved), their songs and their default changeover.
 */
export function artists(show) {
  const types = obj(show.types) ? show.types : {};
  const trans = list(show.festival?.trans);
  return list(show.festival?.zingers).map((z0) => {
    const z = copy(z0);
    z.fixtures = list(z.fixtures).map((x) => {
      const { id: _id, ...rest } = x;
      return types[x.type] ? { ...rest, def: types[x.type] } : rest;
    });
    const t = trans.filter((m) => m.id != null && m.id === z.trans);
    return { format: KINDS.zinger.format, version: 1, zinger: z, trans: copy(t) };
  });
}

/** Every scene of a show as a .zcene file, with the artist and song it is from. */
export function scenes(show) {
  return list(show.festival?.zingers).flatMap((z) => list(z.zongs).flatMap((s) => list(s.zcenes).map((c) => ({
    artist: z.name, song: s.name, file: { format: KINDS.zcene.format, version: 1, zcene: copy(c) } }))));
}

const hm = (s) => {
  const m = /^(\d{1,2}):(\d{2})$/.exec(String(s || ''));
  return m ? Number(m[1]) * 60 + Number(m[2]) : null;
};
const hmText = (n) => `${Math.floor(n / 60) % 24}:${String(n % 60).padStart(2, '0')}`;

/**
 * A show put together (D145): the venue `show` with artists (.zinger files) added to its line-up,
 * each after the last, and scenes (.zcene files, `{file, a, s}`) added to song `s` of artist `a`.
 * Fixture types an artist brings are saved in the show, the way the console takes in a .zinger.
 */
export function compose(show, { zingers = [], zcenes = [] } = {}) {
  const out = copy(show);
  out.types = obj(out.types) ? out.types : {};
  const f = (out.festival ||= { name: out.name || 'Untitled', trans: [], zingers: [] });
  f.trans = list(f.trans);
  f.zingers = list(f.zingers);
  let nextId = Math.max(0, ...f.trans.map((m) => Number(m.id) || 0)) + 1;
  const typeKey = (def) => {
    const same = Object.entries(out.types).find(([, t]) => t.n === def.n && t.maker === def.maker && t.mode === def.mode);
    if (same) return same[0];
    const n = Object.keys(out.types).length + 1, key = `ofl${n}`;
    out.types[key] = { ...def, base: 1301 + 100 * (n - 1) };
    return key;
  };
  for (const file of zingers) {
    const z = copy(file.zinger);
    z.fixtures = list(z.fixtures).map(({ def, id: _id, ...x }) => (obj(def) && typeof def.n === 'string' && /^ofl\d+$/.test(x.type) ? { ...x, type: typeKey(def) } : x));
    const ids = new Map();
    for (const m of list(file.trans)) {
      ids.set(m.id, nextId);
      f.trans.push({ ...copy(m), id: nextId++ });
    }
    z.trans = ids.get(z.trans) ?? null;
    const names = new Set(f.zingers.map((x) => x.name));
    for (let k = 2, base = z.name || 'Artist'; names.has(z.name); k++) z.name = `${base} ${k}`;
    const last = Math.max(-1, ...f.zingers.map((x) => hm(x.slot) ?? -1));
    if (hm(z.slot) == null || hm(z.slot) <= last) z.slot = last < 0 ? '20:00' : hmText(last + 60);
    f.zingers.push(z);
  }
  for (const { file, a, s } of zcenes) {
    const song = f.zingers[a]?.zongs?.[s];
    if (song) (song.zcenes ||= []).push(copy(file.zcene));
  }
  return out;
}

/** A safe file name for a library file: its name and extension. */
export const fileName = (name, kind) => `${clean(name, 40).replace(/[^\p{L}\p{N} _-]+/gu, '') || 'file'}.${kind}`;
