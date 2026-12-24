// Accounts for the library (D148): lighting designers sign up with a name and a password and
// publish under that name. No email, no cookies: signing in gives a token the page keeps in its own
// storage and sends as `Authorization: Bearer …`; the server keeps only a hash of each token.
// Passwords are kept as scrypt hashes with their own salt. One JSON file per account.
// With single sign-on (sso.ts) new accounts have no password: `google` is a hash of the Google account's
// number, and `hash` and `salt` are empty. An old account gets there by linking it once with its password.
import { createHash, randomBytes, scryptSync, timingSafeEqual } from 'node:crypto';
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export type User = {
  name: string; display: string; bio: string; at: string;
  salt: string; hash: string; tokens: { h: string; until: number }[]; admin?: boolean; google?: string;
};
export type Public = { name: string; display: string; bio: string; at: string; admin?: boolean };

const DAYS = 90, MAX_TOKENS = 10, MAX_USERS = 20000;
const users = new Map<string, User>();
const byToken = new Map<string, string>(); // token hash → account name
const byGoogle = new Map<string, string>(); // Google account (hash) → account name
let dir = '';

const sha = (s: string) => createHash('sha256').update(s).digest('hex');
const clean = (s: unknown, n: number) => String(s ?? '').replace(/[\u0000-\u001f\u007f<>]/g, '').replace(/\s+/g, ' ').trim().slice(0, n).trim();
const pw = (password: string, salt: string) => scryptSync(password, salt, 64).toString('hex');
const admins = () => new Set((process.env.ADMINS || '').toLowerCase().split(',').map((s) => s.trim()).filter(Boolean));

/** What anyone may see of an account. */
export const pub = (u: User): Public => ({ name: u.name, display: u.display, bio: u.bio, at: u.at, ...(u.admin || admins().has(u.name) ? { admin: true } : {}) });
export const isAdmin = (u: User | null) => !!u && (u.admin || admins().has(u.name));

/** Reads the accounts in `at`/users (made when missing). */
export function openAccounts(at: string) {
  dir = join(at, 'users');
  users.clear();
  byToken.clear();
  byGoogle.clear();
  mkdirSync(dir, { recursive: true });
  for (const f of readdirSync(dir).filter((x) => x.endsWith('.json'))) {
    try {
      const u = JSON.parse(readFileSync(join(dir, f), 'utf8')) as User;
      if (u.name + '.json' !== f) continue;
      users.set(u.name, u);
      if (u.google) byGoogle.set(u.google, u.name);
      for (const x of u.tokens) byToken.set(x.h, u.name);
    } catch { /* a damaged file stays out */ }
  }
}

const save = (u: User) => writeFileSync(join(dir, u.name + '.json'), JSON.stringify(u));

function token(u: User): string {
  const t = randomBytes(24).toString('hex');
  const now = Date.now();
  const keep = [...u.tokens.filter((x) => x.until > now), { h: sha(t), until: now + DAYS * 86_400_000 }].slice(-MAX_TOKENS);
  for (const x of u.tokens) if (!keep.includes(x)) byToken.delete(x.h);
  for (const x of keep) byToken.set(x.h, u.name);
  u.tokens = keep;
  save(u);
  return t;
}

/** A name for an account: 3 to 24 lower-case letters, digits, - or _. */
export const nameOk = (n: string) => /^[a-z0-9][a-z0-9_-]{2,23}$/.test(n);

export function signUp(b: Record<string, unknown>): { user: Public; token: string } | { error: string } {
  const name = String(b.name ?? '').trim().toLowerCase(), password = String(b.password ?? '');
  if (!nameOk(name)) return { error: 'A name of 3 to 24 letters, digits, - or _.' };
  if (password.length < 8 || password.length > 200) return { error: 'A password of at least 8 characters.' };
  if (users.has(name) || name === 'zcenery') return { error: 'That name is taken: pick another.' };
  if (users.size >= MAX_USERS) return { error: 'No new accounts for now: try again later.' };
  const salt = randomBytes(16).toString('hex');
  const u: User = { name, display: clean(b.display, 40) || name, bio: clean(b.bio, 200), at: new Date().toISOString(), salt, hash: pw(password, salt), tokens: [] };
  users.set(name, u);
  return { user: pub(u), token: token(u) };
}

/** The account when name and password match (compared in constant time). Never one without a password. */
function check(name: string, password: string): User | null {
  const u = users.get(String(name ?? '').trim().toLowerCase());
  const want = Buffer.from(u?.hash || '0'.repeat(128), 'hex');
  const got = Buffer.from(pw(String(password ?? ''), u?.salt || 'none'), 'hex');
  return timingSafeEqual(want, got) && u?.hash ? u : null;
}

