// The library page (D145, D148, D153; read-only since D187: sharing and editing are in Studio): find and download shows, artists and scenes,
// designer pages (?by=<name>) with their files and the files they starred, stars like GitHub (D150),
// report a file; a file's team (its owners) edits it and says who else looks after it (D153). Talks to the website's own server (apps/server/, /api/library
// and /api/account); without it the page says so. Signed in, the token is kept in this browser's own
// storage (no cookies) and sent with each request.
import { aboutText, ICON, KINDS } from './library-core.mjs';
import { forStudio, fromGoogle, GOOGLE, googleOn, studioDone, toGoogle } from './signin.mjs';

const $ = (s) => document.querySelector(s);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const URLQ = new URLSearchParams(location.search);
const BY = (URLQ.get('by') || '').toLowerCase(), ONE = URLQ.get('id') || '', FORKS = URLQ.get('forks') || '';
const S = { kind: '', q: '', sort: 'new', hidden: false, tab: 'files', items: [], all: [], me: null, stars: new Set() };
const store = {
  get: () => { try { return localStorage.getItem('zc-token') || ''; } catch { return ''; } },
  set: (t) => { try { t ? localStorage.setItem('zc-token', t) : localStorage.removeItem('zc-token'); } catch { /* private window */ } },
};

/** A call to the server, signed in when there is a token. Gives the JSON, or throws its error. */
async function api(path, o = {}) {
  const t = store.get(), body = o.json ? JSON.stringify(o.json) : o.body;
  const r = await fetch(`api/${path}`, { method: o.method || (body ? 'POST' : 'GET'), body,
    headers: { ...(t ? { Authorization: `Bearer ${t}` } : {}), ...(o.json ? { 'Content-Type': 'application/json' } : {}) } });
  const a = await r.json().catch(() => ({}));
  if (!r.ok) throw Object.assign(new Error(a.error || 'That did not work.'), { status: r.status });
  return a;
}

async function load() {
  const p = new URLSearchParams({ q: S.q, kind: S.kind, sort: S.sort, ...(S.tab === 'stars' ? { starred: BY } : { by: BY }) });
  if (S.hidden) p.set('hidden', '');
  if (ONE) p.set('id', ONE);
  if (FORKS) p.set('forks', FORKS);
  try {
    S.items = (await api(`library?${p}`)).items;
  } catch (e) {
    if (e.status && e.status !== 404) return;
    $('#grid').innerHTML = '<p class="off">The library lives on the Zcenery website\'s own server. Run it with <code>make site</code> (see apps/server/README.md) to browse here.</p>';
    $('#count').textContent = '';
    return;
  }
  if (!S.all.length && !S.q && !S.kind && !S.hidden) S.all = S.items;
  $('#share').hidden = false;
  render();
}

/** The team that looks after a file (D153): owners can change it, admins can take it out. */
const owns = (m) => !!S.me && !m.seed && (m.owners || [m.owner]).includes(S.me.name);
const mine = (m) => owns(m) || (!!S.me?.admin && !m.seed);
const teamOf = (m) => (m.owners || [m.owner]).map((o, i) => `<a href="?by=${encodeURIComponent(o)}"><b>${esc((m.team || [m.by])[i] || o)}</b></a>`).join(', ');

