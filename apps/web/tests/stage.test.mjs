// The home page's 3D stage: its looks, its camera path and the parts of the page it needs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { CAMERAS, GROUPS, LOOKS, SHOW_ORDER, cameraAt, nextLook } from '../site/stage/looks.mjs';

const pages = ['index.html', 'nl/index.html'].map((page) => readFileSync(new URL(`../site/${page}`, import.meta.url), 'utf8'));
const valuesOf = (html, attribute) => [...html.matchAll(new RegExp(`${attribute}="([^"]+)"`, 'g'))].map(([, value]) => value);

test('every look sets every lamp group to a level a fader can show', () => {
  for (const [name, look] of Object.entries(LOOKS)) {
    assert.deepEqual(Object.keys(look), GROUPS, name);
    for (const { level } of Object.values(look)) assert.ok(level >= 0 && level <= 1, name);
  }
});

test('Go steps through all looks and starts again', () => {
  assert.equal(nextLook('sunset'), 'ocean');
  assert.equal(nextLook(SHOW_ORDER.at(-1)), SHOW_ORDER[0]);
  assert.equal(nextLook('worklight'), SHOW_ORDER[0]);
});

test('the camera stands on each chapter\'s spot and stays inside the path', () => {
  CAMERAS.forEach((camera, chapter) => assert.deepEqual(cameraAt(chapter), camera));
  assert.deepEqual(cameraAt(-1), CAMERAS[0]);
  assert.deepEqual(cameraAt(99), CAMERAS.at(-1));
});

test('both home pages have a fader per group and a chapter per camera', () => {
  for (const html of pages) {
    assert.deepEqual(valuesOf(html, 'data-group'), GROUPS);
    const chapters = valuesOf(html, 'data-start');
    assert.equal(chapters.length, CAMERAS.length);
    for (const look of [...chapters, ...valuesOf(html, 'data-look')]) assert.ok(LOOKS[look], look);
  }
});