/** Signs in the account that belongs to a Google account (its hash from sso.ts), if there is one. */
export function enter(google: string): { user: Public; token: string } | null {
  const u = users.get(byGoogle.get(google) || '');
  return u ? { user: pub(u), token: token(u) } : null;
}

/** A new account for a Google account: no password. */
export function joinWith(google: string, b: Record<string, unknown>): { user: Public; token: string } | { error: string } {
  const name = String(b.name ?? '').trim().toLowerCase();
  if (byGoogle.has(google)) return { error: 'This Google account already has an account here.' };
  if (!nameOk(name)) return { error: 'A name of 3 to 24 letters, digits, - or _.' };
  // An admin's name is never free, also not when that account is closed: it would make the newcomer an admin.
  if (users.has(name) || name === 'zcenery' || admins().has(name)) return { error: 'That name is taken: pick another.' };
  if (users.size >= MAX_USERS) return { error: 'No new accounts for now: try again later.' };
  const u: User = { name, display: clean(b.display, 40) || name, bio: '', at: new Date().toISOString(), salt: '', hash: '', tokens: [], google };
  users.set(name, u);
  byGoogle.set(google, name);
  return { user: pub(u), token: token(u) };
}

/** Moves an account with a password over to a Google account: from then on the password is gone. */
export function link(google: string, name: unknown, password: unknown): { user: Public; token: string } | { error: string } {
  if (byGoogle.has(google)) return { error: 'This Google account already has an account here.' };
  const u = check(String(name ?? ''), String(password ?? ''));
  if (!u) return { error: 'That name and password do not match.' };
  if (u.google) byGoogle.delete(u.google);
  Object.assign(u, { google, salt: '', hash: '' });
  byGoogle.set(google, u.name);
  return { user: pub(u), token: token(u) };
}

/** A sign-in token for an account that is already known (Studio, by way of the page). */
export const tokenFor = (u: User) => ({ user: pub(u), token: token(u) });

export function signIn(b: Record<string, unknown>): { user: Public; token: string } | { error: string } {
  const u = check(String(b.name ?? ''), String(b.password ?? ''));
  return u ? { user: pub(u), token: token(u) } : { error: 'That name and password do not match.' };
}

/** The account a request's `Authorization: Bearer` token belongs to. */
export function who(auth: string | undefined): User | null {
  const t = /^Bearer ([a-f0-9]{48})$/.exec(auth || '')?.[1];
  if (!t) return null;
  const h = sha(t), u = users.get(byToken.get(h) || '');
  return u && u.tokens.some((x) => x.h === h && x.until > Date.now()) ? u : null;
}

export function signOut(u: User, auth: string | undefined) {
  const h = sha((auth || '').replace(/^Bearer /, ''));
  u.tokens = u.tokens.filter((x) => x.h !== h);
  byToken.delete(h);
  save(u);
}

export function edit(u: User, b: Record<string, unknown>): Public {
  if (b.display !== undefined) u.display = clean(b.display, 40) || u.name;
  if (b.bio !== undefined) u.bio = clean(b.bio, 200);
  save(u);
  return pub(u);
}

const FRESH = 15 * 60_000;
/** For what can't be undone, a browser left signed in is not enough. An account with a password types it
 *  again; one with Google signed in less than 15 minutes ago. Says what is missing, or '' when it is fine. */
export function unsure(u: User, auth: string | undefined, password: unknown): string {
  if (u.hash) return check(u.name, String(password ?? '')) ? '' : 'That is not your password.';
  const h = sha((auth || '').replace(/^Bearer /, '')), t = u.tokens.find((x) => x.h === h);
  return t && t.until - DAYS * 86_400_000 > Date.now() - FRESH ? '' : 'To be sure it is you: sign out, sign in with Google again, and do this within 15 minutes.';
}

/** Deletes an account (also for an admin, admin.ts). */
export function drop(u: User) {
  users.delete(u.name);
  if (u.google) byGoogle.delete(u.google);
  for (const x of u.tokens) byToken.delete(x.h);
  rmSync(join(dir, u.name + '.json'), { force: true });
}

/** Signs an account out on every device. */
export function signOutAll(u: User) {
  for (const x of u.tokens) byToken.delete(x.h);
  u.tokens = [];
  save(u);
}

/** Every account, for the admin screen (admin.ts, which leaves out the hashes). */
export const all = () => [...users.values()];
/** When an account last signed in, as far as its open sign-ins tell. */
export const lastSignIn = (u: User) => (u.tokens.length ? new Date(Math.max(...u.tokens.map((t) => t.until)) - DAYS * 86_400_000).toISOString() : null);

export const user = (name: string) => users.get(name.toLowerCase()) || null;
