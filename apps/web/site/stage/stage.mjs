// Draws the home page's 3D stage with three.js (global THREE). It draws only while something changes,
// so a page that stands still costs nothing: an always-moving background made the old page lag.
import { LampGroup, glow } from './lamps.mjs';
import { GROUPS, NARROW } from './looks.mjs';
import { Materials } from './materials.mjs';
import { loadModels } from './models.mjs';
import { Quality, ROOM_FOR_REALISM_MS, STEPS, TOO_SLOW_TO_GLIDE_MS, TRIAL_STEP, drawsWithoutGraphicsCard, firstStep, realisticStep } from './quality.mjs';
import { WALL, addScenery } from './scenery.mjs';
import { useSoftShadows } from './soft-shadows.mjs';

const EASE_PER_SECOND = 5;      // how fast lamps and camera follow
const STEADY_FRAMES = 5;         // so many good frames in a row, and the stage may start to move
const STEADY_WITHIN_MS = 2000;   // or it waits for the visitor
const SETTLE_MS = 1000;         // the first frames of a version say nothing about this device's speed
const FIRST_FRAME = 16;         // milliseconds that a movement's first frame stands for
const STILL = 0.002;            // smaller changes than this are not worth a frame
const NIGHT = 0x07090F;
const REFLECTIONS_HELP = 0.12, NO_REFLECTIONS = 0.8;   // light from everywhere, with and without reflections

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

