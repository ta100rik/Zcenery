// Decides how much the 3D stage may ask of this device. It listens to how long frames take and takes one
// step down whenever they are too slow: fewer pixels while moving, then no gliding, and at last only the still picture.

const SMOOTH_MS = 28;            // a frame that takes longer than this looks jerky (under about 36 a second)
export const TOO_SLOW_TO_GLIDE_MS = 50; // twenty frames a second still looks like movement
const VERY_SLOW_MS = 65;         // so slow that a small step won't help: at least the light version
const HOPELESS_MS = 250;         // even one single frame would hold up the page
const FRAMES_TO_JUDGE = 10;      // enough to look past the hiccups of a page that is still loading

// Pixels per CSS pixel while the stage moves and when it stands still, where blur shows more. `realistic` is
// with bumps, reflections and soft shadows.
export const STEPS = [
  { sharpness: 1.5, atRest: 1.5, realistic: true, glides: true },
  { sharpness: 1, atRest: 1.5, realistic: true, glides: true },
  { sharpness: 1.25, atRest: 1.25, realistic: false, glides: true },
  { sharpness: 0.85, atRest: 1.25, realistic: false, glides: true },
  { sharpness: 0.6, atRest: 1, realistic: false, glides: true },
  { sharpness: 0.4, atRest: 1, realistic: false, glides: true },
  { sharpness: 0.85, atRest: 0.85, realistic: false, glides: false },
];
export const FIRST_STILL_STEP = STEPS.findIndex((step) => !step.glides);
export const LIGHTEST_GLIDING_STEP = FIRST_STILL_STEP - 1;
export const FIRST_LIGHT_STEP = STEPS.findIndex((step) => !step.realistic);
export const PICTURE_ONLY = STEPS.length;
const FIRST_STEP_WITHOUT_CARD = 4;

// Realism is tried only where the light version leaves a lot of room, and at the sharpness of TRIAL_STEP.
export const ROOM_FOR_REALISM_MS = 3;
export const TRIAL_STEP = 1;
const FAST_ENOUGH_MS = 13, FAST_ENOUGH_FOR_SHARPEST_MS = 6;

const middle = (numbers) => [...numbers].sort((a, b) => a - b)[Math.floor(numbers.length / 2)];

export class Quality {
  constructor(step = 0) {
    this.step = step;
    this.times = [];
  }

  get pictureOnly() { return this.step >= PICTURE_ONLY; }
  get sharpness() { return STEPS[this.step].sharpness; }
  get sharpnessAtRest() { return STEPS[this.step].atRest; }
  get realistic() { return !this.pictureOnly && STEPS[this.step].realistic; }
  get glides() { return !this.pictureOnly && STEPS[this.step].glides; }

  // Takes the time of one more frame. Answers true when the step changed.
  frameTook(milliseconds) {
    this.times.push(milliseconds);
    if (this.times.length < FRAMES_TO_JUDGE) return false;
    const typical = middle(this.times);
    this.times = [];
    const next = this.stepAfter(typical);
    const changed = next !== this.step;
    this.step = next;
    return changed;
  }

  stepAfter(typical) {
    if (typical > HOPELESS_MS) return this.realistic ? FIRST_LIGHT_STEP : PICTURE_ONLY;
    if (typical <= SMOOTH_MS) return this.step;
    const next = typical > VERY_SLOW_MS ? Math.max(FIRST_LIGHT_STEP, this.step + 2) : this.step + 1;
    const lowest = typical > TOO_SLOW_TO_GLIDE_MS ? FIRST_STILL_STEP : LIGHTEST_GLIDING_STEP;
    return Math.max(this.step, Math.min(lowest, next));
  }
}

// Every device starts with the light version, because it is there soonest. The frame times decide the rest.
export const firstStep = (rendererName) => (drawsWithoutGraphicsCard(rendererName) ? FIRST_STEP_WITHOUT_CARD : FIRST_LIGHT_STEP);

// The step for a device that needs this long for one realistic frame, or null when it is too slow for realism.
export function realisticStep(milliseconds) {
  if (milliseconds > FAST_ENOUGH_MS) return null;
  return milliseconds > FAST_ENOUGH_FOR_SHARPEST_MS ? TRIAL_STEP : 0;
}

// Computers that draw 3D without a graphics card say so in the name of their renderer.
export const drawsWithoutGraphicsCard = (rendererName) => /swiftshader|llvmpipe|softpipe|software|basic render/i.test(rendererName);
