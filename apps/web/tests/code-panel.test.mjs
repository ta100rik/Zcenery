// The piece of code on the home page that visitors change by clicking its values.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { COLORS, LOOKS } from '../site/stage/looks.mjs';
import { nextColor, nextNumber } from '../site/stage/code-panel.mjs';

test('clicking a colour goes past all colours and back to the first', () => {
  let color = COLORS.VIOLET;
  const seen = Object.keys(COLORS).map(() => (color = nextColor(color)));
  assert.deepEqual(new Set(seen), new Set(Object.values(COLORS)));
  assert.equal(color, COLORS.VIOLET);
});

test('clicking a number takes the next higher one, and starts again after the highest', () => {
  assert.equal(nextNumber([0, 0.3, 0.6, 1], 0.5), 0.6);
  assert.equal(nextNumber([0, 0.3, 0.6, 1], 1), 0);
});

test('every lamp in the looks has a colour with a name, so it can be written as code', () => {
  for (const look of Object.values(LOOKS)) for (const { color } of Object.values(look)) assert.ok(Object.values(COLORS).includes(color));
});
