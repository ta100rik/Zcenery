// The library's check of reported files (owner decision, 22 December 2026: plain code, no AI service).
// When a file has been reported often enough to be hidden, this code searches it for the things
// it can recognise: phone numbers, email addresses, web links and hateful words. It then writes on the
// card what it found:
// - "remove": a hateful word in what the sharer typed (name, note, tags, what changed);
// - "unsure": everything else, also when nothing was found.
// Either way the file stays hidden until an admin looks. Code can't tell whether a file was copied
// without permission, so it never shows a reported file again by itself: only an admin's Show again
// (restore) does. The file itself never leaves this server; info@ gets a mail at a
// file's first report and one when it is hidden, which become tickets in the helpdesk.
import { readFileSync } from 'node:fs';
import { get, settle, waiting, type Meta, type Verdict } from './library.ts';
import { send } from './mail.ts';

/** The parts of a card that the sharer typed. */
export type Card = Pick<Meta, 'name' | 'note' | 'tags' | 'changes'>;

/** Every distinct piece of text in a file (names of artists, songs, scenes, notes …), in order. */
export function textOf(file: unknown): string[] {
  const seen = new Set<string>();
  const walk = (v: unknown) => {
    if (typeof v === 'string') { const s = v.trim(); if (s) seen.add(s); }
    else if (Array.isArray(v)) v.forEach(walk);
    else if (v && typeof v === 'object') Object.values(v).forEach(walk);
  };
  walk(file);
  return [...seen];
}

// Dates look a lot like phone numbers (01-02-2026 20:00), so they are taken out before looking for those.
const DATE = /\b(?:\d{1,2}[-./]\d{1,2}[-./]\d{4}|\d{4}[-./]\d{1,2}[-./]\d{1,2})\b/g;
// +31 6 1234 5678, 0031612345678, +44 (0)20 7946 0958 …, and Dutch numbers of ten digits: 06-12345678.
const PHONE = /(?<![\w.])(?:(?:\+|00)[1-9](?:[ .()-]{0,2}\d){7,13}|0[1-9](?:[ .-]?\d){8})(?![\w])/;
// The {1,64} keeps this fast on very long texts without an @.
const EMAIL = /[\w.+-]{1,64}@[\w-]{1,63}\.[a-z]{2,}/i;
const LINK = /\b(?:https?:\/\/|www\.)[^\s/]/i;

/** The words of hate-words.txt: one word or phrase a line, # starts a comment. */
const HATE = readFileSync(new URL('./hate-words.txt', import.meta.url), 'utf8')
  .split('\n').map((l) => l.replace(/#.*/, '').trim().toLowerCase()).filter(Boolean);
// Whole words only, so a town or a surname with such letters inside it is left alone.
const HATEFUL = new RegExp(`(?<![\\p{L}\\p{N}])(?:${HATE.join('|')})(?![\\p{L}\\p{N}])`, 'u');

/** Digits and signs people use to hide a letter: h4te, h@te. */
const LETTER: Record<string, string> = { 0: 'o', 1: 'i', 3: 'e', 4: 'a', 5: 's', '@': 'a', $: 's' };
const hateful = (s: string) => {
  const plain = s.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase().replace(/\s+/g, ' ');
  return HATEFUL.test(plain) || HATEFUL.test(plain.replace(/[01345@$]/g, (c) => LETTER[c]));
};

/** What the code recognises in one text, in words for the card. Never repeats what it found. */
function found(text: string): string[] {
  return [
    hateful(text) && 'a hateful word',
    PHONE.test(text.replace(DATE, ' ')) && 'a phone number',
    EMAIL.test(text) && 'an email address',
    LINK.test(text) && 'a web link',
  ].filter((x) => typeof x === 'string');
}

/** Judges a reported file by its card and the texts inside it. */
export function judge(card: Card, texts: string[]): Verdict {
  const typed: [string, string][] = [['name', card.name], ['note', card.note], ['tags', card.tags.join(' ')], ['description of what changed', card.changes || '']];
  const finds = typed.flatMap(([where, text]) => found(text).map((what) => `${what} in the ${where}`));
  const inside = new Set(texts.flatMap(found));
  finds.push(...[...inside].map((what) => `${what} inside the file`));
  if (!finds.length) return { decision: 'unsure', reason: 'The check found nothing by itself.' };
  // Inside the file a rude word can be a song title, so there a person decides.
  return { decision: typed.some(([, text]) => hateful(text)) ? 'remove' : 'unsure', reason: `The check found ${finds.join(', ')}.` };
}

/** Mails info@ about a reported file: its name, what was found and where to look. No account names.
 * A mail that fails is only logged. */
function tell(m: Meta, v: Verdict) {
  const site = (process.env.SITE_URL || 'https://zcenery.nl').replace(/\/$/, '');
  send({ to: process.env.REPORTS_TO || 'info@zcenery.nl', subject: `Library file ${m.hidden ? 'hidden after reports' : 'reported'}: ${m.name}`,
    text: `${m.name} (.${m.kind}) ${m.hidden ? 'was reported by several people and is hidden now' : 'was reported for the first time. Everyone can still see it'}.\n${v.reason}\n\n` +
      `Sign in as admin and look at it: ${site}/library.html?id=${m.id}\n` +
      (m.hidden ? 'The eye shows it again, the bin takes it out.\n' : 'The bin takes it out. If it is fine, you need to do nothing.\n'),
  }).catch((e) => console.log('report mail:', e instanceof Error ? e.message : e));
}

/** The first report of a file: it stays visible, but an admin hears of it. Later reports send
 * nothing until the file is hidden. */
export function firstReport(id: string) {
  const f = get(id, false, { name: '', admin: true });
  if (f) tell(f.meta, judge(f.meta, textOf(f.file)));
}

/** Checks one hidden file, unless that was done already. */
export function check(id: string) {
  const f = get(id, false, { name: '', admin: true });
  if (!f || !f.meta.hidden || f.meta.moderation) return;
  const v = judge(f.meta, textOf(f.file));
  settle(id, v);
  tell(f.meta, v);
  console.log(`${new Date().toISOString()} moderation ${id} ${v.decision}`);
}

/** Checks every hidden file that has no result yet (when the server starts). */
export const checkWaiting = () => waiting().forEach(check);
