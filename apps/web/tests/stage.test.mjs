// The home page's 3D stage: its looks, its camera path and the parts of the page it needs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { CAMERAS, GROUPS, LOOKS, SHOW_ORDER, cameraAt, nextLook, walkAround } from '../site/stage/looks.mjs';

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
  const viewOf = ({ from, at }) => ({ from, at });
  CAMERAS.forEach((camera, chapter) => assert.deepEqual(viewOf(cameraAt(chapter)), viewOf(camera)));
  assert.deepEqual(viewOf(cameraAt(-1)), viewOf(CAMERAS[0]));
  assert.deepEqual(viewOf(cameraAt(99)), viewOf(CAMERAS.at(-1)));
});

test('both home pages have a fader per group and a chapter per camera', () => {
  for (const html of pages) {
    assert.deepEqual(valuesOf(html, 'data-group'), GROUPS);
    const chapters = valuesOf(html, 'data-start');
    assert.equal(chapters.length, CAMERAS.length);
    for (const look of [...chapters, ...valuesOf(html, 'data-look')]) assert.ok(LOOKS[look], look);
  }
});

test('the camera flies around the stage to get backstage, never through it', () => {
  const stage = { side: 7.5, back: -4, front: 4 };
  for (let progress = CAMERAS.length - 2; progress <= CAMERAS.length - 1; progress += 0.02) {
    const [x, , z] = cameraAt(progress).from;
    assert.ok(Math.abs(x) > stage.side || z > stage.front || z < stage.back, `at ${progress.toFixed(2)}: ${x}, ${z}`);
  }
});

test('walking around keeps the distance to what the camera looks at', () => {
  const view = CAMERAS.at(-1);
  const distance = ({ from, at }) => Math.hypot(from[0] - at[0], from[2] - at[2]);
  assert.ok(Math.abs(distance(walkAround(view, 0.7, 0)) - distance(view)) < 1e-9);
  assert.deepEqual(walkAround(view, 0, 0).from, view.from);
  assert.equal(walkAround(view, 0, 2).from[1], view.from[1] + 2);
});
