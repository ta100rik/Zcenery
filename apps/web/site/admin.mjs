// The admin screen: look up files, accounts and orders, and see how the site is doing. All of it comes
// from /api/admin (apps/server/src/admin.ts), which answers only admins; this page holds nothing by
// itself. What people typed is only ever put on the page as text (h below), never as HTML.
import { aboutText, KINDS } from './library-core.mjs';
import { fromGoogle, GOOGLE, googleOn, toGoogle } from './signin.mjs';

const $ = (s) => document.querySelector(s);
const main = $('#main');
const TABS = { overview: 'Overview', files: 'Files', accounts: 'Accounts', orders: 'Orders', visitors: 'Visitors', activity: 'Activity', server: 'Server' };
const store = {
  get: () => { try { return localStorage.getItem('zc-token') || ''; } catch { return ''; } },
  set: (t) => { try { t ? localStorage.setItem('zc-token', t) : localStorage.removeItem('zc-token'); } catch { /* private window */ } },
};

/** An element: h('a', { href, onclick }, 'text', child …). Text is always text. */
function h(tag, props = {}, ...kids) {
  const e = tag.startsWith('svg:') ? document.createElementNS('http://www.w3.org/2000/svg', tag.slice(4)) : document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else e.setAttribute(k, v === true ? '' : v);
  }
  e.append(...kids.flat(9).filter((x) => x !== null && x !== undefined && x !== false).map((x) => (x instanceof Node ? x : String(x))));
  return e;
}

async function api(path, json) {
  const t = store.get();
  const r = await fetch(`api/${path}`, { method: json ? 'POST' : 'GET', body: json && JSON.stringify(json),
    headers: { ...(t ? { Authorization: `Bearer ${t}` } : {}), ...(json ? { 'Content-Type': 'application/json' } : {}) } });
  const a = await r.json().catch(() => ({}));
  if (!r.ok) throw Object.assign(new Error(a.error || 'That did not work.'), { status: r.status });
  return a;
}

/* ---------- words and numbers ---------- */
const num = (n) => Number(n || 0).toLocaleString('en');
const plural = (n, one, many = one + 's') => `${num(n)} ${n === 1 ? one : many}`;
const bytes = (n) => { let i = 0; while (n >= 1000 && i < 4) { n /= 1000; i++; } return `${n < 10 && i ? n.toFixed(1) : Math.round(n)} ${['B', 'kB', 'MB', 'GB', 'TB'][i]}`; };
const long = (s) => (s >= 172800 ? plural(Math.floor(s / 86400), 'day') : s >= 7200 ? `${Math.floor(s / 3600)} hours` : plural(Math.max(1, Math.floor(s / 60)), 'minute'));
const euro = (n) => `€ ${Number(n).toFixed(2)}`;
const dayName = (d) => new Date(d + 'T12:00:00Z').toLocaleDateString('en-GB', { day: 'numeric', month: 'short' });
/** A moment: "5 min ago" today, else the day; the full time on hover. */
function when(at) {
  if (!at) return '–';
  const d = new Date(at), s = (Date.now() - d) / 1000;
  const t = s < 60 ? 'just now' : s < 3600 ? `${Math.floor(s / 60)} min ago` : s < 86400 ? `${Math.floor(s / 3600)} h ago`
    : d.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', ...(d.getFullYear() === new Date().getFullYear() ? {} : { year: 'numeric' }) });
  return h('time', { datetime: at, title: d.toLocaleString('en-GB') }, t);
}
const link = (to, ...t) => h('a', { href: `#${to}` }, ...t);
const fileLink = (id, name) => link(`file/${encodeURIComponent(id)}`, name);
const accountLink = (n) => link(`account/${encodeURIComponent(n)}`, `@${n}`);
const box = (title, ...kids) => h('section', { class: 'box' }, title && h('h2', {}, title), ...kids);
const tile = (label, value, sub, to) => h(to ? 'a' : 'div', { class: 'fig', href: to && `#${to}` }, h('span', {}, label), h('b', {}, value), sub && h('small', {}, sub));
const facts = (rows) => h('dl', { class: 'facts' }, rows.filter(Boolean).map(([k, ...v]) => [h('dt', {}, k), h('dd', {}, ...v)]));
const none = (t) => h('p', { class: 'mute' }, t);

