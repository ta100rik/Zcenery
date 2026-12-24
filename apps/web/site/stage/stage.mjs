// Draws the home page's 3D stage with three.js (global THREE). It draws only while something changes,
// so a page that stands still costs nothing: an always-moving background made the old page lag.
import { GROUPS } from './looks.mjs';
import { addBackstage } from './backstage.mjs';
import { Quality, drawsWithoutGraphicsCard, firstStep } from './quality.mjs';

const DECK = { width: 13, height: 1, depth: 7 };
const EASE_PER_SECOND = 5;      // how fast lamps and camera follow
const FIRST_FRAME = 16;         // milliseconds that a movement's first frame stands for
const STILL = 0.002;            // smaller changes than this are not worth a frame
const NARROW = 0.9;             // below this width/height the text stands under the stage, not beside it

const spread = (count, width) => Array.from({ length: count }, (_, i) => (i / (count - 1) - 0.5) * width);

// Where each group's lamps hang, how wide and long their beams are, and where they point for a fan of -1 to 1.
const RIG = {
  wash: { xs: spread(6, 10), y: 7.4, z: 3, radius: 1.5, length: 8, aim: (x) => [-x * 0.05, -1, -0.42] },
  spots: { xs: spread(5, 9), y: 7.6, z: 0, radius: 0.75, length: 9, aim: (x, fan) => (fan < -0.9 ? [-x, -5, 1.2] : [x * fan * 0.25, -1, 0.25]) },
  beams: { xs: spread(8, 11), y: 7.2, z: -3, radius: 0.42, length: 15, aim: (x, fan) => [x * fan * 0.2, -0.42, 1] },
  floor: { xs: spread(6, 10.5), y: 1.15, z: -2.6, radius: 0.5, length: 12, aim: (x, fan) => [x * fan * 0.16, 1, 0.12] },
};

const BEAM_VERTEX = `
  varying float along; varying vec3 normalToEye; varying vec3 toEye;
  void main() {
    along = 1.0 - uv.y;
    vec4 place = modelViewMatrix * vec4(position, 1.0);
    normalToEye = normalize(normalMatrix * normal);
    toEye = normalize(-place.xyz);
    gl_Position = projectionMatrix * place;
  }`;
const BEAM_FRAGMENT = `
  uniform vec3 color; uniform float level;
  varying float along; varying vec3 normalToEye; varying vec3 toEye;
  void main() {
    float softEdge = pow(abs(dot(normalize(normalToEye), normalize(toEye))), 1.6);
    gl_FragColor = vec4(color, level * 1.1 * softEdge * pow(1.0 - along, 1.5));
  }`;
const WALL_FRAGMENT = `
  uniform vec3 color; uniform float level; uniform float beat;
  varying vec2 place;
  void main() {
    vec2 cells = vec2(26.0, 10.0);
    vec2 cell = floor(place * cells);
    vec2 inside = fract(place * cells);
    float bar = 0.35 + 0.3 * sin(cell.x * 0.7 + beat) + 0.22 * sin(cell.x * 1.9 - beat * 1.7);
    float lit = step(cell.y / cells.y, bar);
    float dot = step(0.1, inside.x) * step(0.14, inside.y);
    gl_FragColor = vec4(color * level * dot * (0.1 + 0.75 * lit), 1.0);
  }`;
const WALL_VERTEX = `varying vec2 place; void main() { place = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`;

const glow = (uniforms, vertexShader, fragmentShader) => new THREE.ShaderMaterial({
  uniforms, vertexShader, fragmentShader, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending,
});

export function box(scene, material, [w, h, d], [x, y, z]) {
  const mesh = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), material);
  mesh.position.set(x, y, z);
  scene.add(mesh);
  return mesh;
}

// A square truss along the x axis: four tubes with zigzag braces between them.
function trussLines(length, half = 0.17, bay = 0.5) {
  const points = [];
  const line = (a, b) => points.push(...a, ...b);
  const corners = [[half, half], [half, -half], [-half, -half], [-half, half]];
  corners.forEach(([y, z], i) => {
    const [nextY, nextZ] = corners[(i + 1) % 4];
    line([-length / 2, y, z], [length / 2, y, z]);
    for (let x = -length / 2; x < length / 2 - 0.01; x += bay) {
      line([x, y, z], [x + bay / 2, nextY, nextZ]);
      line([x + bay / 2, nextY, nextZ], [x + bay, y, z]);
    }
  });
  return new THREE.BufferGeometry().setAttribute('position', new THREE.Float32BufferAttribute(points, 3));
}

