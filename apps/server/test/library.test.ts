import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { artists } from '../../../apps/web/site/library-core.mjs';
import { openAccounts } from '../src/accounts.ts';
import { openLibrary } from '../src/library.ts';
import { server } from '../src/main.ts';

const dir = mkdtempSync(join(tmpdir(), 'zc-lib-'));
after(() => rmSync(dir, { recursive: true, force: true }));
const example = JSON.parse(readFileSync(new URL('../../../data/examples/Koningsdag-2027.zhow', import.meta.url), 'utf8'));

test('The library: examples, accounts, share, find, download, report, take out', async () => {
  process.env.ADMINS = 'boss';
  openLibrary(dir);
  openAccounts(dir);
  await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok));
  const { port } = server.address() as { port: number };
  const at = (p: string, o: RequestInit = {}, token = '') =>
    fetch(`http://127.0.0.1:${port}${p}`, { ...o, headers: { ...(token ? { Authorization: `Bearer ${token}` } : {}), ...(o.headers || {}) } });
  const json = (body: unknown, method = 'POST'): RequestInit => ({ method, body: JSON.stringify(body), headers: { 'Content-Type': 'application/json' } });
  const join_ = async (name: string, extra = {}) => (await (await at('/api/account/signup', json({ name, password: 'lampen-123', ...extra }))).json()).token as string;
  const form = (text: string, fields: Record<string, string> = {}) => {
    const f = new FormData();
    f.append('file', new Blob([text], { type: 'application/json' }), 'x.zinger');
    for (const [k, v] of Object.entries(fields)) f.append(k, v);
    return f;
  };
  try {
    const all = (await (await at('/api/library')).json()).items;
    const kinds = new Set(all.map((m: { kind: string }) => m.kind));
    assert.deepEqual([...kinds].sort(), ['zcene', 'zhow', 'zinger']);
    assert.ok(all.filter((m: { kind: string }) => m.kind === 'zhow').length >= 5, 'every example show');

    // Accounts: a name and a password, no email; the password is never stored as such.
    let r = await at('/api/account/signup', json({ name: 'Lena', password: 'short' }));
    assert.equal(r.status, 400);
    assert.equal((await at('/api/account/signup', json({ name: 'zcenery', password: 'lampen-123' }))).status, 400, 'the examples\' name is taken');
    const lena = await join_('lena', { display: 'Lamp <b>Lena</b>', bio: 'Lighting designer' });
    assert.match(lena, /^[a-f0-9]{48}$/);
    assert.equal((await at('/api/account/signup', json({ name: 'LENA', password: 'lampen-123' }))).status, 400, 'names are unique');
    assert.ok(!readFileSync(join(dir, 'users', 'lena.json'), 'utf8').includes('lampen-123'));
    assert.ok(!readFileSync(join(dir, 'users', 'lena.json'), 'utf8').includes(lena), 'only token hashes');
    assert.equal((await at('/api/account/login', json({ name: 'lena', password: 'wrong-pass' }))).status, 403);
    assert.equal((await at('/api/account/login', json({ name: 'lena', password: 'lampen-123' }))).status, 200);
    assert.equal((await (await at('/api/account', {}, lena)).json()).display, 'Lamp bLena/b', 'no markup');
    assert.equal((await at('/api/account')).status, 401);

    // Sharing takes an account; the file is Lena's.
    const artist = artists(example)[1];
    artist.zinger.name = 'Testband';
    assert.equal((await at('/api/library', { method: 'POST', body: form(JSON.stringify(artist)) })).status, 401);
    r = await at('/api/library', { method: 'POST', body: form(JSON.stringify(artist), { note: 'Two songs', tags: '#pop, rock,pop', by: 'Someone else' }) }, lena);
    assert.equal(r.status, 201);
    const { meta } = await r.json();
    // Studio shares as JSON (D187); the same file again is refused like a form.
    const studioArtist = structuredClone(artist);
    studioArtist.zinger.name = 'Studioband';
    r = await at('/api/library', { ...json({ file: studioArtist, note: 'From Studio', tags: 'studio' }), headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${lena}` } });
    assert.equal(r.status, 201, 'Studio shares JSON');
    const studioMeta = (await r.json()).meta;
    assert.equal(studioMeta.name, 'Studioband');
    assert.equal((await at('/api/library', { ...json({ file: studioArtist }), headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${lena}` } })).status, 400, 'twice is refused');
    assert.equal((await at('/api/library', { ...json({ note: 'no file' }), headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${lena}` } })).status, 400);
    assert.equal((await at(`/api/library/${studioMeta.id}`, { method: 'DELETE' }, lena)).status, 200);
    assert.equal(meta.kind, 'zinger');
    assert.equal(meta.name, 'Testband');
    assert.equal(meta.by, 'Lamp bLena/b', 'by is the account, not a typed name');
    assert.equal(meta.owner, 'lena');
    assert.deepEqual(meta.tags, ['pop', 'rock']);

    r = await at('/api/library', { method: 'POST', body: form(JSON.stringify(artist)) }, lena);
    assert.equal(r.status, 400, 'the same file twice');
    r = await at('/api/library', { method: 'POST', body: form('{"format":"something-else"}') }, lena);
    assert.equal(r.status, 400);
    assert.match((await r.json()).error, /not a Zcenery/);

    const found = (await (await at('/api/library?q=testband&kind=zinger')).json()).items;
    assert.deepEqual(found.map((m: { id: string }) => m.id), [meta.id]);
    assert.deepEqual((await (await at('/api/library?by=lena')).json()).items.map((m: { id: string }) => m.id), [meta.id], 'a designer\'s page');
    assert.equal((await (await at('/api/account/lena')).json()).files, 1);
    r = await at(`/api/library/${meta.id}?download`);
    assert.match(r.headers.get('content-disposition') || '', /Testband\.zinger/);
    assert.equal((await r.json()).zinger.name, 'Testband');
    assert.equal((await (await at(`/api/library/${meta.id}`)).json()).pulls, 1, 'downloads are counted');

    // A new display name shows on the cards.
    await at('/api/account', json({ display: 'Lena Licht' }, 'PATCH'), lena);
    assert.equal((await (await at(`/api/library/${meta.id}`)).json()).by, 'Lena Licht');

    openLibrary(dir);
    openAccounts(dir);
    assert.equal((await (await at(`/api/library/${meta.id}`)).json()).name, 'Testband', 'kept on disk');
    assert.equal((await at('/api/account', {}, lena)).status, 200, 'still signed in');

    // Stars, like GitHub: once per account, a second tap takes it back; sorted by them; on disk.
    const stars = (id: string, t: string) => at(`/api/library/${id}/star`, { method: 'POST' }, t).then((r) => r.json());
    assert.equal((await at(`/api/library/${meta.id}/star`, { method: 'POST' })).status, 401);
    assert.deepEqual(await stars(meta.id, lena), { starred: true, stars: 1 });
    assert.deepEqual(await stars('ex-koningsdag-2027', lena), { starred: true, stars: 1 }, 'examples can be starred');
    assert.deepEqual((await (await at('/api/account', {}, lena)).json()).stars.sort(), [meta.id, 'ex-koningsdag-2027'].sort());
    assert.equal((await (await at('/api/library?sort=stars')).json()).items[0].stars, 1);
    assert.deepEqual((await (await at('/api/library?starred=lena')).json()).items.length, 2, 'the files a designer starred');
    assert.equal((await (await at('/api/account/lena')).json()).starred, 2);
    openLibrary(dir);
    assert.equal((await (await at(`/api/library/${meta.id}`)).json()).stars, 1, 'stars are kept');
    assert.equal((await (await at('/api/library/ex-koningsdag-2027')).json()).stars, 1, 'example stars are kept');
    assert.deepEqual(await stars('ex-koningsdag-2027', lena), { starred: false, stars: 0 }, 'a second tap takes it back');
    assert.equal((await (await at('/api/library?sort=trending')).json()).items[0].id, meta.id, 'trending: stars of the last 30 days');
    assert.equal((await (await at('/api/account/lena')).json()).got, 1, 'stars on her own files');

    // Shared again under the same name: a new version, same card, link, downloads and stars.
    artist.zinger.zongs = artist.zinger.zongs.slice(0, 1);
    r = await at('/api/library', { method: 'POST', body: form(JSON.stringify(artist), { note: 'Now one song' }) }, lena);
    assert.equal(r.status, 200);
    const v2 = await r.json();
    assert.equal(v2.updated, true);
    assert.equal(v2.meta.id, meta.id);
    assert.equal(v2.meta.version, 2);
    assert.equal(v2.meta.pulls, 1);
    assert.equal(v2.meta.stars, 1);
    assert.equal(v2.meta.note, 'Now one song');
    assert.equal((await (await at(`/api/library/${meta.id}?file`)).json()).zinger.zongs.length, 1, 'the new file');

    // A show from the library names who made it.
    const venue = (await (await at('/api/library/ex-koningsdag-2027?download')).json());
    assert.equal(venue.by, 'Zcenery');
    r = await at('/api/library', { method: 'POST', body: form(JSON.stringify({ ...venue, name: 'Lena zaal' })) }, lena);
    const mine = (await r.json()).meta;
    assert.equal((await (await at(`/api/library/${mine.id}?download`)).json()).by, 'Lena Licht', 'the name on the card, not the venue it came from');

    // Forks (D152): a show built on another designer's file links back, and the original counts them.
    assert.equal(venue.from, 'ex-koningsdag-2027', 'a downloaded show says which file it is');
    assert.deepEqual(mine.fork, { id: 'ex-koningsdag-2027', name: 'Koningsdag-2027', by: 'Zcenery' });
    assert.equal((await (await at('/api/library/ex-koningsdag-2027')).json()).forks, 1);
    assert.deepEqual((await (await at('/api/library?forks=ex-koningsdag-2027')).json()).items.map((m: { id: string }) => m.id), [mine.id]);
    assert.deepEqual((await (await at(`/api/library?id=${mine.id}`)).json()).items.length, 1, 'one card by its id');
    const own = await (await at(`/api/library/${mine.id}?download`)).json();
    assert.equal(own.from, mine.id);
    r = await at('/api/library', { method: 'POST', body: form(JSON.stringify({ ...own, saved: 'x' }), { changes: 'Two more spots' }) }, lena);
    const v = (await r.json()).meta;
    assert.equal(v.version, 2);
    assert.equal(v.changes, 'Two more spots', 'what changed, in her words');
    assert.equal(v.fork.id, 'ex-koningsdag-2027', 'her own file is no fork of itself: it keeps the original');

    // Reports: once per account, hidden at 3 until an admin looks.
    const [a, b, c, boss] = [await join_('piet'), await join_('kees'), await join_('anna'), await join_('boss')];
    assert.equal((await at(`/api/library/${meta.id}/report`, { method: 'POST' })).status, 401);
    assert.equal((await (await at(`/api/library/${meta.id}/report`, { method: 'POST' }, a)).json()).hidden, false);
    assert.equal((await (await at(`/api/library/${meta.id}/report`, { method: 'POST' }, a)).json()).hidden, false, 'once per account');
    await at(`/api/library/${meta.id}/report`, { method: 'POST' }, b);
    assert.equal((await (await at(`/api/library/${meta.id}/report`, { method: 'POST' }, c)).json()).hidden, true);
    assert.equal((await at(`/api/library/${meta.id}`)).status, 404, 'hidden for others');
    assert.equal((await at(`/api/library/${meta.id}`, {}, lena)).status, 200, 'the owner still sees it');
    assert.equal((await (await at('/api/library?hidden', {}, boss)).json()).items.length, 1, 'admins see what is hidden');
    assert.equal((await at(`/api/library/${meta.id}/restore`, { method: 'POST' }, a)).status, 403);
    assert.equal((await at(`/api/library/${meta.id}/restore`, { method: 'POST' }, boss)).status, 200);
    assert.equal((await at(`/api/library/${meta.id}`)).status, 200, 'shown again');

    // Only the owner (or an admin) takes a file out; the examples stay.
    assert.equal((await at(`/api/library/${meta.id}`, { method: 'DELETE' }, a)).status, 403);
    assert.equal((await at('/api/library/ex-koningsdag-2027', { method: 'DELETE' }, boss)).status, 403, 'examples stay');
    assert.equal((await at(`/api/library/${meta.id}`, { method: 'DELETE' }, lena)).status, 200);
    assert.equal((await at(`/api/library/${meta.id}`)).status, 404);
    assert.equal((await at('/api/library/../../etc')).status, 404);

    // A team looks after a file (D153): the venue's people, or the artist's lighting technicians.
    const teamOf = (id: string, t: string, change: object) => at(`/api/library/${id}/team`, json(change), t);
    assert.equal((await teamOf(mine.id, a, { add: 'kees' })).status, 403, 'only its owners');
    assert.equal((await teamOf(mine.id, lena, { add: 'nobody-here' })).status, 403, 'only accounts');
    assert.deepEqual(await (await teamOf(mine.id, lena, { add: 'PIET' })).json(), { owners: ['lena', 'piet'], team: ['Lena Licht', 'piet'] });
    assert.equal((await (await at(`/api/library/${mine.id}`)).json()).by, 'Lena Licht, piet');
    assert.ok((await (await at('/api/library?by=piet')).json()).items.some((m: { id: string }) => m.id === mine.id), 'on both pages');
    // Piet edits the JSON: a new version by id, even with a new name; someone else can't.
    const json1 = await (await at(`/api/library/${mine.id}?file`)).json();
    r = await at('/api/library', { method: 'POST', body: form(JSON.stringify({ ...json1, name: 'Lena zaal 2027' }), { id: mine.id, name: 'Lena zaal 2027', changes: 'New year' }) }, a);
    const ed = await r.json();
    assert.equal(r.status, 200);
    assert.equal(ed.meta.id, mine.id);
    assert.equal(ed.meta.name, 'Lena zaal 2027');
    assert.equal((await at('/api/library', { method: 'POST', body: form(JSON.stringify({ ...json1, name: 'x' }), { id: mine.id }) }, c)).status, 400);
    assert.equal((await at('/api/library', { method: 'POST', body: form(JSON.stringify(artists(example)[0]), { id: mine.id }) }, a)).status, 400, 'keeps its kind');
    assert.equal((await teamOf(mine.id, a, { remove: 'piet', add: '' })).status, 200, 'leave the team');
    await teamOf(mine.id, lena, { add: 'piet' });

    // Closing an account takes its files too.
    await at('/api/library', { method: 'POST', body: form(JSON.stringify(artists(example)[2])) }, lena);
    assert.equal((await at('/api/account', json({ password: 'nope' }, 'DELETE'), lena)).status, 403);
    await stars('ex-koningsdag-2027', lena);
    assert.equal((await at('/api/account', json({ password: 'lampen-123' }, 'DELETE'), lena)).status, 200);
    assert.equal((await (await at('/api/library/ex-koningsdag-2027')).json()).stars, 0, 'a closed account takes its stars back');
    assert.equal((await (await at('/api/library?by=lena')).json()).items.length, 0);
    const kept = await (await at(`/api/library/${mine.id}`)).json();
    assert.deepEqual([kept.owners, kept.by], [['piet'], 'piet'], 'a file with a team stays with the others');
    assert.equal((await at('/api/account', {}, lena)).status, 401);
    assert.equal((await at('/api/account/lena')).status, 404);
    await at('/api/account/logout', { method: 'POST' }, a);
    assert.equal((await at('/api/account', {}, a)).status, 401, 'signed out');
  } finally {
    server.close();
  }
});
