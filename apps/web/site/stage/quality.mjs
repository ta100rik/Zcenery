// Decides how much the 3D stage may ask of this device. It listens to how long frames take and takes one
// step down whenever they are too slow: fewer pixels, then no gliding, and at last only the still picture.

const SMOOTH_MS = 28;            // a frame that takes longer than this looks jerky (under about 36 a second)
const TOO_SLOW_TO_GLIDE_MS = 40; // phones that save battery stop at 30 frames a second: steady, so fine
const VERY_SLOW_MS = 55;         // so slow that a small step won't help: take two
const HOPELESS_MS = 250;         // even one single frame would hold up the page
const FRAMES_TO_JUDGE = 6;

export const STEPS = [
  { sharpness: 1.5, glides: true },
  { sharpness: 1, glides: true },
  { sharpness: 0.7, glides: true },
  { sharpness: 0.85, glides: false },
];
export const FIRST_STILL_STEP = STEPS.findIndex((step) => !step.glides);
export const PICTURE_ONLY = STEPS.length;

const middle = (numbers) => [...numbers].sort((a, b) => a - b)[Math.floor(numbers.length / 2)];

export class Quality {
  constructor(step = 0) {
    this.step = step;
    this.times = [];
  }

  get pictureOnly() { return this.step >= PICTURE_ONLY; }
  get sharpness() { return STEPS[this.step].sharpness; }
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
    if (typical > HOPELESS_MS) return PICTURE_ONLY;
    if (typical <= SMOOTH_MS) return this.step;
    const next = this.step + (typical > VERY_SLOW_MS ? 2 : 1);
    const lowest = typical > TOO_SLOW_TO_GLIDE_MS ? FIRST_STILL_STEP : FIRST_STILL_STEP - 1;
    return Math.max(this.step, Math.min(lowest, next));
  }
}

// Computers that draw 3D without a graphics card say so in the name of their renderer.
export const drawsWithoutGraphicsCard = (rendererName) => /swiftshader|llvmpipe|softpipe|software|basic render/i.test(rendererName);
