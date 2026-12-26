// Everything that stands still: the deck, the trusses, the band and its gear, the audience, and backstage.
import { addCopies, at } from './copies.mjs';
import { DECK_HEIGHT } from './lamps.mjs';

const DECK = { width: 13, depth: 7 };
export const WALL = { width: 10.4, height: 4, y: 3.9, z: -3.4 };
const TRUSS_HEIGHT = 7.9;
const AUDIENCE = ['fan-arms-up', 'fan-fist-up', 'fan-clapping', 'fan-listening'];
const FANS = 132, FANS_IN_A_ROW = 22, LAST_ROW = 9.95;   // drawn from the last row on, because it hides the others

const RISER = 0.45;
const ON_DECK = DECK_HEIGHT;

// Model name: the places where it stands.
const GEAR = {
  singer: [at([0, ON_DECK, 1.8])],
  guitarist: [at([-3.2, ON_DECK, 0.7], 14)],
  bassist: [at([3.2, ON_DECK, 0.7], -14, 1.13)],
  dj: [at([0, ON_DECK + RISER, -1.75])],
  booth: [at([0, ON_DECK + RISER, -1.1])],
  speaker: [at([-5.55, ON_DECK, 2.3], 8), at([5.55, ON_DECK, 2.3], -8)],
  'line-array': [at([-7.9, 6.9, 3.2], 6), at([7.9, 6.9, 3.2], -6)],
  monitor: [at([-3.4, ON_DECK, 2.7], 10), at([-0.9, ON_DECK, 3.05]), at([0.9, ON_DECK, 3.05]), at([3.4, ON_DECK, 2.7], -10)],
  barrier: [-7, -5, -3, -1, 1, 3, 5, 7].map((x) => at([x, 0, 4.75], 180)),
  rack: [at([-0.2, 0, -5.3]), at([0.75, 0, -5.3])],
  'crew-desk': [at([2.7, 0, -6.6])],
  technician: [at([3, 0, -7.35])],
  'stage-manager': [at([1.75, 0, -7.75], -24, 1.06)],
  'flight-case': [at([-3.4, 0, -6.4], 6), at([-3.35, 0.95, -6.4], 2), at([-1.95, 0, -6.9], -24), at([6.7, 0, -5.6], 12), at([8.2, 0, -6.1], -8)],
};

const hands = { right: new THREE.Vector3(-0.05, 1.03, 0.235), left: new THREE.Vector3(0.4, 1.35, 0.36) };   // of the PLAYING pose in models/people.py

// A guitar between two hands: the neck runs from the right hand to the left one, the strings look forward.
function betweenHands(player) {
  const neck = hands.left.clone().sub(hands.right).normalize();
  const front = new THREE.Vector3(0, 0.12, 1).addScaledVector(neck, -neck.z).normalize();
  const side = new THREE.Vector3().crossVectors(neck, front).normalize();
  const hold = new THREE.Matrix4().makeBasis(side, neck, side.clone().cross(neck)).setPosition(hands.right.clone().addScaledVector(neck, -0.02));
  return new THREE.Matrix4().multiplyMatrices(player, hold);
}

function addHeldThings(add) {
  add('guitar', [betweenHands(GEAR.guitarist[0])]);
  add('bass', [betweenHands(GEAR.bassist[0])]);
  const microphone = new THREE.Matrix4().makeRotationFromEuler(new THREE.Euler(-0.6, 0, 0.25)).setPosition(-0.035, 1.37, 0.17);
  add('microphone', [new THREE.Matrix4().multiplyMatrices(GEAR.singer[0], microphone)]);
}

function addTrusses(add) {
  const pieces = [];
  for (const z of [3, 0, -3]) for (let x = -6.5; x <= 6.5; x++) pieces.push(at([x, TRUSS_HEIGHT, z]));
  const upright = new THREE.Matrix4().makeRotationZ(Math.PI / 2);
  for (const x of [-7.15, 7.15]) {
    for (const z of [3, -3]) for (let y = 0.5; y < 8; y++) pieces.push(at([x, y, z]).multiply(upright));
    for (let z = -2.5; z <= 2.5; z++) pieces.push(at([x, TRUSS_HEIGHT, z], 90));
  }
  add('truss', pieces);
}

