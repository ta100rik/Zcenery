"""Builds the 3D models that only Studio and Live show: python build_gear.py

Needs Python with `pip install bpy pillow`. It uses the building blocks of the website's stage (apps/web/models), so
the lights here and there look like one family. The results are committed: ../assets/gear.glb, and gear-light.glb with
the same models in few triangles, for far away and for shadows.
"""
import sys
from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
WEBSITE_MODELS = HERE.parents[2] / 'apps/web/models'
sys.path.insert(1, str(WEBSITE_MODELS))

import gear  # noqa: E402
from build import SHADE_SAMPLES, export, shade_corners  # noqa: E402
from shapes import Model  # noqa: E402


def make_gear():
    for old in list(bpy.data.objects):
        bpy.data.meshes.remove(old.data)   # frees the names for the new ones
    things = [make() for make in gear.ALL]
    for thing in things:
        shade_corners(thing)
    return things


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine, scene.cycles.samples = 'CYCLES', SHADE_SAMPLES
    scene.world = bpy.data.worlds.new('world')
    scene.world.light_settings.distance = 0.6
    export(make_gear(), HERE.parent / 'assets/gear.glb')
    Model.plain = True
    export(make_gear(), HERE.parent / 'assets/gear-light.glb')


if __name__ == '__main__':
    main()
