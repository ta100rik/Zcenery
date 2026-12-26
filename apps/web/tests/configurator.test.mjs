// The kit list (what to buy and what to print) is made only by the configurator (console.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
const ZC = createRequire(import.meta.url)('../site/console.js');

for (const [key, c] of Object.entries(ZC.PRESETS)) {
  test(`preset ${key} gives a full order list and print list`, () => {
    const { R, lo, hi } = ZC.order(c);
    assert.ok(R.length > 0, 'something to buy');
    for (const r of R) {
      assert.ok(r.part && r.q > 0, `row ${r.part} has a quantity`);
      assert.ok(r.lo <= r.hi, `row ${r.part} price range`);
      assert.doesNotThrow(() => new URL(r.buy), `row ${r.part} has a shop link`);
    }
    assert.ok(lo > 0 && lo <= hi, 'total price range');
    for (const [, name, q, size] of ZC.printed(c).filter(p => p[2] > 0)) {
      assert.ok(size.length === 3 && size.every(n => n > 0), `print part ${name} has a size`);
    }
    assert.ok(ZC.summary(c).length > 0);
  });
}

// Fader module keys (firmware/README.md): a 1N4148 diode per key, and 12 WS2812B LEDs per fader
// module plus 24 under the programmer's pad, bought as 60 LED/m strip by the metre.
test('diodes and LED strip follow the number of fader modules', () => {
  const row = (c, word) => ZC.order(c).R.find(r => r.part.includes(word));
  const base = { ...ZC.PRESETS.prototype };
  for (const [n, metres] of [[1, 1], [3, 1], [4, 2], [6, 2]]) {
    const c = { ...base, n };
    assert.equal(ZC.leds(c), 12 * n + 24);
    assert.equal(row(c, '1N4148').q, 12 * n, `${n} modules: diodes`);
    const strip = row(c, 'WS2812B');
    assert.equal(strip.q, metres, `${n} modules: metres of strip`);
    assert.ok(strip.part.includes(`${12 * n + 24} LEDs`), 'the row says how many LEDs');
  }
  assert.equal(row({ ...ZC.PRESETS.nocon }, '1N4148'), undefined, 'no console, no diodes');
});

// Zyad, 26 Dec 2026: the buyer picks a computer beside the wing, one built in, or both.
test('the computer is beside the wing, built in, or both', () => {
  const build = pc => ({ ...ZC.PRESETS.minimal, pc });
  const buys = (pc, word) => ZC.order(build(pc)).R.some(r => r.part.includes(word));
  const prints = pc => ZC.printed(build(pc)).some(([id, , q]) => id === 'mshell' && q === 1);
  for (const [pc, inWing, beside] of [['own', false, true], ['wing', true, false], ['both', true, true]]) {
    assert.equal(buys(pc, 'Mini PC'), inWing, `${pc}: mini PC`);
    assert.equal(prints(pc), inWing, `${pc}: computer module printed`);
    assert.equal(buys(pc, 'cable to the laptop'), beside, `${pc}: laptop cable`);
    assert.equal(buys(pc, 'PD source board'), beside, `${pc}: laptop charging`);
    assert.equal(buys(pc, 'USB 3 switch'), inWing && beside, `${pc}: switch between two computers`);
  }
  assert.equal(ZC.width(build('wing')) - ZC.width(build('own')), ZC.SIZE.MW);
  assert.ok(ZC.watts(build('both')) > ZC.watts(build('own')) && ZC.watts(build('own')) > ZC.watts(build('wing')));
  assert.ok(ZC.price(build('both')).total > ZC.price(build('wing')).total && ZC.price(build('wing')).total > ZC.price(build('own')).total);
});

test('a built-in computer needs its own screen 1 and a console, and adds no bus module', () => {
  const wing = { ...ZC.PRESETS.minimal, pc: 'wing' };
  const count = (c, word) => ZC.order(c).R.find(r => r.part.includes(word)).q;
  assert.equal(ZC.fix(wing).s1, 't156');
  assert.equal(ZC.fix({ ...ZC.PRESETS.nocon, pc: 'wing' }).pc, 'own');
  assert.equal(count(wing, 'RS485 chip'), count(ZC.PRESETS.minimal, 'RS485 chip'));
  assert.equal(count(wing, 'Module link cable'), count(ZC.PRESETS.minimal, 'Module link cable') + 1);
});