function addWallPanels(add) {
  const across = 10, up = 4, wide = WALL.width / across, high = WALL.height / up;
  const panels = [];
  for (let i = 0; i < across * up; i++) {
    const x = ((i % across) - (across - 1) / 2) * wide, y = WALL.y + (Math.floor(i / across) - (up - 1) / 2) * high;
    panels.push(at([x, y, WALL.z - 0.06], 0, wide));
  }
  add('wall-back', panels);
}

function addDeckEdges(add) {
  const front = [], sides = [];
  for (let x = -DECK.width / 2 + 0.5; x < DECK.width / 2; x++) front.push(at([x, DECK_HEIGHT, DECK.depth / 2]), at([x, DECK_HEIGHT, -DECK.depth / 2], 180));
  for (let z = -DECK.depth / 2 + 0.5; z < DECK.depth / 2; z++) sides.push(at([DECK.width / 2, DECK_HEIGHT, z], 90), at([-DECK.width / 2, DECK_HEIGHT, z], -90));
  add('deck-edge', [...front, ...sides]);
}

const jitter = (i, step) => (Math.sin(i * step) * 43758.5) % 1;   // the same audience on every visit

function addAudience(add) {
  const places = AUDIENCE.map(() => []), tints = AUDIENCE.map(() => []);
  for (let i = 0; i < FANS; i++) {
    const row = Math.floor(i / FANS_IN_A_ROW), kind = Math.floor(Math.abs(jitter(i, 5.3)) * AUDIENCE.length);
    const x = ((i % FANS_IN_A_ROW) - (FANS_IN_A_ROW - 1) / 2) * 0.72 + jitter(i, 12.9) * 0.22;
    const z = LAST_ROW - row * 0.85 + jitter(i, 78.2) * 0.22;
    places[kind].push(at([x, 0, z], 180 + jitter(i, 3.1) * 28, 1 + jitter(i, 37.7) * 0.07));
    tints[kind].push(new THREE.Color().setHSL(Math.abs(jitter(i, 9.7)), 0.25, 0.5 + Math.abs(jitter(i, 21.3)) * 0.35));
  }
  AUDIENCE.forEach((name, kind) => places[kind].length && add(name, places[kind]).tint(tints[kind]));
}

// A flat rectangle with the texture laid out in metres. The light version only knows the light at each corner, so
// the rectangle is divided into squares of `step` metres.
function addPlane(parent, material, [width, depth], [x, y, z], step) {
  const geometry = new THREE.PlaneGeometry(width, depth, width / step, depth / step).rotateX(-Math.PI / 2);
  const { position, uv } = geometry.attributes;
  for (let i = 0; i < uv.count; i++) uv.setXY(i, position.getX(i), position.getZ(i));
  geometry.setAttribute('color', new THREE.Float32BufferAttribute(new Array(uv.count * 3).fill(1), 3));
  const plane = new THREE.Mesh(geometry, material);
  plane.receiveShadow = true;
  plane.position.set(x, y, z);
  parent.add(plane);
}

// Zcenery Studio on the big screen of the crew desk.
function addStudioScreen(parent, material) {
  const screen = new THREE.Mesh(new THREE.PlaneGeometry(0.61, 0.345), material);
  screen.position.set(0.35, 1.322, 0.178);
  screen.rotation.y = Math.PI;
  screen.applyMatrix4(GEAR['crew-desk'][0]);
  parent.add(screen);
}

export function addScenery(parent, models, materials) {
  const materialOf = (name) => materials.get(name);
  const add = (name, places) => addCopies(parent, models[name], materialOf, places, true);
  addPlane(parent, materialOf('floor'), [90, 90], [0, 0, 0], 2);
  addPlane(parent, materialOf('deck'), [DECK.width, DECK.depth], [0, DECK_HEIGHT, 0], 0.5);
  addPlane(parent, materialOf('deck'), [3, 2], [0, DECK_HEIGHT + RISER, -1.5], 0.5);
  const riser = [-1, 0, 1].flatMap((x) => [at([x, DECK_HEIGHT + RISER, -0.5]), at([x, DECK_HEIGHT + RISER, -2.5], 180)]);
  for (const z of [-1, -2]) riser.push(at([1.5, DECK_HEIGHT + RISER, z], 90), at([-1.5, DECK_HEIGHT + RISER, z], -90));
  add('deck-edge', riser);
  for (const [name, places] of Object.entries(GEAR)) add(name, places);
  addStudioScreen(parent, materials.studioScreen());
  addHeldThings(add);
  addTrusses(add);
  addWallPanels(add);
  addDeckEdges(add);
  addAudience(add);
}
