"""Puts a MakeHuman body in a pose: every limb is told which way to point.

Directions are (x, y, z): +x is the person's left, +y is up and +z is where the person looks.
"""
import numpy as np

# The bones of one limb that move as one, and the joint that the limb points to.
LIMBS = {'upperarm': ('upperarm01', 'lowerarm01'), 'forearm': ('lowerarm01', 'wrist'), 'hand': ('wrist', 'finger3-1'),
         'thigh': ('upperleg01', 'lowerleg01'), 'shin': ('lowerleg01', 'foot')}
FINGERS = [f'finger{finger}-{joint}' for finger in range(2, 6) for joint in range(1, 4)]


def turn(axis, angle):
    """The rotation matrix for a turn of `angle` radians around `axis`."""
    x, y, z = np.asarray(axis, float) / np.linalg.norm(axis)
    cross = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return np.eye(3) + np.sin(angle) * cross + (1 - np.cos(angle)) * cross @ cross


def turn_towards(now, wanted):
    """The shortest turn from one direction to another."""
    now, wanted = (np.asarray(v, float) / np.linalg.norm(v) for v in (now, wanted))
    axis = np.cross(now, wanted)
    if np.linalg.norm(axis) < 1e-6:
        return np.eye(3)
    return turn(axis, np.arccos(np.clip(now @ wanted, -1, 1)))


class PosedBones:
    def __init__(self, turns, shifts):
        self.turns, self.shifts = turns, shifts

    def move(self, points, weights):
        """Moves points along with the bones that they hang on."""
        moved = np.einsum('bij,pj->pbi', self.turns, points) + self.shifts
        return (moved * weights[:, :, None]).sum(1)


class Pose:
    """`limbs`: {'upperarm.L': direction, ...}; `bend`: {bone: (axis, degrees)}; `twist`: {limb: degrees};
    `grip`: how far the fingers close, for each hand."""

    def __init__(self, limbs=None, bend=None, twist=None, grip=None):
        self.limbs, self.bend, self.twist, self.grip = limbs or {}, bend or {}, twist or {}, grip or {}

    def __call__(self, data, body):
        joints = {name: body[points].mean(0) for name, points in data.base['joints'].items()}
        bones = data.base['bones']
        number = {bone['name']: i for i, bone in enumerate(bones)}
        turns, shifts = np.tile(np.eye(3), (len(bones), 1, 1)), np.zeros((len(bones), 3))
        done = set()

        def place(name):
            """Places the bone after its parent, so that it moves along."""
            if name in done:
                return
            done.add(name)
            i, parent = number[name], bones[number[name]]['parent']
            before, shift = np.eye(3), np.zeros(3)
            if parent:
                place(parent)
                before, shift = turns[number[parent]], shifts[number[parent]]
            joint = joints[name + '____head']
            turns[i] = self.own_turn(name, joints, before) @ before
            shifts[i] = before @ joint + shift - turns[i] @ joint

        for bone in bones:
            place(bone['name'])
        return PosedBones(turns, shifts)

    def own_turn(self, name, joints, before):
        bone, _, side = name.partition('.')
        result = np.eye(3)
        if name in self.bend:
            axis, degrees = self.bend[name]
            result = turn(axis, np.radians(degrees))
        for limb, (start, end) in LIMBS.items():
            wanted = self.limbs.get(f'{limb}.{side}')
            if bone != start or wanted is None:
                continue
            now = before @ (joints[f'{end}.{side}____head'] - joints[name + '____head'])
            result = turn(wanted, np.radians(self.twist.get(f'{limb}.{side}', 0))) @ turn_towards(now, wanted)
        if bone in FINGERS and side in self.grip:
            result = turn(before @ self.knuckles(joints, side), np.radians(self.grip[side]))
        return result

    @staticmethod
    def knuckles(joints, side):
        """The axis that the fingers close around: across the hand, from the little finger to the index finger."""
        across = joints[f'finger2-1.{side}____head'] - joints[f'finger5-1.{side}____head']
        return across if side == 'R' else -across
