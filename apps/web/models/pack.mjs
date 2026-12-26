// Makes the model files that build.py wrote about half as large, by storing their numbers in fewer bits.
// Run it in a folder with `npm install @gltf-transform/core @gltf-transform/functions @gltf-transform/extensions`.
import { NodeIO } from '@gltf-transform/core';
import { KHRMeshQuantization } from '@gltf-transform/extensions';
import { quantize, weld } from '@gltf-transform/functions';

const BITS = { quantizePosition: 14, quantizeNormal: 8, quantizeTexcoord: 12, quantizeColor: 8 };
const files = new NodeIO().registerExtensions([KHRMeshQuantization]);

for (const path of process.argv.slice(2)) {
  const model = await files.read(path);
  await model.transform(weld(), quantize(BITS));
  await files.write(path, model);
}
