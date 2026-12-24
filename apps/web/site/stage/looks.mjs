// The looks and camera positions of the home page's 3D stage: plain data and sums, no drawing (stage.mjs draws it).

export const GROUPS = ['wash', 'spots', 'beams', 'floor', 'wall'];

export const COLORS = { AMBER: '#FFB224', RED: '#FF4A2E', MAGENTA: '#FF3D81', VIOLET: '#7C5CFF', CYAN: '#38D4F2', WHITE: '#FFF1DC' };
const { AMBER, RED, MAGENTA, VIOLET, CYAN, WHITE } = COLORS;

// One look: per lamp group its colour, its level (0 to 1) and how far its beams fan out (-1 to 1).
const lamp = (color, level, fan) => ({ color, level, fan });

export const LOOKS = {
  worklight: { wash: lamp(WHITE, 1), spots: lamp(WHITE, 0.35), beams: lamp(WHITE, 0), floor: lamp(WHITE, 0), wall: lamp(WHITE, 0.08) },
  sunset: { wash: lamp(AMBER, 0.55), spots: lamp(MAGENTA, 0.75, 0.5), beams: lamp(AMBER, 0.6, 0.7), floor: lamp(MAGENTA, 0.35, 0.6), wall: lamp(MAGENTA, 0.6) },
  ocean: { wash: lamp(VIOLET, 0.4), spots: lamp(CYAN, 0.7, -0.4), beams: lamp(CYAN, 0.75, 0.3), floor: lamp(VIOLET, 0.6, 0.9), wall: lamp(CYAN, 0.55) },
  solo: { wash: lamp(AMBER, 0.1), spots: lamp(WHITE, 1, -1), beams: lamp(VIOLET, 0.15, 1), floor: lamp(VIOLET, 0.2, 0.3), wall: lamp(VIOLET, 0.15) },
  drop: { wash: lamp(RED, 0.5), spots: lamp(AMBER, 0.9, 1), beams: lamp(WHITE, 1, 1), floor: lamp(RED, 0.9, 1), wall: lamp(AMBER, 0.9) },
  // The look that visitors change themselves, in the piece of code on the home page.
  yours: { wash: lamp(VIOLET, 0.5), spots: lamp(CYAN, 0.9, 0.5), beams: lamp(MAGENTA, 1, 1), floor: lamp(VIOLET, 0.5, 0.5), wall: lamp(CYAN, 0.6) },
};

// The looks that Go steps through, in order.
export const SHOW_ORDER = ['sunset', 'ocean', 'solo', 'drop'];

export function nextLook(name) {
  return SHOW_ORDER[(SHOW_ORDER.indexOf(name) + 1) % SHOW_ORDER.length];
}

// Where the camera stands (metres) and what it looks at, one per chapter of the page.
export const CAMERAS = [
  { from: [0, 2.6, 19], at: [0, 4.1, 0] },
  { from: [15, 11, 15], at: [0, 2.6, 0] },
  { from: [-9, 3.2, 13], at: [0, 3.6, -1] },
  { from: [0, 1.9, 13.5], at: [0, 4.6, -2] },
  { from: [7, 4.2, 16], at: [0, 3.9, 0] },
];

const mix = (a, b, t) => a + (b - a) * t;
const mixPoint = (p, q, t) => p.map((v, i) => mix(v, q[i], t));
const smooth = (t) => t * t * (3 - 2 * t);

// The camera at a place in the page: 0 is the first chapter, 1.5 is halfway between the second and the third.
export function cameraAt(progress) {
  const place = Math.min(CAMERAS.length - 1, Math.max(0, progress));
  const first = Math.min(CAMERAS.length - 2, Math.floor(place));
  const t = smooth(place - first);
  const a = CAMERAS[first], b = CAMERAS[first + 1];
  return { from: mixPoint(a.from, b.from, t), at: mixPoint(a.at, b.at, t) };
}
