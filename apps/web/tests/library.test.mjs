// Tests for the library logic (D145). composed.zhow is also opened by the console's own loader
// (crates/lc-model, library_show_opens), so a show put together on the website opens on the console.
// UPDATE=1 writes it again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import * as L from '../site/library-core.mjs';

const ex = (n) => JSON.parse(readFileSync(new URL(`../../../data/examples/${n}.zhow`, import.meta.url), 'utf8'));

test('Kinds and cards of library files', () => {
  const show = ex('Polderpop-Hoofdpodium');
  assert.equal(L.kindOf(show), 'zhow');
  const a = L.about('zhow', show);
  assert.deepEqual([a.name, a.fixtures, a.artists], ['Polderpop-Hoofdpodium', 78, 7]);
  assert.match(L.aboutText(a), /^78 fixtures · 7 artists · \d+ songs · \d+ scenes$/);
  const z = L.artists(show)[0];
  assert.equal(L.kindOf(z), 'zinger');
  assert.equal(L.kindOf(L.scenes(show)[0].file), 'zcene');
  for (const bad of [null, [], {}, { format: 'zcenery-show' }, { format: 'zcenery-zinger', zinger: {} }, { ...show, version: 2 }]) assert.equal(L.kindOf(bad), null);
  assert.equal(L.fileName('De <Staat>!', 'zinger'), 'De Staat.zinger');
});

test('A show put together from a venue, artists and a scene (D145)', () => {
  const venue = ex('Schoolzaal-Oost'), pop = L.artists(ex('Polderpop-Hoofdpodium'));
  // An artist who brings a fixture of their own, of a type the venue does not have.
  const own = structuredClone(pop[1]);
  own.zinger.fixtures = [{ type: 'ofl1', name: 'Racoon spot', def: { n: 'Robin 600E Spot', c: 'Moving heads', maker: 'Robe', mode: 'Mode 1', look: 'spot', ch: 25, pt: 1, col: 1, zoom: 1, ofl: 1, base: 1301 } }];
  const scene = L.scenes(ex('Koningsdag-2027'))[0].file;
  const before = venue.festival.zingers.length;
  const out = L.compose(venue, { zingers: [pop[0], own, own], zcenes: [{ file: scene, a: before, s: 0 }] });
  const zs = out.festival.zingers;
  assert.equal(zs.length, before + 3);
  assert.deepEqual(zs.slice(before).map((z) => z.name), ['Froukje', 'Racoon', 'Racoon 2']);
  const slots = zs.map((z) => z.slot.split(':').reduce((h, m) => h * 60 + +m));
  assert.deepEqual(slots, [...slots].sort((a, b) => a - b), 'each artist after the last');
  const t = zs[before + 1].fixtures[0].type;
  assert.equal(out.types[t].n, 'Robin 600E Spot');
  assert.equal(zs[before + 2].fixtures[0].type, t, 'one type, saved once');
  assert.ok(!('def' in zs[before + 1].fixtures[0]));
  assert.equal(zs[before].zongs[0].zcenes.at(-1).name, scene.zcene.name);
  const ids = out.festival.trans.map((m) => m.id);
  assert.equal(new Set(ids).size, ids.length, 'changeovers keep their own number');
  assert.ok(zs.slice(before).every((z) => z.trans == null || ids.includes(z.trans)));
  assert.equal(venue.festival.zingers.length, before, 'the venue itself stays as it was');
  const file = new URL('data/composed.zhow', import.meta.url), text = JSON.stringify(out, null, 2) + '\n';
  if (process.env.UPDATE) writeFileSync(file, text);
  assert.equal(readFileSync(file, 'utf8'), text);
});
