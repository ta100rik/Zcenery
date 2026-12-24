// The mails this server sends: orders (orders.ts) and hidden library files (moderate.ts).
// They go over SMTP with SMTP_USER and SMTP_PASS (infra/mail-secret.sh). Without those two nothing
// is sent: the subject is only written in the log.
import nodemailer from 'nodemailer';

export type Mail = { to: string; subject: string; text: string; replyTo?: string };
let mailer: ((m: Mail) => Promise<void>) | null = null;
/** For tests: catch the mails instead of sending them. */
export function useMailer(f: typeof mailer) { mailer = f; }

/** For the admin screen: is mail set up, when did the last one go out, and what went wrong with it.
 * `failed` is empty again after a mail that worked. */
const last = { sent: '', failed: '' };
export const mailState = () => ({ on: !!(process.env.SMTP_USER && process.env.SMTP_PASS), ...last });

export async function send(m: Mail) {
  if (mailer) return mailer(m);
  if (!process.env.SMTP_USER || !process.env.SMTP_PASS) return console.log('no SMTP account: mail not sent:', m.subject);
  const t = nodemailer.createTransport({ host: process.env.SMTP_HOST || 'smtp.migadu.com', port: 465, secure: true,
    auth: { user: process.env.SMTP_USER, pass: process.env.SMTP_PASS } });
  try {
    await t.sendMail({ from: `Zcenery <${process.env.SMTP_USER}>`, ...m });
    Object.assign(last, { sent: new Date().toISOString(), failed: '' });
  } catch (e) {
    // Only the kind of error: the full text of a refused mail can hold the address it was for.
    last.failed = String((e as { code?: string })?.code || 'unknown error');
    throw e;
  }
}
