// What everything is made of. Each material has two versions: a realistic one, with bumps, roughness and
// reflections, and a light one for devices that can't draw that fast enough.

const FOLDER = new URL('../assets/stage/', import.meta.url).href;
const SHARPEST_AT_AN_ANGLE = 8;

// `texture` names the pictures, `tile` how many metres one picture covers, `bump` how deep the bumps look,
// `reflects` how strongly the lights in the hall shine in it, `plainColour` replaces the picture in the light version.
const SURFACES = {
  deck: { texture: 'deck', withColour: true, color: '#C4C4CC', tile: 2, bump: 0.8 },
  floor: { texture: 'floor', withColour: true, color: '#8C909C', plainColour: '#2D2E34', tile: 4, bump: 0.1, reflects: 0.06 },
  metal: { texture: 'metal', color: '#8E939D', metalness: 0.4, bump: 0.4, reflects: 0.9 },
  dark: { texture: 'paint', color: '#1B1E25', metalness: 0.35, bump: 0.25 },
  plastic: { texture: 'paint', color: '#15171C', bump: 0.3, roughness: 0.9 },
  wood: { texture: 'paint', color: '#17181B', bump: 0.7, tile: 0.7 },
  rubber: { color: '#0B0B0D', roughness: 0.85 },
  cloth: { texture: 'cloth', color: '#0D0E12', bump: 0.8 },
  grille: { texture: 'grille', withColour: true, color: '#4A4D55', plainColour: '#24262A', metalness: 0.5, bump: 0.6, tile: 0.35 },
  case: { texture: 'laminate', color: '#1E2A44', bump: 0.6, tile: 0.6 },
  lacquer: { color: '#A3131C', roughness: 0.18 },
  people: { people: true, roughness: 0.78, bump: 1 },
  crowd: {},   // the light version's audience, with its colours in its points
  screen: { color: '#05070B', glow: '#7FA4E8', strength: 0.35 },
  green: { color: '#06140A', glow: '#3EE07A' },
  amber: { color: '#1A1003', glow: '#FFB224' },
  blue: { color: '#04121A', glow: '#38D4F2' },
};

// Every pixel ends with turning amounts of light into screen colours. This is close to what three.js does for the
// realistic version, for a fraction of the work.
function finishQuickly(shader) {
  shader.fragmentShader = shader.fragmentShader
    .replace('#include <tonemapping_fragment>', '')
    .replace('#include <encodings_fragment>', 'gl_FragColor.rgb = sqrt(gl_FragColor.rgb / (gl_FragColor.rgb + 0.75));');
}

export class Materials {
  // `redraw` is called when pictures have arrived; `sharpest` is how well this device draws slanted textures.
  constructor({ realistic, sharpest, redraw }) {
    this.isRealistic = realistic;
    this.arrived = new Promise((resolve) => {   // all pictures asked for so far
      this.pictures = new THREE.TextureLoader(new THREE.LoadingManager(() => { redraw(); resolve(); }));
    });
    this.sharpness = realistic ? Math.min(SHARPEST_AT_AN_ANGLE, sharpest) : 1;
    this.made = {};
  }

  get(name) {
    this.made[name] = this.made[name] || (this.isRealistic ? this.realistic(SURFACES[name]) : this.light(SURFACES[name]));
    return this.made[name];
  }

  picture(file, tile, isColour) {
    const texture = this.pictures.load(`${FOLDER}${file}.webp`);
    texture.wrapS = texture.wrapT = THREE.RepeatWrapping;
    texture.repeat.setScalar(1 / tile);
    texture.anisotropy = this.sharpness;
    texture.flipY = false;
    if (!this.isRealistic) texture.minFilter = THREE.LinearMipmapNearestFilter;   // half the work for a processor
    if (isColour) texture.encoding = THREE.sRGBEncoding;
    return texture;
  }

  // A screen gives light itself, so no lamp changes it.
  studioScreen() {
    const map = this.picture('studio', 1, true);
    map.flipY = true;
    return new THREE.MeshBasicMaterial({ map, color: 0xBBBBBB, toneMapped: false });
  }

  basics({ color = '#FFFFFF', glow, strength = 1.6, people, withColour, texture, tile = 1 }) {
    const basics = { color: new THREE.Color(color).convertSRGBToLinear(), vertexColors: true };
    if (glow) Object.assign(basics, { emissive: new THREE.Color(glow).convertSRGBToLinear(), emissiveIntensity: strength });
    if (people) Object.assign(basics, { map: this.picture('people-colour', 1, true), alphaTest: 0.4, side: this.isRealistic ? THREE.DoubleSide : THREE.FrontSide });
    if (withColour) basics.map = this.picture(`${texture}-colour`, tile, true);
    return basics;
  }

  light(surface) {
    const { plainColour } = surface;
    const material = new THREE.MeshLambertMaterial(this.basics(plainColour ? { color: plainColour } : surface));
    material.onBeforeCompile = finishQuickly;
    return material;
  }

  realistic(surface) {
    const { texture, people, tile = 1, bump = 0, metalness = 0, roughness = 1, reflects = 0.4 } = surface;
    const material = new THREE.MeshStandardMaterial({ ...this.basics(surface), metalness, roughness, envMapIntensity: reflects });
    if (people) material.normalMap = this.picture('people-bumps', 1);
    if (texture) {
      material.normalMap = this.picture(`${texture}-bumps`, tile);
      material.roughnessMap = this.picture(`${texture}-roughness`, tile);
    }
    if (material.normalMap) material.normalScale.setScalar(bump);
    return material;
  }
}
