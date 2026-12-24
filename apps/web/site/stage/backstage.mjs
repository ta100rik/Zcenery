// What stands behind the stage: the frame of the LED wall, flight cases, dimmer racks and the crew with a laptop.
import { addPerson, box } from './stage.mjs';

const WALL = { width: 10.4, bottom: 1.9, top: 5.9, z: -3.45 };
const CASES = [   // width, height, depth and place
  [[1.5, 0.9, 0.8], [-3.4, 0.45, -6.4]], [[1.5, 0.6, 0.8], [-3.4, 1.2, -6.4]], [[0.9, 0.9, 0.8], [-1.9, 0.45, -6.6]],
  [[1.2, 0.8, 0.8], [6.6, 0.4, -5.6]], [[1.2, 0.8, 0.8], [8, 0.4, -5.9]],
];
const RACKS = [-0.2, 0.75];
const RACK = { width: 0.8, height: 1.9, depth: 0.7, z: -5.2 };
const STATUS_COLORS = [0x3EE07A, 0x3EE07A, 0xFFB224, 0x38D4F2];

function lines(scene, points, color) {
  const geometry = new THREE.BufferGeometry().setAttribute('position', new THREE.Float32BufferAttribute(points, 3));
  scene.add(new THREE.LineSegments(geometry, new THREE.LineBasicMaterial({ color })));
}

function addWallFrame(scene) {
  const points = [];
  const { width, bottom, top, z } = WALL;
  for (let x = -width / 2; x <= width / 2 + 0.01; x += width / 10) points.push(x, bottom, z, x, top, z);
  for (let y = bottom; y <= top + 0.01; y += (top - bottom) / 4) points.push(-width / 2, y, z, width / 2, y, z);
  lines(scene, points, 0x55617A);
}

function addCases(scene, dark) {
  const edges = new THREE.LineBasicMaterial({ color: 0x8A94A8 });
  for (const [size, place] of CASES) {
    const flightCase = box(scene, dark, size, place);
    flightCase.add(new THREE.LineSegments(new THREE.EdgesGeometry(flightCase.geometry), edges));
  }
}

// Racks with rows of status lights on the side the crew looks at.
function addRacks(scene, dark) {
  for (const x of RACKS) {
    box(scene, dark, [RACK.width, RACK.height, RACK.depth], [x, RACK.height / 2, RACK.z]);
    for (let i = 0; i < 24; i++) {
      const light = new THREE.MeshBasicMaterial({ color: STATUS_COLORS[(i * 7) % STATUS_COLORS.length] });
      const column = i % 4, row = Math.floor(i / 4);
      box(scene, light, [0.05, 0.05, 0.02], [x - 0.24 + column * 0.16, 0.45 + row * 0.24, RACK.z - RACK.depth / 2 - 0.02]);
    }
  }
}

function addCrew(scene, dark) {
  addPerson(scene, dark, 2.1, 0, -7.6);
  addPerson(scene, dark, 3.2, 0, -7.4);
  box(scene, dark, [1.5, 0.9, 0.7], [2.6, 0.45, -6.6]);
  const screen = box(scene, new THREE.MeshBasicMaterial({ color: 0xFFC860 }), [0.62, 0.4, 0.03], [2.6, 1.14, -6.55]);
  screen.rotation.x = 0.25;
}

export function addBackstage(scene) {
  const dark = new THREE.MeshLambertMaterial({ color: 0x2A3448 });
  addWallFrame(scene);
  addCases(scene, dark);
  addRacks(scene, dark);
  addCrew(scene, dark);
  const workLight = new THREE.PointLight(0x4A7BFF, 1.5, 11, 1.2);   // backstage is lit blue, so the audience doesn't see it
  workLight.position.set(2.5, 5, -9);
  scene.add(workLight);
}
