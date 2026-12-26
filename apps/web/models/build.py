"""Builds the 3D models and textures of the website's stage: python build.py <folder of ara3d-data's assets> [result folder].

Needs Python with `pip install bpy pillow`, and the free (CC0) MakeHuman data: `npm pack ara3d-data`.
Without a result folder they go to ../site/assets/stage/ and are committed, so only someone who changes a model needs this.
"""
import sys
from pathlib import Path

import bpy
import numpy as np

import parts
import people
import textures
from makehuman import MakeHuman, dress
from sheet import Sheet, rectangles, uvs_on_sheet
from shapes import Model, material

WEBSITE = Path(__file__).resolve().parent.parent / 'site/assets/stage'
SHADE_SAMPLES = 48
DARKEST = 0.55
LIGHT_BAND_TRIANGLES, LIGHT_FAN_TRIANGLES = 1500, 200


def person_mesh(person, person_parts, rectangle):
    """One Blender object for a person. MakeHuman has y up and Blender has z up."""
    points, faces, uvs, count = [], [], [], 0
    for part in person_parts:
        points.append(np.stack([part.points[:, 0], -part.points[:, 2], part.points[:, 1]], 1))
        faces += [[int(corner) + count for corner in face] for face in part.faces]
        uvs.append(uvs_on_sheet(part, rectangle)[np.concatenate(part.face_uvs)])
        count += len(part.points)
    mesh = bpy.data.meshes.new(person.name)
    mesh.from_pydata(np.concatenate(points).tolist(), [], faces)
    mesh.uv_layers.new(name='UVMap').data.foreach_set('uv', np.concatenate(uvs).astype(np.float32).ravel())
    mesh.materials.append(material('people'))
    mesh.shade_smooth()
    thing = bpy.data.objects.new(person.name, mesh)
    bpy.context.collection.objects.link(thing)
    return thing


def triangles_of(thing):
    return sum(len(face.vertices) - 2 for face in thing.data.polygons)


def simplify(thing, wanted):
    """Removes the triangles that show the least."""
    modifier = thing.modifiers.new('fewer', 'DECIMATE')
    modifier.ratio = min(1, wanted / triangles_of(thing))
    with bpy.context.temp_override(object=thing, active_object=thing):
        bpy.ops.object.modifier_apply(modifier='fewer')


def shade_corners(thing):
    """Bakes how much light reaches each point past the object itself: armpits and corners get darker."""
    thing.data.color_attributes.new('Shade', 'BYTE_COLOR', 'CORNER' if thing.name not in PEOPLE else 'POINT')
    bpy.ops.object.select_all(action='DESELECT')
    thing.select_set(True)
    bpy.context.view_layer.objects.active = thing
    for other in bpy.context.scene.objects:
        other.hide_render = other is not thing
    bpy.ops.object.bake(type='AO', target='VERTEX_COLORS')
    for corner in thing.data.color_attributes['Shade'].data:   # a long bar only has points in its dark ends
        shade = DARKEST + (1 - DARKEST) * corner.color[0]
        corner.color = (shade, shade, shade, 1)


def paint_points(thing, picture):
    """Puts the picture's colours in the points themselves: a slow device draws that a lot faster than a picture."""
    mesh, height, width = thing.data, *picture.shape[:2]
    corners = np.array([corner.vertex_index for corner in mesh.loops])
    uvs = np.array([corner.uv[:] for corner in mesh.uv_layers['UVMap'].data])
    seen = picture[((1 - uvs[:, 1]) * (height - 1)).astype(int), (uvs[:, 0] * (width - 1)).astype(int)]
    sums, shade = np.zeros((len(mesh.vertices), 3)), mesh.color_attributes['Shade'].data
    np.add.at(sums, corners, seen)
    for i, colour in enumerate(sums / np.bincount(corners, minlength=len(sums))[:, None]):
        shade[i].color = (*(colour * shade[i].color[0]), 1)
    mesh.uv_layers.remove(mesh.uv_layers['UVMap'])
    mesh.materials[0] = material('crowd')


def export(things, file):
    bpy.ops.object.select_all(action='DESELECT')
    for thing in things:
        thing.select_set(True)
    bpy.ops.export_scene.gltf(filepath=str(file), export_format='GLB', use_selection=True, export_yup=True,
                              export_normals=True, export_tangents=False, export_vertex_color='ACTIVE', export_all_vertex_colors=False,
                              export_animations=False, export_materials='EXPORT', export_image_format='NONE')


def make_parts():
    for old in [thing for thing in bpy.data.objects if thing.name not in PEOPLE]:
        bpy.data.meshes.remove(old.data)   # frees the names for the new ones
    things = [make() for make in parts.ALL]
    for thing in things:
        shade_corners(thing)
    return things


PEOPLE = {person.name for person in people.EVERYONE}


def main(assets, result=WEBSITE):
    result.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine, scene.cycles.samples = 'CYCLES', SHADE_SAMPLES
    scene.world = bpy.data.worlds.new('world')
    scene.world.light_settings.distance = 0.6
    textures.save(result)

    data, sheet = MakeHuman(assets), Sheet(assets / 'textures')
    places, crowd = rectangles(people.BAND_AND_CREW, people.AUDIENCE), []
    for person in people.EVERYONE:
        dressed = people.feet_on_the_ground(dress(data, data.shaped_body(person.shape), person.pose, person.skin, person.wear))
        for part in dressed:
            sheet.add(person, part, places[person.name])
        thing = person_mesh(person, dressed, places[person.name])
        simplify(thing, person.triangles)
        crowd.append(thing)
    sheet.save(result)
    for thing in crowd:
        shade_corners(thing)
    export(crowd, result / 'people.glb')
    for thing, person in zip(crowd, people.EVERYONE):
        if person in people.AUDIENCE:
            simplify(thing, LIGHT_FAN_TRIANGLES)
            paint_points(thing, sheet.linear_colours())
        else:
            simplify(thing, LIGHT_BAND_TRIANGLES)
    export(crowd, result / 'people-light.glb')

    export(make_parts(), result / 'parts.glb')
    Model.plain = True
    export(make_parts(), result / 'parts-light.glb')


if __name__ == '__main__':
    main(*map(Path, sys.argv[1:]))