// What shiny things reflect: a dark hall with a few soft lights in it.
function reflections(renderer) {
  const hall = new THREE.Scene();
  hall.background = new THREE.Color(0x05070C);
  const lights = [[0x9FB4E8, 5, [0, 12, 4], [14, 2]], [0xFFD9A8, 4, [-12, 6, 8], [3, 6]], [0x8FA3FF, 4, [12, 6, 8], [3, 6]], [0x5C78C8, 3, [0, 5, -14], [16, 3]]];
  for (const [color, strength, place, size] of lights) {
    const panel = new THREE.Mesh(new THREE.PlaneGeometry(...size), new THREE.MeshBasicMaterial({ color: new THREE.Color(color).multiplyScalar(strength), side: THREE.DoubleSide }));
    panel.position.set(...place);
    panel.lookAt(0, 0, 0);
    hall.add(panel);
  }
  const maker = new THREE.PMREMGenerator(renderer);
  const { texture } = maker.fromScene(hall, 0.04);
  maker.dispose();
  return texture;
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

const nextFrame = () => new Promise(requestAnimationFrame);

// Things of the same kind are prepared together: they share their textures and the program that draws them.
const kindOf = ({ material, isInstancedMesh, instanceColor }) => (
  [material.fragmentShader || material.type, material.map?.uuid, material.normalMap?.uuid, !!isInstancedMesh, !!instanceColor].join());

export class Stage {
  constructor(canvas, { calm = false, textRoom = { beside: 0.17, under: 0.2 }, onGiveUp = () => {}, onDrawn = () => {}, best = false } = {}) {
    this.canvas = canvas;
    this.textRoom = textRoom;       // part of the picture kept free for the text, beside or under the stage
    this.onGiveUp = onGiveUp;       // called when this device is better off with the still picture
    this.onDrawn = onDrawn;         // called after each frame, with whether the stage is still moving
    // With `best` it draws as well as it can, however long that takes: for making pictures of the stage.
    const name = rendererName();
    const sharpScreen = window.devicePixelRatio >= 2;                     // smooths thin lines by itself
    const antialias = best || (!sharpScreen && !drawsWithoutGraphicsCard(name));   // a processor takes three times as long with it
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias, powerPreference: 'low-power' });
    this.renderer.setClearColor(NIGHT);
    this.calm = calm;
    this.best = best;
    this.quality = new Quality(best ? 0 : firstStep(name));
    this.scene = new THREE.Scene();
    this.scene.fog = new THREE.Fog(NIGHT, 22, 48);
    this.camera = new THREE.PerspectiveCamera(42, 1, 0.1, 100);
    this.eye = null;
    this.beat = { value: 0 };
    this.movingUntil = 0;
    this.visible = true;
    canvas.addEventListener('webglcontextlost', () => this.giveUp());
    this.renderer.outputEncoding = THREE.sRGBEncoding;
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1.15;
    useSoftShadows();
    this.renderer.shadowMap.autoUpdate = false;   // only lamps move, and they throw no shadow themselves
    this.versions = {};
    this.judgeFrom = Infinity;      // from when on frame times count
    this.mayTryRealism = !best && !drawsWithoutGraphicsCard(name);
    this.buildLights();
    this.ready = this.getReady();   // answers whether this device draws steadily from the start
  }

  // False on slow devices and for visitors who asked for less motion: then every change is one jump.
  get glides() { return !this.calm && this.quality.glides; }

  giveUp() {
    this.gaveUp = true;
    this.setVisible(false);
    this.onGiveUp();
  }

  buildLights() {
    this.ambient = new THREE.HemisphereLight(0x8FA3C8, 0x0A0D14);
    const work = new THREE.PointLight(0x4A7BFF, 1.3, 11, 1.2);   // backstage is lit blue, so the audience doesn't see it
    work.position.set(2.5, 5, -9);
    this.scene.add(this.ambient, work);
    this.groups = Object.fromEntries(GROUPS.map((name) => [name, {
      now: { color: new THREE.Color(0), level: 0, fan: 0 },
      goal: { color: new THREE.Color(0), level: 0, fan: 0 },
      lamps: new LampGroup(this.scene, name),
    }]));
    const wall = new THREE.Mesh(new THREE.PlaneGeometry(WALL.width, WALL.height), glow({ ...this.groups.wall.lamps.uniforms, beat: this.beat }, WALL_VERTEX, WALL_FRAGMENT));
    wall.position.set(0, WALL.y, WALL.z);
    this.scene.add(wall);
  }

  // Everything that light falls on: detailed models with realistic materials, or the light version of both.
  async buildVersion(name) {
    const models = await loadModels(name);
    const things = new THREE.Group();
    const materials = new Materials({ realistic: name === 'realistic', sharpest: this.renderer.capabilities.getMaxAnisotropy(), redraw: () => this.wake() });
    addScenery(things, models, materials);
    for (const { lamps } of Object.values(this.groups)) lamps.addBodies(things, models, (material) => materials.get(material));
    things.visible = false;
    this.scene.add(things);
    await materials.arrived;
    return things;
  }

  versionNamed(name) {
    this.versions[name] = this.versions[name] || this.buildVersion(name);
    return this.versions[name];
  }

  // Shows the version that fits this device's speed. The one before it stays until the new one is there.
  async showVersion() {
    const { realistic } = this.quality;
    this.swapTo(await this.versionNamed(realistic ? 'realistic' : 'light'), realistic);
    this.judgeFrom = performance.now() + SETTLE_MS;
    this.wake();
  }

  swapTo(things, realistic) {
    if (this.shown) this.shown.visible = false;
    this.shown = things;
    things.visible = true;
    this.realistic = realistic;
    this.ambient.intensity = realistic ? REFLECTIONS_HELP : NO_REFLECTIONS;
    this.renderer.shadowMap.enabled = realistic;
    this.renderer.shadowMap.needsUpdate = realistic;   // once: nothing that throws a shadow moves
    if (realistic && !this.scene.environment) this.scene.environment = reflections(this.renderer);
  }

  // Tries once, while nothing moves, whether this device is fast enough for the realistic version.
  async tryRealism() {
    this.mayTryRealism = false;
    if (this.timeOfFrame() > ROOM_FOR_REALISM_MS) return;
    const light = this.shown, realistic = await this.versionNamed('realistic');
    await this.prepare(realistic, () => this.swapTo(realistic, true), () => {
      this.swapTo(light, false);
      this.renderer.render(this.scene, this.camera);
    });
    this.swapTo(realistic, true);
    this.fit(STEPS[TRIAL_STEP].sharpness);
    this.renderer.render(this.scene, this.camera);   // the shadows, which are drawn only once
    const step = realisticStep(this.timeOfFrame());
    if (step === null) this.swapTo(light, false);
    else this.quality = new Quality(step);
    this.wake();
  }

  // Milliseconds for one frame, the graphics card's work included: reading a pixel back waits for that.
  timeOfFrame() {
    const gl = this.renderer.getContext(), pixel = new Uint8Array(4);
    const times = [1, 2, 3].map(() => {
      const start = performance.now();
      this.renderer.render(this.scene, this.camera);
      gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
      return performance.now() - start;
    });
    return Math.min(...times);
  }

  // Loads and prepares everything while the page still shows the picture, so that the stage never moves in jerks.
  async getReady() {
    const { realistic } = this.quality;
    this.swapTo(await this.versionNamed(realistic ? 'realistic' : 'light'), realistic);
    await this.prepare(this.scene);
    this.isReady = true;
    this.renderer.shadowMap.needsUpdate = realistic;
    this.tick(performance.now());
    const steady = this.best || await this.drawsSteadily();
    this.wake();
    this.judgeFrom = performance.now() + SETTLE_MS;
    return steady;
  }

  // Whether this device can draw some moving frames in a row in time.
  async drawsSteadily() {
    this.fit(this.quality.sharpness);
    let last = await this.frameDone(), inARow = 0;
    const end = last + STEADY_WITHIN_MS;
    while (last < end && inARow < STEADY_FRAMES) {
      this.renderer.render(this.scene, this.camera);
      const now = await this.frameDone();
      inARow = now - last < TOO_SLOW_TO_GLIDE_MS ? inARow + 1 : 0;
      last = now;
    }
    return inARow === STEADY_FRAMES;
  }

  // Waits for the next frame in which the graphics card has finished all its work, without holding up the page.
  // While the stage is hidden nothing else waits for the card, and unfinished work would pile up.
  async frameDone() {
    const gl = this.renderer.getContext();
    if (!gl.fenceSync) return nextFrame();   // WebGL 1
    const work = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    gl.flush();
    let now = await nextFrame();
    while (gl.getSyncParameter(work, gl.SYNC_STATUS) === gl.UNSIGNALED) now = await nextFrame();
    gl.deleteSync(work);
    return now;
  }

  // The first drawing with a material takes long. Drawing one thing of each material at a time keeps the page from
  // freezing. `show` and `cover` run before and after each of those drawings.
  async prepare(things, show = () => {}, cover = () => {}) {
    const meshes = [];
    things.traverse((thing) => thing.isMesh && meshes.push(thing));
    const seen = meshes.map((mesh) => mesh.visible);
    const kinds = new Map(meshes.map((mesh) => [kindOf(mesh), mesh]));
    for (const kind of kinds.values()) {
      meshes.forEach((mesh) => { mesh.visible = mesh === kind; });
      show();
      this.renderer.render(this.scene, this.camera);
      cover();
      await this.frameDone();
    }
    meshes.forEach((mesh, i) => { mesh.visible = seen[i]; });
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
    if (this.frame || !this.visible || !this.isReady) return;
    this.last = 0;
    this.frame = requestAnimationFrame((time) => this.tick(time));
  }

  tick(time) {
    this.frame = 0;
    const passed = this.last ? time - this.last : 0;   // 0 for the first frame after standing still
    const step = this.glides && this.hasDrawn ? 1 - Math.exp(-EASE_PER_SECOND * Math.min(0.1, (passed || FIRST_FRAME) / 1000)) : 1;
    this.fit(this.quality.sharpness);
    const lampsMove = this.moveLamps(step, time);
    const cameraMoves = this.moveCamera(step);
    const moves = lampsMove || cameraMoves;
    if (!moves) this.fit(this.quality.sharpnessAtRest);   // blur shows in a picture that stands still
    this.renderer.render(this.scene, this.camera);
    this.hasDrawn = true;
    if (passed && time > this.judgeFrom && this.quality.frameTook(passed)) this.changeQuality();
    this.onDrawn(moves);
    if (!moves && time > this.judgeFrom && this.mayTryRealism) this.tryRealism();
    if (!this.visible || !moves) return;
    this.wake();
    this.last = time;
  }

  changeQuality() {
    if (this.quality.pictureOnly) { this.giveUp(); return; }
    if (this.quality.realistic !== this.realistic) this.showVersion();
    if (!this.glides) this.movingUntil = 0;
  }

  moveLamps(step, time) {
    const left = Math.max(0, this.movingUntil - time) / 1000;
    const passed = left ? this.sweepSeconds - left : 0;
    const sway = left ? Math.sin(passed * 2.4) * Math.min(1, left) * 0.45 : 0;
    if (left) this.beat.value += step * 0.9;
    let moving = left > 0;
    for (const { now, goal, lamps } of Object.values(this.groups)) {
      const change = Math.abs(goal.level - now.level) + Math.abs(goal.fan - now.fan) + colorDistance(goal.color, now.color);
      const part = change < STILL ? 1 : step;
      moving = moving || part < 1;
      now.level += (goal.level - now.level) * part;
      now.fan += (goal.fan - now.fan) * part;
      now.color.lerp(goal.color, part);
      lamps.show({ ...now, fan: now.fan + sway });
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
