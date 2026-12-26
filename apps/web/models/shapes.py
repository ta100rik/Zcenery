"""Small building blocks for modelling in Blender. Lengths are metres; as in Blender, z points up and -y is the front.

A model is built from pieces that each have one material name. The page gives those names their real materials.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

DEFAULT_BEVEL = 0.008
TOO_SMALL_FOR_PLAIN = 0.07   # metres
PLAIN_SIDES = 8
THIN = 0.05   # metres; a thin tube is a triangle without ends in a plain model


def turned(degrees_x=0, degrees_y=0, degrees_z=0):
    return Matrix.Rotation(math.radians(degrees_z), 4, 'Z') @ Matrix.Rotation(math.radians(degrees_y), 4, 'Y') \
        @ Matrix.Rotation(math.radians(degrees_x), 4, 'X')


def size_of(mesh):
    corners = [vertex.co for vertex in mesh.verts]
    return [max(c[axis] for c in corners) - min(c[axis] for c in corners) for axis in range(3)]


def material(name):
    return bpy.data.materials.get(name) or bpy.data.materials.new(name)


class Model:
    """Collects pieces and joins them into one object."""

    plain = False   # True makes everything from now on with few triangles: no rounded edges and no small details

    def __init__(self, name):
        self.name = name
        self.pieces = []

    def add(self, mesh, place, material_name, smooth=True):
        """Puts a bmesh in the model. `place` is a position or a whole matrix."""
        matrix = place if isinstance(place, Matrix) else Matrix.Translation(Vector(place))
        mesh.transform(matrix)
        if self.plain and max(size_of(mesh)) < TOO_SMALL_FOR_PLAIN:
            mesh.free()
            return
        data = bpy.data.meshes.new(self.name)
        mesh.to_mesh(data)
        mesh.free()
        data.materials.append(material(material_name))
        if smooth:
            data.shade_smooth()
        piece = bpy.data.objects.new(self.name, data)
        bpy.context.collection.objects.link(piece)
        self.pieces.append(piece)

    def box(self, size, place, material_name, bevel=DEFAULT_BEVEL, steps=2):
        mesh = bmesh.new()
        bmesh.ops.create_cube(mesh, size=1)
        bmesh.ops.scale(mesh, vec=Vector(size), verts=mesh.verts)
        if bevel and not self.plain:
            bmesh.ops.bevel(mesh, geom=mesh.edges[:], offset=min(bevel, min(size) * 0.45), segments=steps, profile=0.5, affect='EDGES')
        self.add(mesh, place, material_name)

    def cylinder(self, radius, length, place, material_name, sides=24, top=None, bevel=0.0):
        """Stands along z, with its middle at `place`. A `top` radius makes it a cone."""
        mesh = bmesh.new()
        thin = self.plain and radius < THIN
        if self.plain:
            sides, bevel = 3 if thin else PLAIN_SIDES, 0
        bmesh.ops.create_cone(mesh, cap_ends=not thin, segments=sides, radius1=radius, radius2=radius if top is None else top, depth=length)
        if bevel:
            rims = [e for e in mesh.edges if abs(e.verts[0].co.z - e.verts[1].co.z) < 1e-6]
            bmesh.ops.bevel(mesh, geom=rims, offset=bevel, segments=2, profile=0.5, affect='EDGES')
        self.add(mesh, place, material_name)

    def tube(self, start, end, radius, material_name, sides=8):
        start, end = Vector(start), Vector(end)
        aim = (end - start).to_track_quat('Z', 'Y').to_matrix().to_4x4()
        self.cylinder(radius, (end - start).length, Matrix.Translation((start + end) / 2) @ aim, material_name, sides)

    def bent_tube(self, points, radius, material_name, sides=8):
        """A tube through all the points, with round bends. Plain models do without: it is only for cables and grips."""
        if self.plain:
            return
        curve = bpy.data.curves.new(self.name, 'CURVE')
        curve.dimensions, curve.bevel_depth, curve.bevel_resolution = '3D', radius, max(0, sides // 4 - 1)
        curve.resolution_u = 6
        spline = curve.splines.new('NURBS')
        spline.points.add(len(points) - 1)
        for point, place in zip(spline.points, points):
            point.co = (*place, 1)
        spline.use_endpoint_u, spline.order_u = True, 3
        helper = bpy.data.objects.new(self.name, curve)
        mesh = bmesh.new()
        mesh.from_mesh(helper.to_mesh())
        self.add(mesh, (0, 0, 0), material_name)
        bpy.data.objects.remove(helper)

    def ball(self, radius, place, material_name, segments=16):
        segments = 5 if self.plain else segments
        mesh = bmesh.new()
        bmesh.ops.create_uvsphere(mesh, u_segments=segments, v_segments=segments // 2, radius=radius)
        self.add(mesh, place, material_name)

    def outline(self, points, depth, place, material_name, bevel=0.01):
        """A flat shape with this outline (x, z), as thick as `depth` along y."""
        mesh = bmesh.new()
        front = mesh.faces.new([mesh.verts.new((x, -depth / 2, z)) for x, z in points])
        pushed = bmesh.ops.extrude_face_region(mesh, geom=[front])
        bmesh.ops.translate(mesh, vec=(0, depth, 0), verts=[v for v in pushed['geom'] if isinstance(v, bmesh.types.BMVert)])
        bmesh.ops.recalc_face_normals(mesh, faces=mesh.faces)
        rims = [e for e in mesh.edges if abs(e.verts[0].co.y - e.verts[1].co.y) < 1e-6]
        if not self.plain:
            bmesh.ops.bevel(mesh, geom=rims, offset=bevel, segments=3, profile=0.5, affect='EDGES')
        self.add(mesh, place, material_name)

    def finish(self):
        """Joins the pieces and gives every face a place on the tiling textures: one tile is one metre."""
        with bpy.context.temp_override(active_object=self.pieces[0], selected_editable_objects=self.pieces):
            bpy.ops.object.join()
        joined = self.pieces[0]
        joined.name = joined.data.name = self.name
        keep_flat_parts_flat(joined)
        project_textures(joined.data)
        return joined


def keep_flat_parts_flat(thing):
    """Large faces keep their straight look beside the rounded edges."""
    weighted = thing.modifiers.new('normals', 'WEIGHTED_NORMAL')
    weighted.keep_sharp = True
    sharp = math.radians(50)
    mesh = bmesh.new()
    mesh.from_mesh(thing.data)
    for edge in mesh.edges:
        edge.smooth = len(edge.link_faces) == 2 and edge.calc_face_angle(0) < sharp
    mesh.to_mesh(thing.data)
    mesh.free()
    with bpy.context.temp_override(object=thing, active_object=thing):
        bpy.ops.object.modifier_apply(modifier='normals')


def project_textures(mesh):
    layer = (mesh.uv_layers.get('UVMap') or mesh.uv_layers.new(name='UVMap')).data
    for face in mesh.polygons:
        axis = max(range(3), key=lambda i: abs(face.normal[i]))
        for corner in face.loop_indices:
            point = mesh.vertices[mesh.loops[corner].vertex_index].co
            layer[corner].uv = [(point.y, point.z), (point.x, point.z), (point.x, point.y)][axis]