function render() {
  const n = (k) => S.all.filter((m) => !k || m.kind === k).length;
  $('#kinds').innerHTML = [['', 'All'], ...Object.entries(KINDS).map(([k, v]) => [k, v.many])]
    .map(([k, t]) => `<button data-kind="${k}" aria-pressed="${S.kind === k && !S.hidden}"><span class="${k ? 'k-' + k : ''}">${ICON[k || 'all']}</span>${t} <small>${n(k)}</small></button>`).join('')
    + (S.me?.admin ? `<button data-hidden aria-pressed="${S.hidden}"><span class="k-zinger">${ICON.flag}</span>Reported</button>` : '');
  $('#count').textContent = S.items.length ? '' : S.hidden ? 'Nothing reported.' : BY && !S.q ? (S.tab === 'stars' ? 'No stars yet.' : 'Nothing shared yet.') : 'Nothing found: try fewer words.';
  $('#grid').innerHTML = S.items.map((m) => `<article class="card${m.hidden ? ' hid' : ''}" data-id="${esc(m.id)}">
    <div class="top"><span class="ico k-${m.kind}" title="${KINDS[m.kind].n}">${ICON[m.kind]}</span>
      <div style="min-width:0"><h3 title="${esc(m.name)}">${esc(m.name)}</h3><div class="by">by ${teamOf(m)} · .${m.kind}${m.version > 1 ? ` · <span title="Updated ${esc((m.updated || '').slice(0, 10))}">v${m.version}</span>` : ''}</div></div></div>
    <div class="what">${esc(aboutText(m.info))}</div>
    ${m.fork ? `<div class="by">${ICON.fork} built on <a href="?id=${encodeURIComponent(m.fork.id)}"><b>${esc(m.fork.name)}</b></a> by ${esc(m.fork.by)}</div>` : ''}
    ${m.version > 1 && m.changes ? `<p class="note"><b>v${m.version}:</b> ${esc(m.changes)}</p>` : ''}
    ${m.hidden ? `<p class="note bad">${hiddenText(m)}</p>` : ''}
    ${m.note ? `<p class="note">${esc(m.note)}</p>` : ''}
    <div class="tags">${m.tags.map((t) => `<button data-tag="${esc(t)}">#${esc(t)}</button>`).join('')}</div>
    <div class="foot"><button class="star" data-do="star" aria-pressed="${S.stars.has(m.id)}" title="${S.stars.has(m.id) ? 'Starred' : 'Star'}" aria-label="Star ${esc(m.name)}">${ICON.star}<span>${m.stars}</span></button><span class="pulls" title="Downloads">${ICON.get}${m.pulls}</span>${m.forks ? `<a class="forks" href="?forks=${encodeURIComponent(m.id)}" title="Built on this one">${ICON.fork}${m.forks}</a>` : ''}<span class="gap"></span>
      ${m.hidden && S.me?.admin ? `<button class="act" data-do="restore" title="Show again" aria-label="Show ${esc(m.name)} again">${ICON.show}</button>` : ''}
      ${owns(m) ? `<button class="act" data-do="team" title="Team" aria-label="Team of ${esc(m.name)}">${ICON.team}</button>` : ''}
      ${mine(m) ? `<button class="act" data-do="remove" title="Take out" aria-label="Take ${esc(m.name)} out">${ICON.bin}</button>` : ''}
      ${!m.seed && !owns(m) ? `<button class="act" data-do="report" title="Report" aria-label="Report ${esc(m.name)}">${ICON.flag}</button>` : ''}
      <a class="act" href="api/library/${encodeURIComponent(m.id)}?download" title="Download" aria-label="Download ${esc(m.name)}" download>${ICON.get}</a></div>
  </article>`).join('');
  news();
}

/** What's new on a designer page: their files with a newer version, newest first, with what changed. */
function news() {
  const el = $('#news');
  if (!el) return;
  const n = BY && S.tab === 'files' && !S.q ? S.all.filter((m) => m.version > 1).sort((a, b) => (b.updated || '').localeCompare(a.updated || '')).slice(0, 5) : [];
  el.hidden = !n.length;
  $('#news-l').innerHTML = n.map((m) => `<li><span class="k-${m.kind}">${ICON[m.kind]}</span><a href="?id=${encodeURIComponent(m.id)}"><b>${esc(m.name)}</b></a> v${m.version}<small>${esc((m.updated || '').slice(0, 10))}</small>${m.changes ? `<span>${esc(m.changes)}</span>` : ''}</li>`).join('');
}

/** The signed-in part of the page: the header chip and the designer's own page. */
function account() {
  const me = S.me;
  $('#who').innerHTML = me
    ? `${me.admin ? '<a class="chip" href="admin.html">Admin</a>' : ''}<a class="chip" href="?by=${encodeURIComponent(me.name)}" title="My files">${ICON.user}<span>${esc(me.display)}</span></a><button class="chip" id="out" title="Sign out" aria-label="Sign out">${ICON.out}</button>`
    : `<button class="chip" data-sign="in">${ICON.user}<span>Sign in</span></button>`;
  $('#own').hidden = !(me && me.name === BY);
  $('#p-passl').hidden = !!me && !me.password; // an account with Google has none
  $('#p-move').hidden = !(google && me?.password);
  S.stars = new Set(me?.stars || []);
}

async function profile() {
  if (!BY) return;
  $('#intro').hidden = true;
  $('#designer').hidden = false;
  try {
    const u = await api(`account/${encodeURIComponent(BY)}`);
    document.title = `${u.display} · Zcenery library`;
    $('#d-name').textContent = u.display;
    $('#d-user').textContent = `@${u.name}${u.got ? ` · ★ ${u.got}` : ''}`;
    $('#d-user').title = 'Stars on their files';
    $('#t-files').textContent = u.files;
    $('#t-stars').textContent = u.starred;
    $('#d-bio').textContent = u.bio;
    $('#p-display').value = u.display;
    $('#p-bio').value = u.bio;
  } catch {
    $('#d-name').textContent = BY === 'zcenery' ? 'Zcenery' : 'No such designer';
    $('#d-user').textContent = BY === 'zcenery' ? 'The example shows of the console' : '';
  }
}

async function whoAmI() {
  if (store.get()) {
    try { S.me = await api('account'); } catch (e) { if (e.status === 401) store.set(''); }
  }
  account();
}

let wait;
$('#q').addEventListener('input', (e) => { S.q = e.target.value; clearTimeout(wait); wait = setTimeout(load, 200); });
$('#sort').addEventListener('change', (e) => { S.sort = e.target.value; load(); });
$('#tabs').addEventListener('click', (e) => {
  const b = e.target.closest('[data-tab]');
  if (!b) return;
  S.tab = b.dataset.tab;
  for (const t of document.querySelectorAll('#tabs [data-tab]')) t.setAttribute('aria-pressed', String(t === b));
  S.all = [];
  load();
});
$('#kinds').addEventListener('click', (e) => {
  const b = e.target.closest('[data-kind],[data-hidden]');
  if (!b) return;
  S.hidden = b.hasAttribute('data-hidden') && !S.hidden;
  if (!S.hidden) S.kind = b.dataset.kind ?? '';
  load();
});
$('#grid').addEventListener('click', async (e) => {
  const t = e.target.closest('[data-tag]');
  if (t) { S.q = t.dataset.tag; $('#q').value = S.q; load(); }
  if (e.target.closest('a[download]')) setTimeout(load, 800);
  const b = e.target.closest('[data-do]');
  if (!b) return;
  const id = b.closest('[data-id]').dataset.id, act = b.dataset.do;
  if (!S.me) return openSign('in', act === 'star' ? 'Sign in to star a file.' : 'Sign in to report a file.');
  const m = S.items.find((x) => x.id === id);
  if (act === 'team') return openTeam(m);
  if (act === 'star') {
    try {
      const r = await api(`library/${encodeURIComponent(id)}/star`, { method: 'POST' });
      r.starred ? S.stars.add(id) : S.stars.delete(id);
      b.setAttribute('aria-pressed', String(r.starred));
      b.title = r.starred ? 'Starred' : 'Star';
      b.querySelector('span').textContent = r.stars;
      if (BY === S.me.name) $('#t-stars').textContent = S.stars.size;
    } catch (err) { alert(err.message); }
    return;
  }
  if (act === 'remove' && !confirm('Take this file out of the library?')) return;
  if (act === 'report' && !confirm('Report this file? It is hidden when a few people report it, until someone looks.')) return;
  try {
    if (act === 'remove') await api(`library/${encodeURIComponent(id)}`, { method: 'DELETE' });
    else await api(`library/${encodeURIComponent(id)}/${act}`, { method: 'POST' });
    b.replaceWith(Object.assign(document.createElement('span'), { className: 'done', textContent: { report: 'Reported', remove: 'Taken out', restore: 'Shown' }[act] }));
    S.all = [];
    if (act !== 'report') setTimeout(load, 900);
  } catch (err) {
    alert(err.message);
  }
});

// Signing in. With Google on (signin.mjs) one dialog has three faces: `in` the Google button and nothing else,
// `up` a name for someone new, `link` an account from before moves over to Google, with its password, once.
// With Google off (a site without a client ID): `in` and `up`, both with a password.
const dlg = $('#sign');
let google = false, back = null; // is Google on; what came back from Google and still needs a name
const FACES = {
  in: { title: 'Sign in', go: 'Sign in', swap: 'New here? Join', to: 'up' },
  up: { title: 'Join the library', go: 'Join', swap: 'Have an account? Sign in', to: 'in' },
  link: { title: 'Move my account to Google', go: 'Move it', swap: 'I am new here', to: 'up', lead: 'Type your name and old password one last time. After this you sign in with Google only, and the password is gone.' },
};
const GOOGLE_FACES = {
  in: { ...FACES.in, lead: 'New here? The same button makes your account. We only keep a scrambled number for it, not your email address.' },
  up: { ...FACES.up, title: 'Pick your name', swap: 'I had an account already', to: 'link', lead: 'Google knows you, we don\'t yet. This name is public: it shows on your files.' },
};
function openSign(mode, why = '') {
  const f = (google && GOOGLE_FACES[mode]) || FACES[mode], button = google && mode === 'in', password = !google || mode === 'link';
  dlg.dataset.mode = mode;
  $('#g-title').textContent = f.title;
  $('#g-lead').textContent = f.lead || '';
  $('#g-lead').hidden = !f.lead;
  $('#g-google').hidden = !button;
  $('#g-fields').hidden = $('#g-go').hidden = $('#g-swap').hidden = button;
  $('#g-passl').hidden = !password;
  $('#g-name').required = !button;
  $('#g-pass').required = !button && password;
  $('#g-go').textContent = f.go;
  $('#g-swap').textContent = f.swap;
  $('#g-pass').autocomplete = mode === 'up' ? 'new-password' : 'current-password';
  for (const el of dlg.querySelectorAll('.join')) el.hidden = mode !== 'up';
  $('#g-msg').textContent = why;
  $('#g-msg').className = 'msg';
  if (!dlg.open) dlg.showModal();
  $(button ? '#g-google' : '#g-name').focus();
}
async function signedIn(token) {
  store.set(token);
  $('#g-pass').value = '';
  back = null;
  if (dlg.open) dlg.close();
  await whoAmI();
  S.all = [];
  load();
  askStudio();
}
document.addEventListener('click', (e) => { const b = e.target.closest('[data-sign]'); if (b) openSign(b.dataset.sign); });
$('#g-google').innerHTML = `${GOOGLE}<span>Continue with Google</span>`;
$('#g-google').addEventListener('click', () => toGoogle('library'));
$('#g-swap').addEventListener('click', () => openSign(((google && GOOGLE_FACES[dlg.dataset.mode]) || FACES[dlg.dataset.mode]).to));
$('#g-close').addEventListener('click', () => dlg.close());
$('#g-form').addEventListener('submit', async (e) => {
  e.preventDefault();
  const mode = dlg.dataset.mode, up = mode === 'up';
  const bad = (t) => { $('#g-msg').textContent = t; $('#g-msg').className = 'msg bad'; };
  if (up && !$('#g-ok').checked) return bad('Tick that you read how the library keeps your account.');
  const typed = { name: $('#g-name').value, password: $('#g-pass').value, display: $('#g-display').value };
  try {
    const a = google ? await api('sign-in', { json: { ...back, ...typed, link: mode === 'link' } })
      : await api(`account/${up ? 'signup' : 'login'}`, { json: typed });
    await signedIn(a.token);
  } catch (err) {
    bad(err.message);
  }
});
/** Back from Google: signed in, or first a name (or the old account to move over). */
async function cameBack() {
  const b = fromGoogle();
  if (!b) return false;
  if (b.error) return openSign('in', b.error), true;
  back = b;
  try {
    const a = await api('sign-in', { json: b });
    if (a.token) await signedIn(a.token);
    else {
      if (S.me?.password) $('#g-name').value = S.me.name;
      openSign(S.me?.password ? 'link' : 'up');
    }
  } catch (err) { openSign('in', err.message); }
  return true;
}

// Studio opened this page to sign in: ask, then hand it a ticket at its own address on this computer.
const std = $('#st');
function askStudio() {
  if (!forStudio()) return;
  if (!S.me) return openSign('in', 'Sign in here, then Studio is signed in too.');
  $('#s-name').textContent = `@${S.me.name}`;
  if (!std.open) std.showModal();
}
$('#s-yes').addEventListener('click', async () => {
  const s = forStudio();
  if (!s) return std.close();
  try {
    const { ticket } = await api('sign-in/studio', { json: { c: s.c } });
    studioDone();
    location.href = `http://127.0.0.1:${s.port}/?ticket=${ticket}`;
  } catch (err) { note('#s-msg', err.message, true); }
});
$('#s-no').addEventListener('click', () => { studioDone(); std.close(); });
if (location.hash === '#studio-done') { // Studio sent the browser back here
  history.replaceState(null, '', location.pathname);
  std.replaceChildren(Object.assign(document.createElement('h2'), { textContent: 'Studio is signed in' }), Object.assign(document.createElement('p'), { textContent: 'You can close this page and go back to Zcenery Studio.' }));
  std.showModal();
}
$('#who').addEventListener('click', async (e) => {
  if (!e.target.closest('#out')) return;
  await api('account/logout', { method: 'POST' }).catch(() => {});
  store.set('');
  S.me = null;
  account();
  render();
});

