// The LED wall on the home page: the words as lamps.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { wallOf } from '../site/stage/wall-letters.mjs';

const lit = (wall) => wall.flat().filter(Boolean).length;

test('every row of the wall has the same number of lamps, with a dark edge', () => {
  for (const lines of [[['OPEN', 'CODE']], [['OPEN'], ['CODE']]]) {
    const wall = wallOf(lines);
    assert.equal(new Set(wall.map((row) => row.length)).size, 1);
    assert.ok(![...wall[0], ...wall.at(-1), ...wall.map((row) => row[0])].some(Boolean));
  }
});

test('words side by side or under each other light the same lamps', () => {
  const wide = wallOf([['OPEN', 'CODE']]), tall = wallOf([['OPEN'], ['CODE']]);
  assert.equal(lit(wide), lit(tall));
  assert.ok(wide[0].length > tall[0].length && wide.length < tall.length);
});