function addTrusses(scene) {
  const metal = new THREE.LineBasicMaterial({ color: 0x6B7890 });
  const across = trussLines(14), upright = trussLines(8);
  for (const z of [3, 0, -3]) {
    const truss = new THREE.LineSegments(across, metal);
    truss.position.set(0, 7.9, z);
    scene.add(truss);
  }
  for (const x of [-7, 7]) for (const z of [3, -3]) {
    const tower = new THREE.LineSegments(upright, metal);
    tower.rotation.z = Math.PI / 2;
    tower.position.set(x, 4, z);
    scene.add(tower);
  }
}

export function addPerson(scene, material, x, y, z) {
  const person = new THREE.Group();
  const limb = (top, bottom, length, [px, py], lean = 0) => {
    const mesh = new THREE.Mesh(new THREE.CylinderGeometry(top, bottom, length, 10), material);
    mesh.position.set(px, py, 0);
    mesh.rotation.z = lean;
    person.add(mesh);
  };
  for (const side of [-1, 1]) {
    limb(0.085, 0.06, 0.85, [side * 0.12, 0.42], side * 0.08);   // legs
    limb(0.055, 0.045, 0.62, [side * 0.29, 1.14], side * 0.28);  // arms
  }
  limb(0.23, 0.15, 0.62, [0, 1.14]);                             // body
  const head = new THREE.Mesh(new THREE.SphereGeometry(0.13, 14, 12), material);
  head.position.y = 1.63;
  person.add(head);
  person.position.set(x, y, z);
  scene.add(person);
}

function addBand(scene, dark) {
  addPerson(scene, dark, 0, DECK.height, 1.6);
  addPerson(scene, dark, -3.2, DECK.height, 0.4);
  addPerson(scene, dark, 3.2, DECK.height, 0.4);
  box(scene, dark, [2.8, 0.45, 1.8], [0, DECK.height + 0.22, -1.4]);
  box(scene, dark, [1.9, 0.95, 0.6], [0, DECK.height + 0.9, -1]);
  addPerson(scene, dark, 0, DECK.height + 0.45, -1.6);
  for (const x of [-5.4, 5.4]) box(scene, dark, [1.1, 1.9, 0.8], [x, DECK.height + 0.95, 1.8]);
}

function addCrowd(scene) {
  const black = new THREE.MeshLambertMaterial({ color: 0x10151F });
  const count = 110;
  const heads = new THREE.InstancedMesh(new THREE.SphereGeometry(0.17, 8, 6), black, count);
  const bodies = new THREE.InstancedMesh(new THREE.SphereGeometry(0.28, 10, 8).scale(1, 2.4, 0.7), black, count);
  const place = new THREE.Matrix4();
  const jitter = (i, step) => (Math.sin(i * step) * 43758.5) % 1;   // the same crowd on every visit
  for (let i = 0; i < count; i++) {
    const row = Math.floor(i / 22);
    const x = ((i % 22) - 10.5) * 0.72 + jitter(i, 12.9) * 0.3, z = 5.4 + row * 0.85 + jitter(i, 78.2) * 0.3;
    const tall = 1.5 + jitter(i, 37.7) * 0.14;
    heads.setMatrixAt(i, place.makeTranslation(x, tall, z));
    bodies.setMatrixAt(i, place.makeTranslation(x, tall - 0.82, z));
  }
  scene.add(heads, bodies);
}

function poolTexture() {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 64;
  const pen = canvas.getContext('2d');
  const fade = pen.createRadialGradient(32, 32, 0, 32, 32, 32);
  fade.addColorStop(0, 'rgba(255,255,255,1)');
  fade.addColorStop(0.55, 'rgba(255,255,255,.55)');
  fade.addColorStop(1, 'rgba(255,255,255,0)');
  pen.fillStyle = fade;
  pen.fillRect(0, 0, 64, 64);
  return new THREE.CanvasTexture(canvas);
}

const DOWN = () => new THREE.Vector3(0, -1, 0);

class Lamp {
  constructor(scene, rig, x, uniforms, texture, metal) {
    this.rig = rig;
    this.x = x;
    this.head = new THREE.Group();
    this.head.position.set(x, rig.y, rig.z);
    const cone = new THREE.CylinderGeometry(0.07, rig.radius, rig.length, 28, 1, true).translate(0, -rig.length / 2, 0);
    this.head.add(new THREE.Mesh(cone, glow(uniforms, BEAM_VERTEX, BEAM_FRAGMENT)));
    this.head.add(new THREE.Mesh(new THREE.CylinderGeometry(0.13, 0.16, 0.36, 10).translate(0, 0.12, 0), metal));
    this.lens = new THREE.MeshBasicMaterial({ color: 0 });
    this.head.add(new THREE.Mesh(new THREE.SphereGeometry(0.11, 10, 8), this.lens));
    const patch = new THREE.MeshBasicMaterial({ map: texture, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending });
    this.pool = new THREE.Mesh(new THREE.PlaneGeometry(1, 1).rotateX(-Math.PI / 2), patch);
    scene.add(this.head, this.pool);
  }