// The designer's own page: name and a few words about them, or close the account.
$('#p-go').addEventListener('click', async () => {
  try {
    S.me = { ...S.me, ...await api('account', { method: 'PATCH', json: { display: $('#p-display').value, bio: $('#p-bio').value } }) };
    account();
    await profile();
    S.all = [];
    load();
    $('#p-msg').textContent = 'Saved.';
  } catch (err) { $('#p-msg').textContent = err.message; }
});
$('#p-close').addEventListener('click', async () => {
  if (!confirm('Close your account and take all your files out of the library?')) return;
  try {
    await api('account', { method: 'DELETE', json: { password: $('#p-pass').value } });
    store.set('');
    location.href = 'library.html';
  } catch (err) { $('#p-msg').textContent = err.message; }
});

const tm = $('#tm');
const note = (id, t, bad = false) => { $(id).textContent = t; $(id).className = 'msg' + (bad ? ' bad' : ''); };

// Its team: a venue's own people, or the artist's lighting technicians. Add someone by their account name.
function openTeam(m) {
  tm.dataset.id = m.id;
  $('#t-title').textContent = m.name;
  drawTeam(m.owners || [m.owner], m.team || [m.by]);
  $('#t-add').value = '';
  note('#t-msg', '');
  tm.showModal();
}
function drawTeam(owners, team) {
  $('#t-list').innerHTML = owners.map((o, i) => `<li>${ICON.user}<a href="?by=${encodeURIComponent(o)}"><b>${esc(team[i] || o)}</b></a><small>@${esc(o)}</small>
    <button class="act" data-off="${esc(o)}" title="${o === S.me?.name ? 'Leave' : 'Take off'}" aria-label="${o === S.me?.name ? 'Leave the team' : `Take ${esc(o)} off`}">${o === S.me?.name ? ICON.out : ICON.bin}</button></li>`).join('');
}
async function changeTeam(change) {
  try {
    const r = await api(`library/${encodeURIComponent(tm.dataset.id)}/team`, { json: change });
    drawTeam(r.owners, r.team);
    $('#t-add').value = '';
    note('#t-msg', 'Saved.');
    S.all = [];
    load();
    if (!r.owners.includes(S.me.name)) setTimeout(() => tm.close(), 700);
  } catch (err) { note('#t-msg', err.message, true); }
}
$('#t-close').addEventListener('click', () => tm.close());
$('#t-form').addEventListener('submit', (e) => { e.preventDefault(); if ($('#t-add').value.trim()) changeTeam({ add: $('#t-add').value.trim() }); });
$('#t-list').addEventListener('click', (e) => {
  const b = e.target.closest('[data-off]');
  if (b && (b.dataset.off !== S.me?.name || confirm('Leave this file? Only the others can change it then.'))) changeTeam({ remove: b.dataset.off });
});