/* ---------- tables: click a heading to sort ---------- */
/** cols: [heading, cell(row), sortBy(row)?, 'n' …]. */
function table(cols, rows, empty = 'Nothing here.') {
  if (!rows.length) return none(empty);
  const body = h('tbody');
  const fill = (rs) => body.replaceChildren(...rs.map((r) => h('tr', {}, cols.map(([, cell, , c]) => h('td', { class: c }, cell(r))))));
  let by = -1, up = false;
  const heads = cols.map(([t, , key, c], i) => h('th', { class: c, scope: 'col' }, key ? h('button', { type: 'button', onclick: () => {
    up = by === i ? !up : false; by = i;
    const v = (r) => key(r) ?? '';
    fill([...rows].sort((a, b) => (typeof v(a) === 'number' && typeof v(b) === 'number' ? v(a) - v(b) : String(v(a)).localeCompare(String(v(b)))) * (up ? 1 : -1)));
    heads.forEach((x, k) => (k === i ? x.setAttribute('aria-sort', up ? 'ascending' : 'descending') : x.removeAttribute('aria-sort')));
  } }, t) : t));
  fill(rows);
  return h('div', { class: 'scroll' }, h('table', {}, h('thead', {}, h('tr', {}, heads)), body));
}

/** Saves rows as a .csv for Excel. A cell that starts like a formula gets a ' so Excel leaves it alone. */
function saveCsv(name, head, rows) {
  const cell = (v) => { const s = String(v ?? ''); return `"${(typeof v !== 'number' && /^[=+\-@\t\r]/.test(s) ? `'${s}` : s).replace(/"/g, '""')}"`; };
  const url = URL.createObjectURL(new Blob(['\ufeff' + [head, ...rows].map((r) => r.map(cell).join(';')).join('\r\n')], { type: 'text/csv' }));
  h('a', { href: url, download: name }).click();
  setTimeout(() => URL.revokeObjectURL(url), 5000);
}
const csvButton = (...a) => h('button', { class: 'btn btn-ghost small', type: 'button', onclick: () => saveCsv(...a) }, 'Save as .csv');

/* ---------- charts: columns, one measure each ---------- */
const tip = $('#tip');
function showTip(e, label, value) {
  tip.replaceChildren(h('b', {}, value), label);
  tip.hidden = false;
  const b = e.currentTarget.getBoundingClientRect(), w = tip.offsetWidth;
  tip.style.left = `${Math.max(8, Math.min(innerWidth - w - 8, b.left + b.width / 2 - w / 2))}px`;
  tip.style.top = `${Math.max(8, b.top - tip.offsetHeight - 6)}px`;
}
const hideTip = () => { tip.hidden = true; };
const step = (max) => { const p = 10 ** Math.floor(Math.log10(max)); return [1, 2, 5, 10].map((k) => k * p).find((s) => s >= max); };

function chart(title, sum, sumText, points) {
  const W = 480, H = 150, L = 34, B = 20, T = 8, top = step(Math.max(2, ...points.map((p) => p.v))), slot = (W - L) / points.length, w = Math.min(24, Math.max(1.5, slot - 2));
  const y = (v) => T + (H - B - T) * (1 - v / top), every = Math.ceil(points.length / 6);
  const g = (top % 2 ? [0, top] : [0, top / 2, top]).map((v) => [h('svg:line', { x1: L, x2: W, y1: y(v), y2: y(v) }), h('svg:text', { x: L - 6, y: y(v) + 4, 'text-anchor': 'end' }, num(v))]);
  const bars = points.map((p, i) => {
    const x = L + slot * i + (slot - w) / 2, tall = H - B - y(p.v), r = Math.min(4, w / 2, tall);
    const on = (e) => showTip(e, p.label, num(p.v));
    return h('svg:g', { tabindex: '0', role: 'img', 'aria-label': `${p.label}: ${num(p.v)}`, onpointerenter: on, onpointerdown: on, onfocus: on, onpointerleave: hideTip, onblur: hideTip },
      h('svg:rect', { class: 'hit', x: L + slot * i, y: T, width: slot, height: H - B - T }),
      p.v > 0 && h('svg:path', { class: 'bar', d: `M${x} ${H - B}v${-(tall - r)}q0 ${-r} ${r} ${-r}h${w - 2 * r}q${r} 0 ${r} ${r}v${tall - r}z` }),
      (points.length - 1 - i) % every === 0 && h('svg:text', { x: Math.min(W - 16, L + slot * (i + 0.5)), y: H - 4, 'text-anchor': 'middle' }, p.short || p.label));
  });
  return h('section', { class: 'box chart' }, h('h2', {}, title), h('p', { class: 'sum' }, h('b', { class: 'big' }, num(sum)), sumText),
    h('svg:svg', { viewBox: `0 0 ${W} ${H}`, role: 'group', 'aria-label': title }, g, bars));
}
const total = (days, k) => days.reduce((a, d) => a + d[k], 0);
const dayChart = (title, days, k) => chart(title, total(days, k), `in ${days.length} days`, days.map((d) => ({ label: dayName(d.date), v: d[k] })));
const MEASURES = [['visitors', 'Visitors'], ['views', 'Page views'], ['signUps', 'New accounts'], ['shares', 'New files'], ['downloads', 'Downloads'], ['stars', 'Star clicks']];
const dayTable = (days, ms) => h('details', {}, h('summary', {}, 'Show as a table'),
  table([['Day', (d) => dayName(d.date), (d) => d.date], ...ms.map(([k, t]) => [t, (d) => num(d[k]), (d) => d[k], 'n'])], [...days].reverse()),
  csvButton('zcenery-days.csv', ['Day', ...ms.map((m) => m[1])], days.map((d) => [d.date, ...ms.map(([k]) => d[k])])));

/* ---------- asking before doing ---------- */
/** A small dialog. `field` adds an input; resolves with its text (or true), null when cancelled. `go` runs first and may refuse. */
function ask({ title, text, field, type = 'text', need = false, yes, bad = false, go }) {
  return new Promise((ok) => {
    const input = field && h('input', { type, 'aria-label': field, placeholder: field, maxlength: 200, required: need, autocomplete: type === 'password' ? 'current-password' : 'off' });
    const msg = h('p', { class: 'bad', role: 'alert' });
    let gave = null;
    const d = h('dialog', { 'aria-label': title, onclose: () => { d.remove(); ok(gave); } }, h('form', { onsubmit: async (e) => {
      e.preventDefault();
      try { await go(input ? input.value : ''); gave = true; d.close(); } catch (err) { msg.textContent = err.message; }
    } }, h('h2', {}, title), h('p', {}, text), input, msg,
    h('div', { class: 'row' }, h('button', { type: 'button', class: 'btn btn-ghost small', onclick: () => d.close() }, 'Cancel'), h('button', { class: `btn small ${bad ? 'btn-ghost bad' : 'btn-primary'}` }, yes))));
    document.body.append(d);
    d.showModal();
  });
}
const button = (t, opts, after = draw) => h('button', { type: 'button', class: `btn btn-ghost small${opts.bad ? ' bad' : ''}`, onclick: async () => { if (!await ask(opts)) return; after(); api('admin/overview?days=7').then(badges).catch(() => {}); } }, t);

/** The buttons for one file: hide or show again, and take out. */
function fileActions(m, after) {
  if (m.seed) return none('An example file: it is part of the site and always stays.');
  const at = `library/${encodeURIComponent(m.id)}`;
  return h('div', { class: 'row' },
    m.hidden ? button('Show again', { title: 'Show it again?', text: `Everyone can find “${m.name}” again, and its reports are cleared.`, yes: 'Show again', go: () => api(`${at}/restore`, {}) })
      : button('Hide', { title: `Hide “${m.name}”?`, text: 'Only its owners and admins still see it. The owners also see your reason. You can show it again later.', field: 'Reason (optional)', yes: 'Hide', go: (reason) => api(`admin/files/${encodeURIComponent(m.id)}/hide`, { reason }) }),
    button('Take out', { title: `Take out “${m.name}”?`, text: 'The file is deleted from the library for good.', yes: 'Take out', bad: true, go: async () => {
      const r = await fetch(`api/${at}`, { method: 'DELETE', headers: { Authorization: `Bearer ${store.get()}` } });
      if (!r.ok) throw new Error((await r.json().catch(() => ({}))).error || 'That did not work.');
    } }, after),
    h('a', { class: 'btn btn-ghost small', href: `library.html?id=${encodeURIComponent(m.id)}` }, 'Open in the library'));
}

/* ---------- the views ---------- */
const state = (m) => [m.hidden ? h('span', { class: 'tag bad' }, 'Hidden') : m.reports ? h('span', { class: 'tag warn' }, 'Reported') : null, m.seed && h('span', { class: 'tag' }, 'Example')];
const FILES = [
  ['File', (m) => [fileLink(m.id, m.name), h('small', {}, `${KINDS[m.kind].n} · ${aboutText(m.info)}`), m.hits && h('small', {}, `Found: ${m.hits.join(' · ')}${m.hitCount > m.hits.length ? ` and ${m.hitCount - m.hits.length} more` : ''}`)], (m) => m.name.toLowerCase()],
  ['By', (m) => (m.seed ? 'Zcenery' : m.owners.map((o, i) => [i ? ', ' : '', accountLink(o)])), (m) => m.by.toLowerCase()],
  ['State', state, (m) => (m.hidden ? 1000 : 0) + m.reports],
  ['Reports', (m) => num(m.reports), (m) => m.reports, 'n'],
  ['Downloads', (m) => num(m.pulls), (m) => m.pulls, 'n'],
  ['Stars', (m) => num(m.stars), (m) => m.stars, 'n'],
  ['Size', (m) => bytes(m.size), (m) => m.size, 'n'],
  ['Changed', (m) => when(m.updated || m.at), (m) => m.updated || m.at],
];
const PEOPLE = [
  ['Account', (u) => [accountLink(u.name), ' ', u.admin && h('span', { class: 'tag warn' }, 'Admin'), h('small', {}, u.display)], (u) => u.name],
  ['Files', (u) => num(u.files), (u) => u.files, 'n'],
  ['Hidden', (u) => num(u.hidden), (u) => u.hidden, 'n'],
  ['Downloads', (u) => num(u.pulls), (u) => u.pulls, 'n'],
  ['Stars got', (u) => num(u.got), (u) => u.got, 'n'],
  ['Signed in on', (u) => plural(u.devices, 'device'), (u) => u.devices, 'n'],
  ['Last sign-in', (u) => when(u.signedIn), (u) => u.signedIn || ''],
  ['Joined', (u) => when(u.at), (u) => u.at],
];
const STATUS = { waiting: 'Not paid', 'deposit-paid': 'Deposit paid', paid: 'Paid' };
const ORDERS = [
  ['Order', (o) => [link(`order/${o.id}`, o.id), h('small', {}, o.summary)], (o) => o.at],
  ['Buyer', (o) => [o.customer.name, h('small', {}, `${o.customer.city}, ${o.customer.country}`)], (o) => o.customer.name],
  ['State', (o) => h('span', { class: `tag${o.status === 'waiting' ? '' : ' warn'}` }, STATUS[o.status]), (o) => o.status],
  ['Total', (o) => euro(o.price.total), (o) => o.price.total, 'n'], ['Still due', (o) => euro(o.due), (o) => o.due, 'n'], ['Made', (o) => when(o.at), (o) => o.at],
];
const feed = (items) => (items.length ? h('ul', { class: 'feed' }, items.map((a) => h('li', {}, h('span', {}, a.who && [accountLink(a.who), ' '], !a.who && a.id && 'File ', !a.who ? [a.id && fileLink(a.id, a.on), ` ${a.what}`] : [a.what, ' ', a.id ? fileLink(a.id, a.on) : a.on || '']), when(a.at)))) : none('Nothing yet.'));
const alertList = (items) => (items.length ? h('ul', { class: 'alerts' }, items.map((a) => h('li', { class: a.level }, h('a', { href: `#${a.go}` }, h('i', {}, a.level === 'bad' ? 'Act now' : 'Check'), a.text, h('span', { class: 'go' }, '›'))))) : h('p', { class: 'ok' }, 'All good: nothing needs you now.'));
function meter(label, part, text) {
  const p = Math.round(part * 100);
  return h('div', { class: `meter${p > 85 ? ' warn' : ''}` }, h('p', {}, h('span', {}, label), h('span', { class: 'mute' }, text)), h('div', { role: 'meter', 'aria-label': label, 'aria-valuenow': p, 'aria-valuemin': 0, 'aria-valuemax': 100 }, h('i', { style: `width:${Math.max(1, p)}%` })));
}
const serverBox = (s, title) => box(title, meter('Memory', s.memory / s.memoryLimit, `${bytes(s.memory)} of ${bytes(s.memoryLimit)}`), meter('Disk', 1 - s.diskFree / s.disk, `${bytes(s.diskFree)} free of ${bytes(s.disk)}`),
  facts([['Running for', long(s.up)], ['Version', s.version || 'unknown'], ['Library data', bytes(s.data)], ['Processor load', `${s.load.toFixed(2)} on ${plural(s.cpus, 'core')}`],
    ['Mail', s.mail.failed ? `last one failed (${s.mail.failed})` : s.mail.on ? ['set up, ', s.mail.sent ? ['last sent ', when(s.mail.sent)] : 'none sent since the start'] : 'not set up'], ['Ordering', s.orders ? 'on' : 'off']]));
const linkBox = (links) => box('Elsewhere', h('p', { class: 'mute' }, 'What this server can’t see itself.'), h('div', { class: 'links' }, links.map((l) => h('a', { href: l.url, target: '_blank', rel: 'noopener noreferrer' }, l.name))));
const range = (at, n) => h('div', { class: 'seg', role: 'group', 'aria-label': 'Period' }, [7, 30, 90].map((d) => h('a', { href: `#${at}/${d}`, 'aria-current': d === n && 'true' }, `${d} days`)));
const daysOf = (v) => ([7, 30, 90].includes(Number(v)) ? Number(v) : 30);

const VIEWS = {
  async overview() {
    const o = await api('admin/overview?days=30'), today = o.days.at(-1), t = o.totals;
    badges(o);
    return [alertList(o.alerts),
      h('div', { class: 'figs' }, tile('Visitors today', num(today.visitors), `${num(today.views)} page views`, 'visitors'), tile('Accounts', num(t.accounts), `${num(total(o.days, 'signUps'))} new in 30 days`, 'accounts'),
        tile('Shared files', num(t.files), `${o.kinds.zhow} venues · ${o.kinds.zinger} artists · ${o.kinds.zcene} scenes`, 'files/shared'), tile('Downloads today', num(today.downloads), `${num(t.downloads)} in all, of shared files`, 'files'),
        tile('Stars', num(t.stars), 'on all files', 'activity'), tile('Signed-in devices', num(t.devices), 'right now', 'accounts')),
      h('div', { class: 'cols' }, dayChart('Visitors per day', o.days, 'visitors'), dayChart('Downloads per day', o.days, 'downloads')),
      h('div', { class: 'cols' }, box('Latest', feed(o.activity), link('activity', 'All activity')), h('div', {}, serverBox(o.server, 'Server'), linkBox(o.links)))];
  },
  async files(show = '') {
    const kinds = [['', 'All'], ['shared', 'Shared'], ['reported', 'Reported'], ['hidden', 'Hidden'], ['examples', 'Examples']], out = h('div');
    const q = h('input', { type: 'search', class: 'grow', placeholder: 'Name, maker, note or tag', 'aria-label': 'Find files', maxlength: 200, value: kept.files || '' });
    const deep = h('input', { type: 'checkbox', style: 'min-height:20px;width:20px' });
    const load = async () => {
      kept.files = q.value;
      const r = await api(`admin/files?${new URLSearchParams({ q: q.value, show, ...(deep.checked && q.value.trim() ? { inside: '' } : {}) })}`);
      out.replaceChildren(h('div', { class: 'row' }, h('span', { class: 'mute' }, plural(r.total, 'file'), r.total > r.items.length ? `, the newest ${r.items.length} shown` : ''),
        csvButton('zcenery-files.csv', ['Id', 'Name', 'Kind', 'By', 'Reports', 'Hidden', 'Downloads', 'Stars', 'Bytes', 'Shared', 'Changed'], r.items.map((m) => [m.id, m.name, KINDS[m.kind].n, m.owners.join(' '), m.reports, m.hidden ? 'yes' : '', m.pulls, m.stars, m.size, m.at, m.updated || '']))),
      table(FILES, r.items, show === 'hidden' || show === 'reported' ? 'None. Nothing to decide on.' : 'No files found.'));
    };
    q.addEventListener('input', later(load)); deep.addEventListener('change', guard(load));
    await load();
    return [h('div', { class: 'row' }, h('div', { class: 'seg' }, kinds.map(([k, t]) => h('a', { href: `#files${k && '/' + k}`, 'aria-current': k === show && 'true' }, t))), q, h('label', { class: 'row', style: 'margin:0' }, deep, 'Also look inside the files')), out];
  },
  async file(id) {
    const m = await api(`admin/files/${encodeURIComponent(id)}`);
    return [h('p', {}, link('files', '‹ Files')), h('h1', {}, m.name), h('p', {}, state(m)), fileActions(m, () => { location.hash = 'files'; }),
      h('div', { class: 'cols' },
        box('Card', facts([['Kind', KINDS[m.kind].n], ['Holds', aboutText(m.info)], ['By', m.seed ? 'Zcenery' : m.owners.map((o, i) => [i ? ', ' : '', accountLink(o)])], ['Note', m.note || '–'], ['Tags', m.tags.join(', ') || '–'],
          ['Shared', when(m.at)], m.updated && ['Version', `${m.version}, `, when(m.updated), m.changes ? `: ${m.changes}` : ''], ['Size', bytes(m.size)], ['Downloads', num(m.pulls)], ['Id', m.id],
          m.fork && ['Built on', fileLink(m.fork.id, m.fork.name)], m.builtOnIt.length > 0 && ['Used by', m.builtOnIt.map((f, i) => [i ? ', ' : '', fileLink(f.id, f.name)])]])),
        box('Rules check', facts([['Reports', num(m.reports)], m.moderation && ['Hidden because', m.moderation.reason], ['The check says', `${m.check.decision === 'remove' ? 'Seems to break the rules. ' : ''}${m.check.reason}`]]),
          h('p', { class: 'mute', style: 'margin-top:10px' }, 'Who reported a file is never shown, also not here: our privacy policy promises that.')),
        box(`Starred by ${plural(m.starred.length, 'account')}`, m.starred.length ? h('ul', { class: 'feed' }, m.starred.slice(0, 50).map((s) => h('li', {}, accountLink(s.name), when(s.at)))) : none('No stars yet.'))),
      box('Words inside the file', m.texts.length ? h('div', { class: 'words' }, m.texts.map((t) => h('span', {}, t))) : none('None.'), m.textCount > m.texts.length && h('p', { class: 'mute' }, `The first ${m.texts.length} of ${num(m.textCount)}.`))];
  },
  async accounts() {
    const out = h('div'), q = h('input', { type: 'search', class: 'grow', placeholder: 'Account name, name on files or bio', 'aria-label': 'Find accounts', maxlength: 200, value: kept.accounts || '' });
    const load = async () => {
      kept.accounts = q.value;
      const r = await api(`admin/accounts?${new URLSearchParams({ q: q.value })}`);
      out.replaceChildren(h('p', { class: 'mute' }, plural(r.total, 'account'), r.total > r.items.length ? `, the newest ${r.items.length} shown` : ''), table(PEOPLE, r.items, 'No accounts found.'));
    };
    q.addEventListener('input', later(load));
    await load();
    return [h('div', { class: 'row' }, q), out];
  },
  async account(name) {
    const u = await api(`admin/accounts/${encodeURIComponent(name)}`), at = `admin/accounts/${encodeURIComponent(u.name)}`;
    return [h('p', {}, link('accounts', '‹ Accounts')), h('h1', {}, u.display), h('p', { class: 'mute' }, `@${u.name} `, u.admin && h('span', { class: 'tag warn' }, 'Admin')),
      h('div', { class: 'row' },
        button('Sign out everywhere', { title: `Sign @${u.name} out everywhere?`, text: 'For a lost laptop. They sign in again themselves.', yes: 'Sign out', go: () => api(`${at}/signout`, {}) }),
        !u.admin && button('Close account', { title: `Close @${u.name}?`, text: `Their account, files and stars are deleted for good. A file they share with others stays with those. ${me?.password ? 'Type your own password to go on.' : `Type ${u.name} to go on.`}`, field: me?.password ? 'Your password' : 'Name of the account', type: me?.password ? 'password' : 'text', need: true, yes: 'Close account', bad: true, go: (password) => api(`${at}/close`, { password }) }, () => { location.hash = 'accounts'; }),
        h('a', { class: 'btn btn-ghost small', href: `library.html?by=${encodeURIComponent(u.name)}` }, 'Public page')),
      h('div', { class: 'figs' }, tile('Files', num(u.files), u.hidden ? `${u.hidden} hidden` : ''), tile('Downloads', num(u.pulls)), tile('Stars got', num(u.got)), tile('Stars given', num(u.starred)), tile('Signed in on', num(u.devices), u.devices === 1 ? 'device' : 'devices')),
      box('Account', facts([['About', u.bio || '–'], ['Joined', when(u.at)], ['Last sign-in', when(u.signedIn)], ['Files with reports', num(u.reported)]])),
      box('Files', table(FILES, u.theirs, 'Nothing shared.')),
      box('Starred', u.starredFiles.length ? h('ul', { class: 'feed' }, u.starredFiles.map((f) => h('li', {}, fileLink(f.id, f.name), when(f.at)))) : none('No stars given.'))];
  },
  async orders() {
    const r = await api('admin/orders');
    return [r.on ? table(ORDERS, r.items, 'No orders yet.') : none('Ordering is off on this site.')];
  },
  async order(id) {
    const o = (await api(`admin/orders?q=${encodeURIComponent(id)}`)).items.find((x) => x.id === id);
    if (!o) return [none('No such order.')];
    const c = o.customer;
    return [h('p', {}, link('orders', '‹ Orders')), h('h1', {}, o.id), h('p', {}, h('span', { class: 'tag' }, STATUS[o.status])),
      h('div', { class: 'cols' }, box('Order', facts([['What', o.summary], ['Made', when(o.at)], ['Shipping', o.ship === 'pickup' ? 'Pickup' : o.ship], ['Note', o.note || '–'], ...o.price.rows.map(([n, v]) => [n, euro(v)]), ['VAT', euro(o.price.vat)], ['Total', euro(o.price.total)], ['Paid', euro(o.paid)], ['Still due', euro(o.due)]])),
        box('Buyer', facts([['Name', c.name], ['Address', `${c.street}, ${c.postcode} ${c.city}, ${c.country}`], ['Email', h('a', { href: `mailto:${c.email}` }, c.email)], ['Phone', c.phone || '–']]))),
      box('Payments', table([['Mollie number', (p) => p.id], ['State', (p) => p.status], ['Amount', (p) => euro(p.amount), null, 'n'], ['When', (p) => when(p.at)]], o.payments, 'No payments.'))];
  },
  async visitors(v) {
    const n = daysOf(v), [o, s] = await Promise.all([api(`admin/overview?days=${n}`), api(`stats?days=${n}`)]);
    const from = o.days[0].date, sum = (k) => { const a = {}; for (const d of s.days) if (d.date >= from) for (const [x, c] of Object.entries(d[k])) a[x] = (a[x] || 0) + c; return Object.entries(a).sort((x, y) => y[1] - x[1]).slice(0, 25); };
    const list = (rows, head, what) => table([[head, (r) => r[0]], [what, (r) => num(r[1]), null, 'n']], rows, 'Nothing yet.');
    return [h('div', { class: 'row' }, range('visitors', n)), h('div', { class: 'cols' }, MEASURES.slice(0, 5).map(([k, t]) => dayChart(t, o.days, k)), box('How we count', none('On our own server, without cookies. Someone is only recognised within one day, so a visitor who comes back tomorrow counts again. Bots are left out. Kept for 90 days.'))),
      dayTable(o.days, MEASURES), h('div', { class: 'cols' }, box('Pages', list(sum('views'), 'Page', 'Views')), box('Came from', list(sum('from'), 'Site', 'Visits')))];
  },
  async activity() { return [box('What happened', feed((await api('admin/activity')).items))]; },
  async server() {
    const s = await api('admin/server'), today = s.days.at(-1), hour = (a) => new Date(a).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
    const errors = s.hours.reduce((a, x) => a + x.errors, 0), requests = s.hours.reduce((a, x) => a + x.requests, 0);
    const SERVER = [['requests', 'Requests'], ['errors', 'Errors'], ['limited', 'Slowed down'], ['signIns', 'Sign-ins'], ['badSignIns', 'Failed sign-ins'], ['reports', 'Reports'], ['starts', 'Starts']];
    return [h('div', { class: 'figs' }, tile('Errors, last 24 hours', num(errors), errors ? 'see below' : 'none'), tile('Usual answer time', `${s.speed.half} ms`, `slow ones ${s.speed.slow} ms`), tile('Failed sign-ins today', num(today.badSignIns), `${num(today.signIns)} went well`), tile('Slowed down today', num(today.limited), 'asked too much at once'), tile('Starts today', num(today.starts), 'updates and restarts')),
      h('div', { class: 'cols' }, chart('Requests per hour', requests, 'in 24 hours, since the last start', s.hours.map((x) => ({ label: hour(x.at), v: x.requests }))), serverBox(s.server, 'Server')),
      s.faults.length > 0 && box('Errors', table([['When', (f) => when(f.at)], ['Where', (f) => f.path], ['What', (f) => f.what]], s.faults)),
      box('Per day', dayTable(s.days, SERVER)),
      h('div', { class: 'cols' }, box('What admins did', s.log.length ? h('ul', { class: 'feed' }, s.log.map((x) => h('li', {}, h('span', {}, `@${x.by} ${x.what} ${x.on}`), when(x.at)))) : none('Nothing in the last 90 days.')), linkBox(s.links)),
      box('Latest calls', h('p', { class: 'mute' }, 'Without who made them. Forgotten when the site restarts.'), table([['When', (c) => when(c.at)], ['Call', (c) => `${c.method} ${c.path}`, (c) => c.path], ['Answer', (c) => h('span', { class: c.status >= 500 ? 'bad' : '' }, c.status), (c) => c.status, 'n'], ['Time', (c) => `${c.ms} ms`, (c) => c.ms, 'n']], s.calls.slice(0, 100), 'None since the start.')),
      box('Pages people asked for that don’t exist', table([['Address', (x) => x.path], ['Times', (x) => num(x.n), (x) => x.n, 'n']], s.missing, 'None since the start.'))];
  },
  async search(q = '') {
    const r = await api(`admin/search?${new URLSearchParams({ q })}`);
    return [h('h1', {}, `“${q}”`), box('Files', table(FILES, r.files, 'No files.'), link('files', 'Look inside the files too'), null), box('Accounts', table(PEOPLE, r.accounts, 'No accounts.')), r.orders.length > 0 && box('Orders', table(ORDERS, r.orders))];
  },
};
const PARENT = { file: 'files', account: 'accounts', order: 'orders' };
const REFRESH = { overview: 30, activity: 30, server: 15 };
const kept = {};

/* ---------- moving around ---------- */
let turn = 0, timer = 0, me = null;
const route = () => { const [v, ...rest] = location.hash.slice(1).split('/'); let arg = rest.join('/'); try { arg = decodeURIComponent(arg); } catch { /* as it is */ } return Object.hasOwn(VIEWS, v) ? [v, arg] : ['overview', '']; };
const guard = (f) => () => f().catch(problem);
const later = (f) => { let t; return () => { clearTimeout(t); t = setTimeout(guard(f), 250); }; };
function problem(e) {
  if (e.status === 403 || e.status === 401) return signIn(me ? 'This account is no admin any more, or you were signed out.' : '');
  main.prepend(h('p', { class: 'bad', role: 'alert' }, e.status ? e.message : 'The server does not answer. Trying again soon.'));
}
function badges(o) {
  const hidden = o.alerts.filter((a) => a.go.startsWith('files')).length;
  tabs({ files: hidden, server: o.alerts.filter((a) => a.go === 'server').length }, o.server.orders);
}
function tabs(marks = {}, orders = tabs.orders) {
  tabs.orders = orders; tabs.marks = Object.keys(marks).length ? marks : tabs.marks || {};
  const [v] = route(), on = PARENT[v] || v;
  $('#tabs').replaceChildren(...Object.entries(TABS).filter(([k]) => k !== 'orders' || orders)
    .map(([k, t]) => h('a', { href: `#${k}`, 'aria-current': k === on && 'page' }, t, tabs.marks[k] > 0 && h('b', { title: 'Things to look at' }, tabs.marks[k]))));
}

/** Draws the view the address names. `quiet`: a refresh, which leaves the page alone until it is there. */
async function draw(quiet = false) {
  const mine = ++turn, [v, arg] = route();
  clearTimeout(timer);
  tabs();
  if (!quiet) main.classList.add('busy');
  try {
    const kids = await VIEWS[v](arg);
    if (mine !== turn) return;
    hideTip();
    const open = [...main.querySelectorAll('details')].map((d) => d.open);
    main.replaceChildren(...kids.flat().filter(Boolean));
    if (quiet) main.querySelectorAll('details').forEach((d, i) => { d.open = !!open[i]; });
    document.title = `${TABS[PARENT[v] || v] || 'Search'} · Admin · Zcenery`;
  } catch (e) {
    if (mine === turn) { if (!quiet) main.replaceChildren(); else main.querySelector('p[role=alert]')?.remove(); problem(e); }
  }
  main.classList.remove('busy');
  if (mine === turn && REFRESH[v] && me) timer = setTimeout(refresh, REFRESH[v] * 1000);
}
/** Fresh numbers, but not in a tab nobody looks at or while someone is choosing something. */
function refresh() {
  const busy = document.hidden || document.querySelector('dialog[open]') || (main.contains(document.activeElement) && document.activeElement !== main) || String(getSelection());
  if (busy) timer = setTimeout(refresh, 5000); else draw(true);
}

let google = false; // is signing in with Google on (signin.mjs)
/** The sign-in form. `back` came from Google, but no account here belongs to it yet: name and password, once. */
function signIn(why = '', back = null) {
  me = null; turn++; clearTimeout(timer);
  for (const s of ['#find', '#out', '#tabs']) $(s).hidden = true;
  main.classList.remove('busy');
  const name = h('input', { type: 'text', autocomplete: 'username', required: true, maxlength: 24, autocapitalize: 'none' }), pass = h('input', { type: 'password', autocomplete: 'current-password', required: true, maxlength: 200 }), msg = h('p', { class: 'bad', role: 'alert' }, why);
  const form = h('form', { class: 'fields', onsubmit: async (e) => {
    e.preventDefault();
    const typed = { name: name.value, password: pass.value };
    try { await enter(back ? await api('sign-in', { ...back, ...typed, link: true }) : await api('account/login', typed)); } catch (err) { msg.textContent = err.message; }
  } }, h('label', {}, 'Account name', name), h('label', {}, 'Password', pass), h('button', { class: 'btn btn-primary' }, back ? 'Use Google from now on' : 'Sign in'));
  const button = h('button', { type: 'button', class: 'google', onclick: () => toGoogle('admin') }, h('span', {}, 'Continue with Google'));
  button.insertAdjacentHTML('afterbegin', GOOGLE);
  const other = h('button', { type: 'button', class: 'btn btn-ghost', onclick: () => toGoogle('admin') }, 'Start again with Google');
  main.replaceChildren(h('div', { class: 'box sign' }, h('h1', {}, 'Admin'),
    back && h('p', { class: 'mute' }, 'Type the name and password of your admin account once more. After this it opens with this Google account, and the password is gone.'),
    msg, google && !back ? button : form, back && other));
  if (google && !back) button.focus(); else name.focus();
}
/** Signed in: on to the screen, but only for an admin. */
async function enter(a) {
  store.set(a.token);
  if (a.user.admin) return start();
  await api('account/logout', {}).catch(() => {});
  store.set('');
  signIn('This account is no admin.');
}

async function start() {
  try { me = store.get() ? await api('account') : null; } catch (e) { if (e.status !== 401) return problem(e); me = null; }
  if (!me?.admin) return signIn(me ? 'You are signed in with an account that is no admin.' : '');
  for (const s of ['#find', '#out', '#tabs']) $(s).hidden = false;
  await draw();
  if (google && me?.password) {
    const move = h('button', { type: 'button', class: 'btn btn-ghost small', onclick: () => toGoogle('admin') }, 'Use Google from now on');
    if (!$('#move')) main.before(h('p', { id: 'move', class: 'box' }, 'This admin account still opens with a password. ', move));
  } else $('#move')?.remove();
}
/** The first look: maybe back from Google. */
async function open() {
  google = await googleOn();
  const b = fromGoogle();
  if (!b) return start();
  if (b.error) return signIn(b.error);
  try {
    const a = await api('sign-in', b);
    return a.token ? enter(a) : signIn('', b);
  } catch (e) { signIn(e.message); }
}
addEventListener('hashchange', () => { if (location.hash === '#main') return main.focus(); if (me) { scrollTo(0, 0); draw(); } });
$('#find').addEventListener('submit', (e) => { e.preventDefault(); const q = $('#q').value.trim(); if (q) location.hash = `search/${encodeURIComponent(q)}`; });
$('#out').addEventListener('click', async () => { await api('account/logout', {}).catch(() => {}); store.set(''); $('#move')?.remove(); signIn(); });
open();
