// Orders from the configurator and the parts store (Zyad, 21 Dec 2026). OFF unless ORDERS=on: then every
// /api/order and /api/mollie address answers 404, as if it did not exist (the live site keeps it off while we test).
// The price is always worked out here from the configuration (console.js, the same code the page uses): an
// amount sent by the browser is never trusted. Orders are JSON files in ORDERS_DIR (default <LIBRARY_DIR>/orders,
// so the nightly library backup has them). Payments go through Mollie (MOLLIE_KEY; a test_ key while testing):
// half now (Dutch law, BW 7:26: a consumer can be asked to prepay at most half), the rest before shipping, or all
// at once if the buyer wants. When a payment is paid, info@ and the buyer get a mail (mail.ts).
import { createRequire } from 'node:module';
import { randomBytes, timingSafeEqual } from 'node:crypto';
import { mkdirSync, readdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { send } from './mail.ts';

/* eslint-disable @typescript-eslint/no-explicit-any */
const ZC: any = createRequire(import.meta.url)('../../web/site/console.js');

export type Kind = 'built' | 'diy' | 'parts';
export type Ship = 'NL' | 'BE' | 'pickup';
export interface Customer { name: string; email: string; phone: string; street: string; postcode: string; city: string; country: 'NL' | 'BE' }
export interface Payment { id: string; amount: number; status: string; at: string }
export interface Order {
  id: string; token: string; at: string; lang: 'en' | 'nl'; kind: Kind; config: string; summary: string; prints: boolean;
  lines: string; ship: Ship; pay: 'deposit' | 'all'; customer: Customer; note: string;
  price: { total: number; deposit: number; excl: number; vat: number; rows: [string, number][] };
  payments: Payment[]; mailed: string[];
}

export const ordersOn = () => process.env.ORDERS === 'on';
let dir = '';
/** Opens the orders folder (made when missing). */
export function openOrders(at: string) { dir = at; mkdirSync(dir, { recursive: true }); }

const ID = /^ZC-\d{8}-[A-Z0-9]{6}$/;
const file = (id: string) => join(dir, id + '.json');
export function load(id: string): Order | null {
  if (!ID.test(id)) return null;
  try { return JSON.parse(readFileSync(file(id), 'utf8')) as Order; } catch { return null; }
}
/** Every order, newest first, for the admin screen (admin.ts). */
export const all = (): Order[] => readdirSync(dir).filter((f) => f.endsWith('.json')).map((f) => load(f.slice(0, -5)))
  .filter((o): o is Order => !!o).sort((a, b) => b.at.localeCompare(a.at));
function save(o: Order) {
  const tmp = file(o.id) + '.tmp';
  writeFileSync(tmp, JSON.stringify(o, null, 2), { mode: 0o600 });
  renameSync(tmp, file(o.id));
}
const sameToken = (a: string, b: string) => a.length === b.length && timingSafeEqual(Buffer.from(a), Buffer.from(b));
export const paid = (o: Order) => Math.round(o.payments.filter((p) => p.status === 'paid').reduce((a, p) => a + p.amount, 0) * 100) / 100;
export const due = (o: Order) => Math.max(0, Math.round((o.price.total - paid(o)) * 100) / 100);
export const status = (o: Order) => (paid(o) >= o.price.total ? 'paid' : paid(o) > 0 ? 'deposit-paid' : 'waiting');

/* ---------- checking what the buyer sent ---------- */
const clean = (v: unknown, max: number) => (typeof v === 'string' ? v.replace(/[\u0000-\u001f\u007f]/g, ' ').trim().replace(/\s+/g, ' ') : '').slice(0, max);
const POSTCODE = { NL: /^[1-9][0-9]{3} ?[A-Z]{2}$/i, BE: /^[1-9][0-9]{3}$/ };
const EMAIL = /^[^\s@<>()",;]+@[^\s@<>()",;]+\.[a-z]{2,}$/i;

/** The order the body asks for, priced here, or what is wrong with it. */
export function check(b: Record<string, unknown>): { order: Draft } | { error: string } {
  if (clean(b.website, 100)) return { error: 'That did not work.' };   // the hidden field only robots fill in
  const kind = b.kind as Kind;
  if (!['built', 'diy', 'parts'].includes(kind)) return { error: 'Pick what to order.' };
  const ship = b.ship as Ship, pay = b.pay === 'all' ? 'all' : 'deposit', lang = b.lang === 'nl' ? 'nl' : 'en';
  if (!['NL', 'BE', 'pickup'].includes(ship)) return { error: 'Pick shipping to the Netherlands or Belgium, or pickup.' };
  const c = b.customer && typeof b.customer === 'object' ? (b.customer as Record<string, unknown>) : {};
  const customer: Customer = {
    name: clean(c.name, 80), email: clean(c.email, 120).toLowerCase(), phone: clean(c.phone, 24), street: clean(c.street, 120),
    postcode: clean(c.postcode, 10).toUpperCase(), city: clean(c.city, 60), country: c.country === 'BE' ? 'BE' : c.country === 'NL' ? 'NL' : ('' as 'NL'),
  };
  if (!customer.country) return { error: 'We deliver only in the Netherlands and Belgium.' };
  if (ship !== 'pickup' && ship !== customer.country) return { error: 'Shipping and the country of the address differ.' };
  if (customer.name.length < 2) return { error: 'Add your name.' };
  if (!EMAIL.test(customer.email)) return { error: 'Check your email address.' };
  if (customer.phone && !/^\+?[0-9 ()-]{6,20}$/.test(customer.phone)) return { error: 'Check your phone number, or leave it empty.' };
  if (customer.street.length < 3 || !/\d/.test(customer.street)) return { error: 'Add your street and house number.' };
  if (!POSTCODE[customer.country].test(customer.postcode)) return { error: 'Check the postcode.' };
  if (customer.city.length < 2) return { error: 'Add your town.' };
  if (b.terms !== true) return { error: 'Agree to the terms of sale first.' };
  let P: any, config = '', summary = '', lines = '';
  const prints = kind === 'diy' && b.prints === true;
  if (kind === 'parts') {
    const L = ZC.parseLines(clean(b.lines, 400));
    P = ZC.storePrice(L, { ship });
    if (!P) return { error: 'Add at least one part.' };
    lines = ZC.lineString(L);
    summary = P.items.map((x: any) => x.q + ' × ' + x.name).join(' · ');
  } else {
    const cfg = ZC.fromQuery(clean(b.config, 300));
    if (!cfg || !cfg.n) return { error: 'Configure a console with at least one fader module first.' };
    config = ZC.toQuery(cfg);
    summary = ZC.summary(cfg);
    P = ZC.price(cfg, { route: kind === 'diy' ? 'diy' : 'built', prints, ship });
  }
  const rows: [string, number][] = [];
  const add = (n: string, v: number) => { if (v) rows.push([n, Math.round(v * 100) / 100]); };
  if (kind === 'parts') for (const x of P.items) add(x.q + ' × ' + x.name, x.eur / (1 + ZC.VAT));
  else add('Parts', P.parts);
  add('Printed parts', P.prints);
  add('Work', P.work);
  add('Box and fees', P.box);
  add('Margin', P.margin);
  add('Shipping', P.ship);
  return { order: { lang, kind, config, summary, prints, lines, ship, pay, customer, note: clean(b.note, 500),
    price: { total: P.total, deposit: P.deposit, excl: Math.round(P.excl * 100) / 100, vat: Math.round(P.vat * 100) / 100, rows } } };
}

/** A new order, saved. The id is on the mails; the token lets the buyer's own browser see its state. */
export type Draft = Omit<Order, 'id' | 'token' | 'at' | 'payments' | 'mailed'>;
export function create(draft: Draft, now = new Date()): Order {
  const day = now.toISOString().slice(0, 10).replace(/-/g, '');
  const ABC = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
  const id = 'ZC-' + day + '-' + Array.from(randomBytes(6), (x) => ABC[x % ABC.length]).join('');
  const order: Order = { ...draft, id, token: randomBytes(16).toString('hex'), at: now.toISOString(), payments: [], mailed: [] };
  save(order);
  return order;
}

/** What the buyer's browser may see of its own order (with the right token). */
export function view(id: string, token: string) {
  const o = load(id);
  if (!o || !token || !sameToken(o.token, token)) return null;
  return { id: o.id, at: o.at, kind: o.kind, summary: o.summary, ship: o.ship, total: o.price.total, rows: o.price.rows,
    vat: o.price.vat, paid: paid(o), due: due(o), status: status(o), mollie: !!process.env.MOLLIE_KEY };
}

/* ---------- Mollie ---------- */
const MOLLIE = () => process.env.MOLLIE_API || 'https://api.mollie.com/v2';
const SITE = () => (process.env.SITE_URL || 'http://127.0.0.1:8080').replace(/\/$/, '');
async function mollie(path: string, body?: unknown): Promise<any> {
  const r = await fetch(MOLLIE() + path, {
    method: body ? 'POST' : 'GET',
    headers: { Authorization: 'Bearer ' + process.env.MOLLIE_KEY, ...(body ? { 'Content-Type': 'application/json' } : {}) },
    body: body ? JSON.stringify(body) : undefined, signal: AbortSignal.timeout(15_000),
  });
  if (r.status === 404 && !body) return null;   // not a payment of ours
  if (!r.ok) throw new Error('Mollie answered ' + r.status);
  return r.json();
}

/** A Mollie payment for the next part of the order: half now (or all, if asked), later the rest. */
export async function startPayment(o: Order): Promise<string | null> {
  if (!process.env.MOLLIE_KEY) return null;
  const left = due(o);
  if (left <= 0) return null;
  const amount = paid(o) === 0 && o.pay === 'deposit' ? Math.min(o.price.deposit, left) : left;
  const site = SITE();
  const p = await mollie('/payments', {
    amount: { currency: 'EUR', value: amount.toFixed(2) },
    description: `Zcenery ${o.id}` + (amount < left ? ' (deposit)' : ''),
    redirectUrl: `${site}/order.html?id=${o.id}&t=${o.token}`,
    // Mollie must be able to reach it: only on a real https address, not on a test computer
    ...(site.startsWith('https://') ? { webhookUrl: `${site}/api/mollie/webhook` } : {}),
    locale: o.lang === 'nl' ? 'nl_NL' : 'en_US', metadata: { order: o.id },
  });
  o.payments.push({ id: String(p.id), amount, status: String(p.status || 'open'), at: new Date().toISOString() });
  save(o);
  return p?._links?.checkout?.href || null;
}

/** Mollie says a payment changed: ask Mollie what it is now (the call itself proves nothing). */
export async function webhook(paymentId: string): Promise<void> {
  if (!/^tr_[A-Za-z0-9]{4,32}$/.test(paymentId) || !process.env.MOLLIE_KEY) return;
  const p = await mollie('/payments/' + paymentId);
  const o = load(String(p?.metadata?.order || ''));
  const mine = o?.payments.find((x) => x.id === paymentId);
  if (!o || !mine) return;
  mine.status = String(p.status);
  save(o);
  // a mail that fails (no SMTP account yet) is logged; the payment itself is already saved
  if (mine.status === 'paid') await tell(o, paymentId).catch((e) => console.log('order mail:', e instanceof Error ? e.message : e));
}

/** Re-reads a payment that is still open (when the buyer comes back before the webhook). */
export async function refresh(o: Order) {
  for (const p of o.payments.filter((x) => x.status === 'open' || x.status === 'pending')) await webhook(p.id).catch(() => {});
}

/* ---------- mail ---------- */
const eur = (v: number) => '€ ' + v.toFixed(2);
const KIND = { en: { built: 'Ready-to-play console', diy: 'DIY parts kit', parts: 'Parts from the store' }, nl: { built: 'Speelklare tafel', diy: 'Doe-het-zelf-onderdelenpakket', parts: 'Onderdelen uit de winkel' } };
const WHEN = { built: '4 to 6 weeks', diy: '3 to 4 weeks', parts: '2 to 4 weeks' }, WHEN_NL = { built: '4 tot 6 weken', diy: '3 tot 4 weken', parts: '2 tot 4 weken' };

/** One mail to us and one to the buyer for each paid payment (each only once). */
async function tell(o: Order, paymentId: string) {
  if (o.mailed.includes(paymentId)) return;
  const c = o.customer, nl = o.lang === 'nl', all = due(o) === 0;
  const rows = o.price.rows.map(([n, v]) => `  ${n}: ${eur(v)}`).join('\n');
  const sums = `${rows}\n  ${nl ? 'Btw' : 'VAT'} 21 %: ${eur(o.price.vat)}\n  ${nl ? 'Totaal' : 'Total'}: ${eur(o.price.total)}\n  ${nl ? 'Betaald' : 'Paid'}: ${eur(paid(o))}\n  ${nl ? 'Nog te betalen' : 'Still to pay'}: ${eur(due(o))}`;
  await send({ to: process.env.ORDERS_TO || 'info@zcenery.nl', replyTo: c.email, subject: `Order ${o.id}: ${all ? 'paid in full' : 'deposit paid'} (${KIND.en[o.kind]})`,
    text: `${KIND.en[o.kind]}${o.prints ? ' with printed parts' : ''}\n${o.summary}\n${o.config ? `${SITE()}/configurator.html?${o.config}\n` : ''}\n${sums}\n\n` +
      `${c.name}\n${c.street}\n${c.postcode} ${c.city}\n${c.country}\n${c.email}${c.phone ? '\n' + c.phone : ''}\nShipping: ${o.ship}${o.note ? '\nNote: ' + o.note : ''}\n` });
  const text = nl
    ? `Hoi ${c.name},\n\nBedankt voor je bestelling ${o.id}: ${KIND.nl[o.kind]}${o.prints ? ' met geprinte onderdelen' : ''}.\n${o.summary}\n\n${sums}\n\n` +
      (all ? 'Alles is betaald.' : 'Je aanbetaling is binnen. Het restbedrag betaal je voordat we verzenden; je krijgt daar een mail over.') +
      `\nVerwachte levertijd: ${WHEN_NL[o.kind]}. We kopen de onderdelen per batch in.\n\nJe mag 14 dagen na ontvangst zonder reden herroepen: ${SITE()}/nl/legal/terms.html#herroepen\n` +
      'Vragen? Antwoord op deze mail.\n\nZcenery (Bites & Bytes)\n'
    : `Hi ${c.name},\n\nThanks for your order ${o.id}: ${KIND.en[o.kind]}${o.prints ? ' with printed parts' : ''}.\n${o.summary}\n\n${sums}\n\n` +
      (all ? 'Everything is paid.' : 'Your deposit is in. You pay the rest before we ship; we will mail you about it.') +
      `\nExpected delivery: ${WHEN[o.kind]}. We buy the parts in batches.\n\nYou may withdraw within 14 days of receiving it, without a reason: ${SITE()}/legal/terms.html#withdrawal\n` +
      'Questions? Reply to this mail.\n\nZcenery (Bites & Bytes)\n';
  await send({ to: c.email, replyTo: process.env.ORDERS_TO || 'info@zcenery.nl', subject: (nl ? 'Je Zcenery-bestelling ' : 'Your Zcenery order ') + o.id, text });
  o.mailed.push(paymentId);
  save(o);
}
/** Without Mollie (a test without a key) we still hear about the order. */
export async function tellUnpaid(o: Order) {
  await send({ to: process.env.ORDERS_TO || 'info@zcenery.nl', subject: `Order ${o.id}: made without payment (no Mollie key) (${KIND.en[o.kind]})`,
    text: `${o.summary}\nTotal ${eur(o.price.total)}\n${o.customer.name}, ${o.customer.email}\n` });
}