// One file (?id=) or the files built on one (?forks=): say so, with the way back.
if (ONE || FORKS) {
  $('#scope').hidden = false;
  $('#scope-t').textContent = ONE ? 'One file' : 'Built on this file';
  $('#all-get').hidden = !FORKS;
  if (FORKS) api(`library?id=${encodeURIComponent(FORKS)}`).then((r) => { if (r.items[0]) $('#scope-t').textContent = `Built on ${r.items[0].name}`; }).catch(() => {});
}
$('#all-get').addEventListener('click', () => {
  S.items.forEach((m, i) => setTimeout(() => {
    const a = Object.assign(document.createElement('a'), { href: `api/library/${encodeURIComponent(m.id)}?download`, download: '' });
    a.click();
  }, i * 400));
});
$('#year').textContent = String(new Date().getFullYear());
$('#p-google').addEventListener('click', () => toGoogle('library'));
googleOn().then((on) => { google = on; }).then(whoAmI).then(async () => {
  profile();
  load();
  if (!await cameBack()) askStudio();
});
/** Why a hidden card is hidden: still waiting, or what the server's check found (moderate.ts). */
function hiddenText(m) {
  const v = m.moderation;
  if (!v) return 'Hidden: reported, waiting for a look.';
  if (v.decision === 'unsure') return `Hidden: reported, a person will look. ${esc(v.reason)}`;
  return `Hidden: it seems to break the library rules. ${esc(v.reason)} Disagree? Ask us to look again at <a href="mailto:info@zcenery.nl">info@zcenery.nl</a>.`;
}

