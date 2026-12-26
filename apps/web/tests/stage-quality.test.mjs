// The 3D stage asks less of slow devices: fewer pixels, then no gliding, then the still picture.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FIRST_LIGHT_STEP, FIRST_STILL_STEP, LIGHTEST_GLIDING_STEP, Quality, STEPS, drawsWithoutGraphicsCard, firstStep, realisticStep } from '../site/stage/quality.mjs';

function draw(quality, milliseconds, frames = 60) {
  for (let i = 0; i < frames && !quality.pictureOnly; i++) quality.frameTook(milliseconds);
  return quality;
}

test('a fast device keeps the sharpest picture, also after one slow frame', () => {
  const quality = draw(new Quality(), 16);
  quality.frameTook(400);
  assert.equal(draw(quality, 16).step, 0);
});

test('a steady 30 frames a second lowers the sharpness but keeps the movement', () => {
  const quality = draw(new Quality(), 33);
  assert.ok(quality.glides);
  assert.equal(quality.step, LIGHTEST_GLIDING_STEP);
});

test('a slow device stops gliding within 20 frames and stays there', () => {
  const quality = draw(new Quality(firstStep('Apple GPU')), 80, 20);
  assert.equal(quality.glides, false);
  assert.equal(draw(quality, 80).step, FIRST_STILL_STEP);
  assert.equal(draw(quality, 33).step, FIRST_STILL_STEP);
});

test('without a graphics card the stage still glides, until its frames turn out slow', () => {
  const rendererName = 'ANGLE (Microsoft, Microsoft Basic Render Driver)';
  const step = firstStep(rendererName);
  assert.ok(step > FIRST_LIGHT_STEP);
  assert.ok(draw(new Quality(step), 17).glides);
  assert.ok(!draw(new Quality(step), 60).glides);
});

test('every device starts with the light version', () => {
  assert.equal(firstStep('Apple GPU'), FIRST_LIGHT_STEP);
  assert.equal(new Quality(FIRST_LIGHT_STEP).realistic, false);
});

test('only a card that draws a realistic frame in time gets the realistic version', () => {
  assert.equal(realisticStep(4), 0);
  assert.ok(new Quality(realisticStep(10)).realistic);
  assert.equal(realisticStep(283), null);
});

test('a realistic version that turns out very slow makes place for the light one, not for the picture', () => {
  assert.equal(draw(new Quality(), 283, 10).step, FIRST_LIGHT_STEP);
});

test('a device that needs a quarter second for one frame gets the picture', () => {
  assert.ok(draw(new Quality(FIRST_LIGHT_STEP), 300).pictureOnly);
});

test('sharpness goes down with the gliding steps', () => {
  for (const realistic of [true, false]) {
    const gliding = STEPS.filter((step) => step.glides && step.realistic === realistic).map((step) => step.sharpness);
    assert.deepEqual(gliding, [...gliding].sort((a, b) => b - a));
  }
});

test('it knows computers without a graphics card by their renderer', () => {
  for (const name of ['Google SwiftShader', 'llvmpipe (LLVM 15)', 'ANGLE (Microsoft, Microsoft Basic Render Driver)']) assert.ok(drawsWithoutGraphicsCard(name), name);
  for (const name of ['Apple GPU', 'Adreno (TM) 610', 'Mali-G52', 'ANGLE (Intel, Intel(R) HD Graphics 4000)']) assert.ok(!drawsWithoutGraphicsCard(name), name);
});

test('a picture that stands still is never drawn with fewer pixels than one that moves', () => {
  for (const { sharpness, atRest } of STEPS) assert.ok(atRest >= sharpness);
});
