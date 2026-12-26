# The stage's 3D models

These scripts make the people, the gear and the textures of the website's 3D stage. The results are in
`site/assets/stage/` and are committed, so you only need this when you want to change a model.

## Build

1. `pip install bpy pillow` (Blender as a Python package).
2. `npm pack ara3d-data` and unpack it: the MakeHuman people and clothes (CC0, free for any use).
3. `python build.py <unpacked folder>/package/assets` makes the models and textures in about 20 seconds.
   Add a second folder to write them somewhere else.
4. `node pack.mjs ../site/assets/stage/*.glb` makes the files smaller
   (`KHR_mesh_quantization`). A program that can't read that can use the files from step 3.
5. `node ../stage-pictures.js` makes the still pictures again.

## What is where

- `people.py`: who there is, how they stand and what they wear. `pose.py` and `makehuman.py` do the work.
- `parts.py`: the gear, one function for each model, built with the simple shapes of `shapes.py`.
- `textures.py`: bumps, roughness and colours of the deck, floor, metal, paint, grille, laminate and cloth.
- `sheet.py`: puts everybody's skin and clothes on one picture.

## Good to know

- Sizes are in metres. In the files y is up and models look towards +z.
- People, gear on the ground, and the crew desk have their origin on the ground, in the middle.
- `truss` is one metre along x, with its origin in the middle. `wall-back` is a panel of one square metre; it is
  seen from -z. `deck-edge` is one metre along x and hangs down from its origin.
- The four `lamp-` models share one origin: the point that the head turns around. The light leaves along -y.
- `guitar`, `bass` and `microphone` have their origin where the right hand holds them.
- Texture coordinates of the gear are in metres; the website decides how large a texture is.
- Each part names its material: `metal`, `dark`, `plastic`, `rubber`, `cloth`, `grille`, `case`, `wood`, `lacquer`,
  `screen`, `lens`, `green`, `amber`, `blue` or `people`. `site/stage/materials.mjs` says what those look like.
- `people-light.glb` and `parts-light.glb` have the same models with a tenth of the triangles, for slow devices.
  Their audience has the material `crowd`: its colours are in its points, not in a picture.
- Vertex colours hold baked shade: corners are darker.
