// Loads the 3D models (assets/stage/*.glb, made by apps/web/models) and hands out their shapes by name.

const FILES = {
  realistic: ['people.glb', 'parts.glb'],
  light: ['people-light.glb', 'parts-light.glb'],   // the same models with a tenth of the triangles
};

const load = (file) => new Promise((resolve, reject) => {
  new THREE.GLTFLoader().load(new URL(`../assets/stage/${file}`, import.meta.url).href, resolve, undefined, reject);
});

// The shapes of one model: a geometry for each material, with the numbers unpacked from the file's fewer bits.
function shapesOf(model) {
  const shapes = [];
  model.updateMatrixWorld(true);
  model.traverse((part) => part.isMesh && shapes.push({ geometry: part.geometry, unpack: part.matrixWorld, material: part.material.name }));
  return shapes;
}

export async function loadModels(version) {
  const files = await Promise.all(FILES[version].map(load));
  return Object.fromEntries(files.flatMap(({ scene }) => scene.children.map((model) => [model.name, shapesOf(model)])));
}
