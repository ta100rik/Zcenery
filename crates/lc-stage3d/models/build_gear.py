"""Builds the 3D models that only Studio and Live show: python build_gear.py

Needs Python with `pip install bpy pillow`. It uses the building blocks of the website's stage (apps/web/models), so
the lights here and there look like one family. The result, ../assets/gear.glb, is committed.
"""
import sys
from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
WEBSITE_MODELS = HERE.parents[2] / 'apps/web/models'
sys.path.insert(1, str(WEBSITE_MODELS))

import gear  # noqa: E402
from build import SHADE_SAMPLES, export, shade_corners  # noqa: E402


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine, scene.cycles.samples = 'CYCLES', SHADE_SAMPLES
    scene.world = bpy.data.worlds.new('world')
    scene.world.light_settings.distance = 0.6
    things = [make() for make in gear.ALL]
    for thing in things:
        shade_corners(thing)
    export(things, HERE.parent / 'assets/gear.glb')


if __name__ == '__main__':
    main()