  update({ color, level, fan }) {
    const direction = new THREE.Vector3(...this.rig.aim(this.x, fan)).normalize();
    this.head.quaternion.setFromUnitVectors(DOWN(), direction);
    this.lens.color.copy(color).multiplyScalar(level);
    this.updatePool(direction, color, level);
  }

  // The round patch of light where the beam meets the deck, or the ground in front of it.
  updatePool(direction, color, level) {
    const reach = (this.rig.y - DECK.height) / -direction.y;
    const far = reach / this.rig.length;
    this.pool.visible = direction.y < -0.5 && level > STILL;
    if (!this.pool.visible) return;
    this.pool.position.copy(this.head.position).addScaledVector(direction, reach - 0.02);
    this.pool.scale.setScalar(this.rig.radius * far * 2.3);
    this.pool.material.color.copy(color).multiplyScalar(level * 0.55);
  }
}

// What draws the 3D: the graphics card or, without one, a program on the processor. Asked on a canvas of its own,
// because the stage's canvas can't change its smoothing any more once it has been used.
function rendererName() {
  const gl = document.createElement('canvas').getContext('webgl');
  if (!gl) return '';
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const name = String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
  gl.getExtension('WEBGL_lose_context')?.loseContext();
  return name;
}

export class Stage {
  constructor(canvas, { calm = false, textRoom = { beside: 0.17, under: 0.2 }, onGiveUp = () => {} } = {}) {
    this.canvas = canvas;
    this.textRoom = textRoom;       // part of the picture kept free for the text, beside or under the stage
    this.onGiveUp = onGiveUp;       // called when this device is better off with the still picture
    const name = rendererName();
    const sharpScreen = window.devicePixelRatio >= 2;                      // smooths thin lines by itself
    const antialias = !sharpScreen && !drawsWithoutGraphicsCard(name);     // a processor takes three times as long with it
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias, powerPreference: 'low-power' });
    this.renderer.setClearColor(0x07090F);
    this.quality = new Quality(firstStep({ calm, rendererName: name }));
    this.scene = new THREE.Scene();
    this.scene.fog = new THREE.Fog(0x07090F, 22, 48);
    this.camera = new THREE.PerspectiveCamera(42, 1, 0.1, 100);
    this.eye = null;
    this.beat = { value: 0 };
    this.movingUntil = 0;
    this.visible = true;
    canvas.addEventListener('webglcontextlost', () => this.giveUp());
    this.buildScene();
    this.resize();
  }

  // False on slow devices and for visitors who asked for less motion: then every change is one jump.
  get glides() { return this.quality.glides; }

  giveUp() {
    this.setVisible(false);
    this.onGiveUp();
  }

  buildScene() {
    const dark = new THREE.MeshLambertMaterial({ color: 0x2A3448 });
    const deck = new THREE.MeshLambertMaterial({ color: 0x323B50 });
    this.scene.add(new THREE.HemisphereLight(0x8FA3C8, 0x0A0D14, 0.6));
    box(this.scene, deck, [DECK.width, DECK.height, DECK.depth], [0, DECK.height / 2, 0]);
    box(this.scene, new THREE.MeshLambertMaterial({ color: 0x161C29 }), [80, 0.1, 80], [0, -0.05, 0]);
    addTrusses(this.scene);
    addBand(this.scene, dark);
    addCrowd(this.scene);
    addBackstage(this.scene);
    this.buildLamps(dark);
  }

  buildLamps(metal) {
    const texture = poolTexture();
    this.groups = Object.fromEntries(GROUPS.map((name) => [name, this.buildGroup(name, texture, metal)]));
    const wall = new THREE.Mesh(new THREE.PlaneGeometry(10.4, 4), glow({ ...this.groups.wall.uniforms, beat: this.beat }, WALL_VERTEX, WALL_FRAGMENT));
    wall.position.set(0, 3.9, -3.4);
    this.scene.add(wall);
  }

  buildGroup(name, texture, metal) {
    const now = { color: new THREE.Color(0), level: 0, fan: 0 };
    const uniforms = { color: { value: now.color }, level: { value: 0 } };
    const rig = RIG[name];
    const lamps = rig ? rig.xs.map((x) => new Lamp(this.scene, rig, x, uniforms, texture, metal)) : [];
    const bounce = new THREE.PointLight(0xFFFFFF, 0, 22, 1.4);   // the colour the group gives to the band and the crowd
    bounce.position.set(0, name === 'floor' ? 2 : 5.5, name === 'wall' ? -2.5 : 3.5);
    this.scene.add(bounce);
    return { now, goal: { color: new THREE.Color(0), level: 0, fan: 0 }, uniforms, lamps, bounce };
  }

  setGroup(name, change) {
    const { goal } = this.groups[name];
    if (change.color !== undefined) goal.color.set(change.color);
    if (change.level !== undefined) goal.level = change.level;
    if (change.fan !== undefined) goal.fan = change.fan;
    this.wake();
  }

  setCamera(view) {
    if (this.view && String(view.from) === String(this.view.from)) return;   // scrolling, but the camera stays put
    this.view = view;
    this.wake();
  }

  // Lets the beams sweep for a moment, as when a scene starts.
  sweep(seconds) {
    if (!this.glides) return;
    this.sweepSeconds = seconds;
    this.movingUntil = performance.now() + seconds * 1000;
    this.wake();
  }

  setVisible(visible) {
    this.visible = visible;
    if (visible) this.wake();
    else this.sleep();
  }

  sleep() {
    cancelAnimationFrame(this.frame);
    this.frame = 0;
  }

  resize() {
    const { clientWidth: width, clientHeight: height } = this.canvas;
    if (width === this.width && height === this.height) return;   // phones say "resize" whenever their address bar hides
    this.wake();
  }

  // Fits the drawing to the window and to how sharp it should be now.
  fit(sharpness) {
    const { clientWidth: width, clientHeight: height } = this.canvas;
    const ratio = Math.min(window.devicePixelRatio, sharpness);
    if (!width || !height) return;
    if (width === this.width && height === this.height && ratio === this.renderer.getPixelRatio()) return;
    Object.assign(this, { width, height, narrow: width / height < NARROW });
    this.renderer.setPixelRatio(ratio);
    this.renderer.setSize(width, height, false);
    this.camera.aspect = width / height;
    const [right, up] = this.narrow ? [0, this.textRoom.under] : [this.textRoom.beside, 0];
    this.camera.setViewOffset(width, height, -right * width, up * height, width, height);
  }

  wake() {
    if (this.frame || !this.visible) return;
    this.last = 0;
    this.frame = requestAnimationFrame((time) => this.tick(time));
  }

  tick(time) {
    this.frame = 0;
    const passed = this.last ? time - this.last : 0;   // 0 for the first frame after standing still
    const step = this.glides ? 1 - Math.exp(-EASE_PER_SECOND * Math.min(0.1, (passed || FIRST_FRAME) / 1000)) : 1;
    this.fit(this.quality.sharpness);
    const lampsMove = this.moveLamps(step, time);
    const cameraMoves = this.moveCamera(step);
    const moves = lampsMove || cameraMoves;
    if (!moves) this.fit(this.quality.sharpnessAtRest);   // blur shows in a picture that stands still
    this.renderer.render(this.scene, this.camera);
    if (passed && this.quality.frameTook(passed)) this.changeQuality();
    if (!this.visible || !moves) return;
    this.wake();
    this.last = time;
  }

  changeQuality() {
    if (this.quality.pictureOnly) { this.giveUp(); return; }
    if (!this.glides) this.movingUntil = 0;
  }

  moveLamps(step, time) {
    const left = Math.max(0, this.movingUntil - time) / 1000;
    const passed = left ? this.sweepSeconds - left : 0;
    const sway = left ? Math.sin(passed * 2.4) * Math.min(1, left) * 0.45 : 0;
    if (left) this.beat.value += step * 0.9;
    let moving = left > 0;
    for (const { now, goal, uniforms, lamps, bounce } of Object.values(this.groups)) {
      const change = Math.abs(goal.level - now.level) + Math.abs(goal.fan - now.fan) + colorDistance(goal.color, now.color);
      const part = change < STILL ? 1 : step;
      moving = moving || part < 1;
      now.level += (goal.level - now.level) * part;
      now.fan += (goal.fan - now.fan) * part;
      now.color.lerp(goal.color, part);
      uniforms.level.value = now.level;
      bounce.color.copy(now.color);
      bounce.intensity = now.level * 0.75;
      lamps.forEach((lamp) => lamp.update({ ...now, fan: now.fan + sway }));
    }
    return moving;
  }

  moveCamera(step) {
    if (!this.view) return false;
    const back = this.narrow ? 1.5 : 1;   // a narrow screen needs more distance to show the whole stage
    const from = new THREE.Vector3(...this.view.from).multiplyScalar(back);
    const at = new THREE.Vector3(...this.view.at);
    if (!this.eye) this.eye = { from: from.clone(), at: at.clone() };
    const distance = this.eye.from.distanceTo(from) + this.eye.at.distanceTo(at);
    const part = distance < STILL ? 1 : step;
    this.eye.from.lerp(from, part);
    this.eye.at.lerp(at, part);
    this.camera.position.copy(this.eye.from);
    this.camera.lookAt(this.eye.at);
    return part < 1;
  }
}

function colorDistance(a, b) {
  return Math.abs(a.r - b.r) + Math.abs(a.g - b.g) + Math.abs(a.b - b.b);
}
