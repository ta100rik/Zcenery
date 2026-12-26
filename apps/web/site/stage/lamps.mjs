// The moving heads: where they hang, their beams, and the real light that each group throws on the stage.
import { addCopies } from './copies.mjs';
import { FURTHEST, NEAREST } from './soft-shadows.mjs';

export const DECK_HEIGHT = 1;
const STILL = 0.002;
const SIZE = 1.3;               // slightly larger than life, to be seen from the back of the hall
const LENS = 0.115 * SIZE;      // metres from the middle of the head to its glass

const spread = (count, width) => Array.from({ length: count }, (_, i) => (i / (count - 1) - 0.5) * width);

// Where each group's lamps hang, how wide and long their beams are, and where they point for a fan of -1 to 1.
const RIG = {
  wash: { xs: spread(6, 10), y: 7.2, z: 3, radius: 1.5, length: 8, aim: (x) => [-x * 0.05, -1, -0.42] },
  spots: { xs: spread(5, 9), y: 7.2, z: 0, radius: 0.75, length: 9, aim: (x, fan) => (fan < -0.9 ? [-x, -5, 1.2] : [x * fan * 0.25, -1, 0.25]) },
  beams: { xs: spread(8, 11), y: 7.2, z: -3, radius: 0.42, length: 15, aim: (x, fan) => [x * fan * 0.2, -0.42, 1] },
  floor: { xs: spread(6, 10.5), y: DECK_HEIGHT + 0.42, z: -2.6, radius: 0.5, length: 12, stands: true, aim: (x, fan) => [x * fan * 0.16, 1, 0.12] },
  wall: { xs: [] },
};

// The light of a whole group together. A lamp with `towards` is a spotlight with soft shadows.
const LIGHT = {
  wash: { from: [1.5, 9, 5], towards: [0, 1, -1.2], strength: 2.6, angle: 0.8, size: 0.5 },
  spots: { from: [-1.5, 8.6, 1.5], towards: [0, 1, 0.4], strength: 3, angle: 0.95, size: 0.35 },
  beams: { from: [0, 8.4, -5.5], towards: [0, 1, 4.5], strength: 2.4, angle: 0.8, size: 0.35 },
  floor: { from: [0, 2.2, -2.2], strength: 0.55, reach: 14 },
  wall: { from: [0, 4.2, -2.4], strength: 0.75, reach: 20 },
};
const SHADOW_PIXELS = 2048;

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

export const glow = (uniforms, vertexShader, fragmentShader) => new THREE.ShaderMaterial({
  uniforms, vertexShader, fragmentShader, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending,
});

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

const DOWN = new THREE.Vector3(0, -1, 0);
const UPRIGHT = new THREE.Euler(0, 0, 0), UPSIDE_DOWN = new THREE.Euler(Math.PI, 0, 0);
const matrix = (position, rotation) => new THREE.Matrix4().compose(position, new THREE.Quaternion().setFromEuler(rotation), new THREE.Vector3(SIZE, SIZE, SIZE));

class Lamp {
  constructor(scene, rig, x, uniforms, texture) {
    this.rig = rig;
    this.x = x;
    this.place = new THREE.Vector3(x, rig.y, rig.z);
    const cone = new THREE.CylinderGeometry(LENS * 0.8, rig.radius, rig.length, 40, 1, true).translate(0, -rig.length / 2 - LENS, 0);
    this.beam = new THREE.Mesh(cone, glow(uniforms, BEAM_VERTEX, BEAM_FRAGMENT));
    this.beam.position.copy(this.place);
    const patch = new THREE.MeshBasicMaterial({ map: texture, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, toneMapped: false });
    this.pool = new THREE.Mesh(new THREE.PlaneGeometry(1, 1).rotateX(-Math.PI / 2), patch);
    scene.add(this.beam, this.pool);
  }

  // Points the lamp, and answers where its base, fork and head are now.
  update({ color, level, fan }) {
    const direction = new THREE.Vector3(...this.rig.aim(this.x, fan)).normalize();
    this.beam.quaternion.setFromUnitVectors(DOWN, direction);
    this.updatePool(direction, color, level);
    const around = Math.atan2(direction.x, direction.z), over = Math.acos(-direction.y);
    const base = this.rig.stands ? UPSIDE_DOWN : UPRIGHT;
    return {
      base: matrix(this.place, base),
      yoke: matrix(this.place, new THREE.Euler(base.x, this.rig.stands ? -around : around, 0, 'YXZ')),
      head: matrix(this.place, new THREE.Euler(-over, around, 0, 'YXZ')),
    };
  }

  // The round patch of light where the beam meets the deck, or the ground in front of it.
  updatePool(direction, color, level) {
    const reach = (this.rig.y - DECK_HEIGHT) / -direction.y;
    this.pool.visible = direction.y < -0.5 && level > STILL;
    if (!this.pool.visible) return;
    this.pool.position.copy(this.place).addScaledVector(direction, reach - 0.02);
    this.pool.scale.setScalar(this.rig.radius * reach / this.rig.length * 2.3);
    this.pool.material.color.copy(color).multiplyScalar(level * 0.16);
  }
}

function groupLight(scene, { from, towards, strength, angle, size, reach }) {
  if (!towards) {
    const light = new THREE.PointLight(0xFFFFFF, 0, reach, 1.6);
    light.position.set(...from);
    scene.add(light);
    return { light, strength };
  }
  const light = new THREE.SpotLight(0xFFFFFF, 0, 0, angle, 0.9);
  light.position.set(...from);
  light.target.position.set(...towards);
  light.castShadow = true;
  light.shadow.mapSize.set(SHADOW_PIXELS, SHADOW_PIXELS);
  light.shadow.camera.near = NEAREST;
  light.shadow.camera.far = FURTHEST;
  light.shadow.bias = -0.0006;
  light.shadow.normalBias = 0.02;
  light.shadow.radius = size / (2 * Math.tan(angle));   // the lamp's size in the units of its shadow picture
  scene.add(light, light.target);
  return { light, strength };
}

export class LampGroup {
  constructor(scene, name) {
    const rig = RIG[name];
    this.uniforms = { color: { value: new THREE.Color(0) }, level: { value: 0 } };
    const texture = poolTexture();
    this.lamps = rig.xs.map((x) => new Lamp(scene, rig, x, this.uniforms, texture));
    this.lens = new THREE.MeshBasicMaterial({ color: 0, toneMapped: false });
    this.bodies = [];
    this.light = groupLight(scene, LIGHT[name]);
  }

  // Adds the lamps themselves: a base that stays, a fork that turns around and a head that tilts in it.
  addBodies(parent, models, materialOf) {
    if (!this.lamps.length) return;
    const add = (part, model, material = materialOf) => {
      const copies = addCopies(parent, models[model], material, this.lamps.map(() => new THREE.Matrix4()));
      this.bodies.push({ part, copies });
    };
    add('base', 'lamp-base');
    add('yoke', 'lamp-yoke');
    add('head', 'lamp-head');
    add('head', 'lamp-lens', () => this.lens);
  }

  show({ color, level, fan }) {
    this.uniforms.color.value.copy(color);
    this.uniforms.level.value = level;
    this.light.light.color.copy(color).convertSRGBToLinear();
    this.light.light.intensity = level * this.light.strength;
    this.lens.color.copy(color).lerp(new THREE.Color(1, 1, 1), 0.45).multiplyScalar(0.06 + level);
    const places = this.lamps.map((lamp) => lamp.update({ color, level, fan }));
    for (const { part, copies } of this.bodies) copies.place(places.map((place) => place[part]));
  }
}