// A build as a link (D197): the choices go into the query string and come back the same.
test('a build survives the link, and a bad link falls back safely', () => {
  for (const c of [...Object.values(ZC.PRESETS), { ...ZC.PRESETS.prototype, n: 6, kb: 4, xu: 7, xt: 'opendmx', s1: 't101', s2: 't101', eth: true, lap: false }, { ...ZC.PRESETS.minimal, pc: 'both' }]) {
    const back = ZC.fromQuery('?' + ZC.toQuery(c));
    for (const k of ['pc', 'n', 'kb', 'xu', 'xt', 's1', 's2', 'eth', 'lap']) assert.equal(back[k], ZC.fix(c)[k], k);
    assert.deepEqual(ZC.order(back), ZC.order(c), 'same kit list');
  }
  assert.equal(ZC.fromQuery(''), null, 'no build in the link: the page keeps its own start');
  const bad = ZC.fromQuery('?pc=evil&n=99&kb=-1&xu=abc&xt=<script>&s1=evil&s2=nope&eth=yes');
  assert.equal(bad.n, ZC.PRESETS.minimal.n);
  assert.equal(bad.pc, 'own');
  assert.equal(bad.kb, 0);
  assert.equal(bad.xt, 'enttec-own');
  assert.equal(bad.s1, 'laptop');
  assert.equal(bad.eth, false);
});

// Open price (sales plan, 21 Dec 2026): the configured console, built and tested, sold as one whole: parts +
// prints + work + box and fees + a margin of EUR 60 plus 40 % of the parts, then 21 % VAT; split 30/50/20.
test('open price follows the configuration and adds every line', () => {
  assert.equal(ZC.price(ZC.PRESETS.nocon), null, 'no console, no price');
  const one = ZC.price({ ...ZC.PRESETS.minimal, n: 1 }), three = ZC.price({ ...ZC.PRESETS.minimal, n: 3 });
  for (const P of [one, three]) {
    assert.ok(Math.abs(P.excl - (P.parts + P.prints + P.work + P.box + P.margin + P.ship)) < 1e-9);
    assert.ok(Math.abs(P.total - P.excl * 1.21) <= 0.005, 'total in whole cents');
    assert.ok(Math.abs(P.split.reduce((a, x) => a + x.eur, 0) - P.margin) < 1e-9);
  }
  for (const P of [one, three]) assert.ok(Math.abs(P.margin - (60 + 0.4 * P.parts)) < 1e-9, 'margin: EUR 60 + 40 % of the parts');
  assert.ok(three.margin > one.margin, 'a bigger console carries more margin');
  assert.ok(three.parts > one.parts && ZC.diyHours({ ...ZC.PRESETS.minimal, n: 3 }) > ZC.diyHours(ZC.PRESETS.minimal));
});

test('DIY kit, shipping, deposit and the parts store', () => {
  const m = ZC.PRESETS.minimal, built = ZC.price(m), diy = ZC.price(m, { route: 'diy' }), printed = ZC.price(m, { route: 'diy', prints: true });
  assert.equal(diy.route, 'diy');
  assert.equal(diy.prints, 0, 'prints only when chosen');
  assert.ok(printed.prints > 0 && printed.total > diy.total && built.total > printed.total, 'kit < kit with prints < built');
  assert.ok(Math.abs(diy.margin - (ZC.MARGIN.base + diy.parts * ZC.MARGIN.pct / 100)) < 1e-9 && diy.margin === built.margin, 'same margin on both routes');
  assert.ok(Math.abs(diy.total - 541.80) < 0.01, 'the sales plan example: 1 module, print it yourself');
  const nl = ZC.price(m, { route: 'diy', ship: 'NL' });
  assert.ok(Math.abs(nl.ship * 1.21 - ZC.SHIP.NL.small) < 1e-9 && ZC.price(m, { ship: 'pickup' }).ship === 0);
  for (const P of [built, diy, nl]) assert.ok(Math.abs(P.deposit - P.total / 2) < 0.006, 'deposit is half');
  assert.deepEqual(ZC.parseLines('fader:4,pico:2,nope:1,header:0,pico:3,wire:51,mpr121:1.5'), [{ id: 'fader', q: 4 }, { id: 'pico', q: 2 }]);
  assert.equal(ZC.storePrice([]), null);
  const s = ZC.storePrice([{ id: 'fader', q: 2 }], { ship: 'BE' });
  assert.equal(s.items[0].eur, 27);
  assert.ok(Math.abs(s.margin - 27 / 1.21 * 0.4) < 1e-9, 'store margin: 40 % of the parts, no EUR 60 base');
  assert.ok(Math.abs(ZC.storePrice([{ id: 'fader', q: 1 }]).total - 30.78) < 0.01, 'a spare fader before shipping');
  assert.ok(Math.abs(s.excl - (27 / 1.21 + s.work + s.box + s.margin + s.ship)) < 1e-9);
  for (const p of ZC.STORE) assert.ok(ZC.order(ZC.PRESETS.prototype).R.some(r => r.ordered && r.part.startsWith(p.name.split(' ')[0])), p.id + ' is an ordered kit part');
});
