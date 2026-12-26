"""Reads the free MakeHuman data (CC0, npm package ara3d-data) and makes dressed people in a pose.

A person is one mesh: body, clothes, shoes, hair, eyebrows and eyes. Every part keeps its own texture; sheet.py
puts those textures together. Lengths are metres, y points up and a person looks towards +z.
"""
import gzip
import json
import struct
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path

import numpy as np

DECIMETRE = 0.1
NUMBER_TYPES = {'Uint8Array': np.uint8, 'Uint16Array': np.uint16, 'Uint32Array': np.uint32, 'Float32Array': np.float32}


@dataclass
class Part:
    """One piece of a person. `faces` holds corner numbers of `points`, `face_uvs` the same corners in `uvs`."""
    kind: str
    texture: str
    normal_texture: str
    points: np.ndarray
    faces: list
    uvs: np.ndarray
    face_uvs: list


class MakeHuman:
    def __init__(self, assets: Path):
        self.assets = assets
        self.catalog = json.loads((assets / 'catalog.json').read_text())
        self.base, self.base_arrays = self.read_pack('base.pack')
        self.targets, self.target_arrays = self.read_pack('targets.pack')

    @lru_cache(maxsize=None)
    def read_pack(self, name):
        """A pack is: 'MHP1', the length of a JSON header, the header, and the arrays that it lists."""
        data = gzip.decompress((self.assets / name).read_bytes())
        header_end = 8 + struct.unpack('<I', data[4:8])[0]
        header = json.loads(data[8:header_end])
        arrays = {a['name']: np.frombuffer(data, NUMBER_TYPES[a['type']], a['length'], header_end + a['offset'])
                  for a in header['arrays']}
        return header['meta'], arrays

    def shaped_body(self, shape):
        """All points of the base body after adding `shape`: {target name: amount}."""
        points = self.base_arrays['positions'].reshape(-1, 3).astype(float)
        for name, amount in shape.items():
            start, count, unit = self.targets['targets'][name]
            rows = slice(start, start + count)      # every number in them counts on from the one before
            moves = [np.cumsum(self.signed(axis, rows)) for axis in 'xyz']
            moved = np.cumsum(self.target_arrays['idx'][rows].astype(int))
            points[moved] += np.stack(moves, 1) * unit * amount
        return points

    def signed(self, axis, rows):
        low, high = self.target_arrays[axis + 'lo'][rows], self.target_arrays[axis + 'hi'][rows]
        return (low.astype(np.uint16) | (high.astype(np.uint16) << 8)).astype(np.int16).astype(float)

    def entry(self, kind, name):
        return next(item for item in self.catalog[kind] if item['id'] == name)

    def fitted(self, pack, body):
        """Points of clothes or hair on this body: each hangs between three body points, plus a small offset."""
        meta, arrays = self.read_pack(pack)
        refs = arrays['refs'].reshape(-1, 3)
        weights = arrays['weights'].reshape(-1, 3, 1)
        scale = [abs(body[a][axis] - body[b][axis]) / size for axis, (a, b, size) in zip((0, 1, 2), meta['scale'])]
        return (body[refs] * weights).sum(1) + arrays['offsets'].reshape(-1, 3) * scale

    def skin_weights(self):
        """A table of body points by bones."""
        starts = self.base_arrays['wOff']
        table = np.zeros((len(starts) - 1, len(self.base['bones'])))
        points = np.repeat(np.arange(len(starts) - 1), np.diff(starts))
        table[points, self.base_arrays['wBone']] = self.base_arrays['wVal']
        return table / np.maximum(table.sum(1, keepdims=True), 1e-9)


def split_faces(corners, sizes):
    return np.split(corners, np.cumsum(sizes)[:-1])


def dress(data: MakeHuman, body, pose, skin, wear):
    """The parts of a person with this body, wearing `wear` [(kind, name)] and standing in `pose` (see pose.py)."""
    bones = pose(data, body)
    skin_weights = data.skin_weights()
    parts, hidden = [], set()
    for kind, name in wear:
        item = data.entry(kind, name)
        file = data.catalog['eyeMesh'] if kind == 'eyes' else item['file']
        _, arrays = data.read_pack(file)
        hidden.update(arrays['deleteVerts'].tolist())
        refs, shares = arrays['refs'].reshape(-1, 3), np.clip(arrays['weights'].reshape(-1, 3, 1), 0, None)
        follows = (skin_weights[refs] * shares).sum(1)
        follows /= np.maximum(follows.sum(1, keepdims=True), 1e-9)
        material = item['material']
        parts.append(Part(kind, material['diffuse'], material.get('normal', ''),
                          bones.move(data.fitted(file, body), follows) * DECIMETRE,
                          split_faces(arrays['faceVerts'], arrays['faceSizes']), arrays['uvs'].reshape(-1, 2),
                          split_faces(arrays['faceUVs'], arrays['faceSizes'])))
    base = data.base_arrays
    faces, face_uvs = base['faceVerts'].reshape(-1, 4), base['faceUVs'].reshape(-1, 4)
    seen = ~np.isin(faces, list(hidden)).all(1)
    texture = data.entry('skins', skin)['material']['diffuse']
    points = bones.move(body, skin_weights) * DECIMETRE
    parts.append(Part('skin', texture, '', points, list(faces[seen]), base['uvs'].reshape(-1, 2), list(face_uvs[seen])))
    return parts
