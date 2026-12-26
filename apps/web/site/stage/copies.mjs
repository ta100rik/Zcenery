// Draws many copies of one model in one go.

export class Copies {
  constructor(meshes, unpack) {
    this.meshes = meshes;
    this.unpack = unpack;
  }

  place(matrices) {
    const whole = new THREE.Matrix4();
    this.meshes.forEach((mesh, part) => {
      matrices.forEach((matrix, i) => mesh.setMatrixAt(i, whole.multiplyMatrices(matrix, this.unpack[part])));
      mesh.instanceMatrix.needsUpdate = true;
    });
  }

  tint(colors) {
    for (const mesh of this.meshes) colors.forEach((color, i) => mesh.setColorAt(i, color));
  }
}

// `materialOf(name)` answers the material for a name from the model file. `shadows` makes the copies block light.
export function addCopies(parent, shapes, materialOf, matrices, shadows = false) {
  const meshes = shapes.map(({ geometry, material }) => {
    const mesh = new THREE.InstancedMesh(geometry, materialOf(material), matrices.length);
    mesh.castShadow = shadows;
    mesh.receiveShadow = true;
    mesh.frustumCulled = false;   // three.js only looks where the first copy is
    parent.add(mesh);
    return mesh;
  });
  const copies = new Copies(meshes, shapes.map(({ unpack }) => unpack));
  copies.place(matrices);
  return copies;
}

// Where a copy stands: position, how far it is turned around (degrees) and its size.
export function at([x, y, z], turned = 0, size = 1) {
  const turn = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), THREE.MathUtils.degToRad(turned));
  return new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), turn, new THREE.Vector3(size, size, size));
}
