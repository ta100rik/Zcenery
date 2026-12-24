// Single sign-on: people sign in with their Google account, so this site needs no password of theirs.
// It is on when GOOGLE_CLIENT_ID and GOOGLE_CLIENT_SECRET are set (infra/sso-secret.sh); without them
// accounts work with a name and a password (accounts.ts). Once it is on, a password signs nobody in any
// more: it is only asked once, to move an account from before over to a Google account.
//
// The way through, all without cookies:
//   1. The page makes a random secret, keeps it in its own tab and opens /api/sign-in/google?c=<SHA-256 of it>.
//   2. We send the browser on to Google. Google sends it back to /api/sign-in/google/back with a code.
//   3. We trade that code with Google for the number of the Google account, and send the browser back to
//      the page with a ticket (#sso=…).
//   4. The page trades ticket + secret for a sign-in token (POST /api/sign-in). Someone else's ticket is
//      no use without the secret, so nobody can be signed in to an account that isn't theirs.
// Studio works the same way from step 3: the page gives it a ticket for the account signed in there.
//
// Of what Google sends we use only the account's number, and keep only a hash of it. Google also sends the
// email address (it doesn't allow asking for less): we never read, store or log it.
import { createHash, randomBytes, timingSafeEqual } from 'node:crypto';

/** What a ticket stands for: a Google account, or an account here that said yes to Studio. */
export type Holder = { google: string } | { account: string };

const PAGES: Record<string, string> = { library: '/library.html', admin: '/admin.html' };
const WAIT = 10 * 60_000, MAX_OPEN = 5000;
const site = () => (process.env.SITE_URL || 'https://zcenery.nl').replace(/\/$/, '');
const back = () => `${site()}/api/sign-in/google/back`;
const random = () => randomBytes(32).toString('base64url');
const sha = (s: string, as: 'hex' | 'base64url' = 'hex') => createHash('sha256').update(s).digest(as);

export const googleOn = () => !!(process.env.GOOGLE_CLIENT_ID && process.env.GOOGLE_CLIENT_SECRET);
/** The page's `c`: a SHA-256 in hex. */
export const challengeOk = (c: unknown): c is string => typeof c === 'string' && /^[a-f0-9]{64}$/.test(c);

/** Things that wait a short while in memory. At the most MAX_OPEN: the oldest goes first. */
function waiting<T>() {
  const m = new Map<string, T & { until: number }>();
  return {
    put(v: T): string {
      const k = random();
      m.set(k, { ...v, until: Date.now() + WAIT });
      while (m.size > MAX_OPEN) m.delete(m.keys().next().value as string);
      return k;
    },
    get(k: string): T | null {
      const v = m.get(k);
      if (v && v.until < Date.now()) m.delete(k);
      return v && v.until >= Date.now() ? v : null;
    },
    drop: (k: string) => m.delete(k),
  };
}
const starts = waiting<{ c: string; page: string; nonce: string; pkce: string }>();
const tickets = waiting<{ c: string; holder: Holder }>();

/** Google's addresses; tests put their own here. */
let google = { sign: 'https://accounts.google.com/o/oauth2/v2/auth', token: 'https://oauth2.googleapis.com/token' };
export function useGoogle(x: typeof google) { google = x; }

/** Step 2: the address at Google to send the browser to. */
export function toGoogle(c: string, page: string): string {
  const s = { c, page: PAGES[page] || PAGES.library, nonce: random(), pkce: random() };
  const q = new URLSearchParams({ client_id: process.env.GOOGLE_CLIENT_ID || '', redirect_uri: back(), response_type: 'code', scope: 'openid email',
    state: starts.put(s), nonce: s.nonce, code_challenge: sha(s.pkce, 'base64url'), code_challenge_method: 'S256', prompt: 'select_account' });
  return `${google.sign}?${q}`;
}

/** Step 3: the browser is back from Google. Gives the address of our page to send it to. */
export async function fromGoogle(q: URLSearchParams): Promise<string> {
  const state = q.get('state') || '', s = starts.get(state);
  if (!s) return `${PAGES.library}#sso-error=late`;
  starts.drop(state); // one use
  const code = q.get('code');
  if (!code) return `${s.page}#sso-error=stopped`;
  try {
    return `${s.page}#sso=${tickets.put({ c: s.c, holder: { google: await numberOf(code, s.pkce, s.nonce) } })}`;
  } catch (e) {
    console.log('google sign-in:', e instanceof Error ? e.message : e);
    return `${s.page}#sso-error=failed`;
  }
}

/** Trades the code for the Google account's number, hashed. The answer comes straight from Google over HTTPS,
 *  so its signature needs no check (Google's own advice); who it is for and how old it is do. */
async function numberOf(code: string, pkce: string, nonce: string): Promise<string> {
  const r = await fetch(google.token, { method: 'POST', signal: AbortSignal.timeout(10_000), body: new URLSearchParams({ code, grant_type: 'authorization_code', redirect_uri: back(),
    client_id: process.env.GOOGLE_CLIENT_ID || '', client_secret: process.env.GOOGLE_CLIENT_SECRET || '', code_verifier: pkce }) });
  if (!r.ok) throw new Error(`Google answered ${r.status}`);
  const token = String((await r.json() as { id_token?: string }).id_token || '');
  const t = JSON.parse(Buffer.from(token.split('.')[1] || '', 'base64url').toString('utf8') || '{}');
  if (!['https://accounts.google.com', 'accounts.google.com'].includes(t.iss)) throw new Error('not from Google');
  if (t.aud !== process.env.GOOGLE_CLIENT_ID) throw new Error('meant for another site');
  if (t.nonce !== nonce) throw new Error('belongs to another sign-in');
  if (!(t.exp * 1000 > Date.now())) throw new Error('too old');
  if (typeof t.sub !== 'string' || !t.sub) throw new Error('no account number');
  return sha(`google:${t.sub}`);
}

/** A ticket for Studio, for the account that is signed in on the page. */
export const studioTicket = (c: string, account: string) => tickets.put({ c, holder: { account } });

/** Step 4: who a ticket stands for, when the secret fits it. It stays good until `used` or 10 minutes old,
 *  because someone new still has to pick a name. */
export function holder(ticket: unknown, secret: unknown): Holder | null {
  const t = tickets.get(String(ticket ?? ''));
  return t && timingSafeEqual(Buffer.from(t.c, 'hex'), Buffer.from(sha(String(secret ?? '')), 'hex')) ? t.holder : null;
}
export const used = (ticket: unknown) => { tickets.drop(String(ticket ?? '')); };
