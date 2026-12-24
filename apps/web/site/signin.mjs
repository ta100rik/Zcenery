// Signing in with Google, for the library page and the admin screen. The server does the talking with
// Google (apps/server/src/sso.ts); this page only opens it and trades the ticket that comes back. No code
// of Google's runs here, and there are no cookies: the secret waits in this tab's own storage.
const KEY = 'zc-sso', STUDIO = 'zc-studio';
const tab = {
  get: (k) => { try { return sessionStorage.getItem(k) || ''; } catch { return ''; } },
  set: (k, v) => { try { v ? sessionStorage.setItem(k, v) : sessionStorage.removeItem(k); } catch { /* private window */ } },
};
const hex = (b) => [...new Uint8Array(b)].map((x) => x.toString(16).padStart(2, '0')).join('');
const WHY = { late: 'That took too long: try again.', stopped: 'Signing in was stopped.', failed: 'Google did not answer as it should: try again.' };

/** Is "Continue with Google" on? If not, accounts use a name and a password. No answer (the site is just
 *  restarting) counts as on: a password form would be a dead end on the live site. */
export const googleOn = () => fetch('api/sign-in').then((r) => r.json()).then((a) => a.google !== false).catch(() => true);

/** Off to Google. `to`: the page to come back to, library or admin. */
export async function toGoogle(to) {
  const secret = hex(crypto.getRandomValues(new Uint8Array(32)));
  tab.set(KEY, secret);
  location.href = `api/sign-in/google?to=${to}&c=${hex(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(secret)))}`;
}

/** Back from Google? Gives { ticket, secret }, { error }, or null, and cleans the address. */
export function fromGoogle() {
  const q = new URLSearchParams(location.hash.slice(1)), ticket = q.get('sso'), error = q.get('sso-error');
  if (!ticket && !error) return null;
  history.replaceState(null, '', location.pathname + location.search);
  const secret = tab.get(KEY);
  tab.set(KEY, '');
  return error ? { error: WHY[error] || WHY.failed } : { ticket, secret };
}

/** Studio opened this page to sign in (?studio=<port>&c=<its challenge>): remembered while the visitor is at
 *  Google. Gives { port, c }, or null. */
export function forStudio() {
  const q = new URLSearchParams(location.search);
  if (q.has('studio')) {
    tab.set(STUDIO, `${q.get('studio')} ${q.get('c')}`);
    history.replaceState(null, '', location.pathname);
  }
  const [port, c] = tab.get(STUDIO).split(' ');
  return /^\d{4,5}$/.test(port) && +port < 65536 && /^[a-f0-9]{64}$/.test(c || '') ? { port, c } : null;
}
export const studioDone = () => tab.set(STUDIO, '');

/** Google's own mark, as its rules ask: https://developers.google.com/identity/branding-guidelines */
export const GOOGLE = '<svg viewBox="0 0 48 48" width="20" height="20" aria-hidden="true"><path fill="#EA4335" d="M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z"/><path fill="#4285F4" d="M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z"/><path fill="#FBBC05" d="M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z"/><path fill="#34A853" d="M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z"/></svg>';
