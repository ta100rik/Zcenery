// The looks and camera positions of the home page's 3D stage: plain data and sums, no drawing (stage.mjs draws it).

export const GROUPS = ['wash', 'spots', 'beams', 'floor', 'wall'];

const AMBER = '#FFB224', MAGENTA = '#FF3D81', CYAN = '#38D4F2', VIOLET = '#7C5CFF', WHITE = '#FFF1DC', RED = '#FF4A2E';

// One look: per lamp group its colour, its level (0 to 1) and how far its beams fan out (-1 to 1).
const lamp = (color, level, fan = 0) => ({ color, level, fan });

export const LOOKS = {
  worklight: { wash: lamp(WHITE, 1), spots: lamp(WHITE, 0.35), beams: lamp(WHITE, 0), floor: lamp(WHITE, 0), wall: lamp(WHITE, 0.08) },
  sunset: { wash: lamp(AMBER, 0.55), spots: lamp(MAGENTA, 0.75, 0.5), beams: lamp(AMBER, 0.6, 0.7), floor: lamp(MAGENTA, 0.35, 0.6), wall: lamp(MAGENTA, 0.6) },
  ocean: { wash: lamp(VIOLET, 0.4), spots: lamp(CYAN, 0.7, -0.4), beams: lamp(CYAN, 0.75, 0.3), floor: lamp(VIOLET, 0.6, 0.9), wall: lamp(CYAN, 0.55) },
  solo: { wash: lamp(AMBER, 0.1), spots: lamp(WHITE, 1, -1), beams: lamp(VIOLET, 0.15, 1), floor: lamp(VIOLET, 0.2, 0.3), wall: lamp(VIOLET, 0.15) },
  drop: { wash: lamp(RED, 0.5), spots: lamp(AMBER, 0.9, 1), beams: lamp(WHITE, 1, 1), floor: lamp(RED, 0.9, 1), wall: lamp(AMBER, 0.9) },
  backstage: { wash: lamp(AMBER, 0.7), spots: lamp(MAGENTA, 0.8, 0.5), beams: lamp(CYAN, 1, 0.6), floor: lamp(VIOLET, 0.5, 0.6), wall: lamp(MAGENTA, 0.5) },
};

// The looks that Go steps through, in order.
export const SHOW_ORDER = ['sunset', 'ocean', 'solo', 'drop'];

// The scenes a visitor can play in each chapter. The stage has a realistic picture of each (assets/stage/photo-*.webp), and one for
// narrow windows, shown on slow devices when nothing moves.
export const PHOTOS = [SHOW_ORDER, ['worklight'], SHOW_ORDER, ['backstage']];

export function photoOf(chapter, look, narrow = false) {
  if (!PHOTOS[chapter].includes(look)) return null;
  return `photo-${chapter}-${look}${narrow ? '-narrow' : ''}.webp`;
}

// Below this width / height the text stands under the stage, not beside it.
export const NARROW = 0.9;

export function nextLook(name) {
  return SHOW_ORDER[(SHOW_ORDER.indexOf(name) + 1) % SHOW_ORDER.length];
}

// Where the camera stands (metres) and what it looks at, one per chapter of the page. With `via` the
// camera flies there in a curve pulled towards that point, so it goes around the stage and not through it.
export const CAMERAS = [
  { from: [0, 2.6, 19], at: [0, 4.1, 0] },
  { from: [15, 11, 15], at: [0, 2.6, 0] },
  { from: [-9, 3.2, 13], at: [0, 3.6, -1] },
  { from: [6.4, 5.4, -14.5], at: [-0.6, 2.2, 0], via: [-24, 7, 2] },
];

const mix = (a, b, t) => a * (1 - t) + b * t;   // exactly a at 0 and exactly b at 1
const mixPoint = (p, q, t) => p.map((v, i) => mix(v, q[i], t));
const curve = (p, pull, q, t) => mixPoint(mixPoint(p, pull, t), mixPoint(pull, q, t), t);
const REST = 0.2;   // part of a chapter's scrolling, at its start and end, in which the camera stands still
const afterRest = (t) => Math.min(1, Math.max(0, (t - REST) / (1 - 2 * REST)));
const smooth = (t) => t * t * (3 - 2 * t);

// The camera at a place in the page: 0 is the first chapter, 1.5 is halfway between the second and the third.
export function cameraAt(progress) {
  const place = Math.min(CAMERAS.length - 1, Math.max(0, progress));
  const first = Math.min(CAMERAS.length - 2, Math.floor(place));
  const t = smooth(afterRest(place - first));
  const a = CAMERAS[first], b = CAMERAS[first + 1];
  const from = b.via ? curve(a.from, b.via, b.from, t) : mixPoint(a.from, b.from, t);
  return { from, at: mixPoint(a.at, b.at, t) };
}

// The same camera after walking `angle` radians around what it looks at, and climbing `lift` metres.
export function walkAround({ from, at }, angle, lift) {
  const x = from[0] - at[0], z = from[2] - at[2];
  const cos = Math.cos(angle), sin = Math.sin(angle);
  return { from: [at[0] + x * cos + z * sin, from[1] + lift, at[2] + z * cos - x * sin], at };
}
