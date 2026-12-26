"""Who is at the show: the band, the crew and the audience, with their bodies, clothes and poses.

Directions are seen from the person: +x is their left, +y is up, +z is where they look.
"""
from dataclasses import dataclass, field

import numpy as np

from pose import Pose

MAN, WOMAN = 'male', 'female'


@dataclass
class Person:
    name: str
    sex: str
    skin: str
    outfit: str
    hair: str
    pose: Pose
    shoes: str = 'shoes02'
    dye: tuple = (1, 1, 1)            # the clothes' own colours are multiplied by this
    hair_dye: tuple = (1, 1, 1)
    build: str = 'averagemuscle-averageweight'
    triangles: int = 9000
    shape: dict = field(init=False)

    def __post_init__(self):
        origin = self.skin.split('_')[1]
        self.shape = {f'macrodetails/{origin}-{self.sex}-young': 1, f'macrodetails/universal-{self.sex}-young-{self.build}': 1}

    @property
    def wear(self):
        return [('outfits', self.outfit), ('hair', self.hair), ('shoes', self.shoes), ('eyebrows', 'eyebrow001'), ('eyes', 'brown')]


def standing(apart=0.12, **more):
    """Legs a little apart, arms down; `more` replaces or adds to that."""
    limbs = {'thigh.L': (apart, -1, 0.04), 'thigh.R': (-apart, -1, 0.04), 'shin.L': (apart * 0.5, -1, -0.08), 'shin.R': (-apart * 0.5, -1, -0.08),
             'upperarm.L': (0.22, -1, 0), 'forearm.L': (0.08, -1, 0.25), 'upperarm.R': (-0.22, -1, 0), 'forearm.R': (-0.08, -1, 0.25)}
    limbs.update(more.pop('limbs', {}))
    return Pose(limbs, **more)


def lean(degrees, sideways=0):
    """Bends the back forward, spread over the spine."""
    return {bone: ((1, 0, sideways), degrees / 3) for bone in ('spine04', 'spine03', 'spine02')}


SINGING = standing(0.2, limbs={'upperarm.R': (-0.55, -0.75, 0.45), 'forearm.R': (0.72, 0.62, 0.42), 'hand.R': (0.75, 0.55, 0.1),
                               'upperarm.L': (0.75, 0.75, 0.15), 'forearm.L': (0.3, 1, 0.2), 'hand.L': (0.2, 1, 0.1)},
                   bend={**lean(-6), 'head': ((1, 0, 0), -8)}, grip={'R': 70, 'L': 15})
# The guitar hangs in front of the belly with its neck to the left and up; see `hands` in site/stage/scenery.mjs.
PLAYING = standing(0.2, limbs={'upperarm.L': (0.5, -0.8, 0.2), 'forearm.L': (0.35, 0.35, 0.85), 'hand.L': (-0.1, 0.7, 0.4),
                               'upperarm.R': (-0.45, -0.85, -0.12), 'forearm.R': (0.55, -0.25, 0.75), 'hand.R': (0.75, -0.5, 0.25),
                               'shin.L': (0.04, -1, -0.2)},
                   bend={**lean(6), 'neck01': ((1, 0.5, 0), 12), 'head': ((1, 0.6, 0), 10)}, grip={'L': 55, 'R': 40})
MIXING = standing(0.13, limbs={'upperarm.L': (0.3, -0.85, 0.35), 'forearm.L': (0.0, -0.25, 1), 'hand.L': (0, -0.25, 1),
                               'upperarm.R': (-0.55, 0.85, 0.25), 'forearm.R': (0.05, 1, 0.25), 'hand.R': (0.1, 1, 0.1)},
                  bend={**lean(8), 'head': ((1, 0, 0), 8)}, grip={'L': 25, 'R': 10})
TYPING = standing(0.12, limbs={'upperarm.L': (0.12, -0.9, 0.35), 'forearm.L': (-0.18, -0.12, 1), 'hand.L': (-0.1, -0.2, 1),
                               'upperarm.R': (-0.12, -0.9, 0.35), 'forearm.R': (0.18, -0.12, 1), 'hand.R': (0.1, -0.2, 1)},
                  bend={**lean(10), 'neck01': ((1, 0, 0), 12)}, grip={'L': 25, 'R': 25})
WATCHING = standing(0.14, limbs={'upperarm.L': (0.3, -0.9, 0.3), 'forearm.L': (-0.85, 0.25, 0.45), 'hand.L': (-0.9, 0.2, 0.2),
                                 'upperarm.R': (-0.3, -0.9, 0.25), 'forearm.R': (0.85, 0.12, 0.5), 'hand.R': (0.9, 0.2, 0.1),
                                 'shin.L': (0.12, -1, -0.02)},
                    bend={'neck01': ((0.3, 1, 0), 14)}, grip={'L': 30, 'R': 30})
ARMS_UP = standing(0.1, limbs={'upperarm.L': (0.45, 1, 0.25), 'forearm.L': (0.12, 1, 0.12), 'hand.L': (0, 1, 0.1),
                               'upperarm.R': (-0.4, 1, 0.3), 'forearm.R': (-0.2, 1, 0.05), 'hand.R': (0, 1, 0.1)},
                   bend={'head': ((1, 0, 0), -10)}, grip={'L': 15, 'R': 20})
FIST_UP = standing(0.12, limbs={'upperarm.R': (-0.35, 1, 0.3), 'forearm.R': (0.1, 1, 0.1), 'hand.R': (0, 1, 0)},
                   bend={'head': ((1, 0, 0), -8)}, grip={'R': 80, 'L': 25})
CLAPPING = standing(0.12, limbs={'upperarm.L': (0.35, -0.3, 0.8), 'forearm.L': (-0.75, 0.65, 0.4), 'hand.L': (-0.5, 0.8, 0.2),
                                 'upperarm.R': (-0.35, -0.3, 0.8), 'forearm.R': (0.75, 0.65, 0.4), 'hand.R': (0.5, 0.8, 0.2)},
                    bend={'head': ((1, 0, 0), -6)})
LISTENING = standing(0.12, limbs={'shin.R': (-0.02, -1, -0.2)}, bend={'head': ((1, 0.3, 0), -5)}, grip={'L': 30, 'R': 30})

BAND_AND_CREW = [
    Person('singer', WOMAN, 'young_african_female', 'female_elegantsuit01', 'afro01', SINGING, dye=(1.0, 0.9, 0.85), triangles=14000),
    Person('guitarist', MAN, 'young_caucasian_male', 'male_casualsuit03', 'short01', PLAYING, triangles=12000),
    Person('bassist', WOMAN, 'young_asian_female', 'female_casualsuit02', 'ponytail01', PLAYING, dye=(0.35, 0.35, 0.4), triangles=12000),
    Person('dj', MAN, 'young_asian_male', 'male_casualsuit01', 'short04', MIXING, dye=(0.5, 0.5, 0.55), triangles=11000),
    Person('technician', MAN, 'young_caucasian_male2', 'male_casualsuit06', 'short03', TYPING, dye=(0.16, 0.16, 0.18), triangles=12000),
    Person('stage-manager', WOMAN, 'young_caucasian_female', 'female_casualsuit01', 'braid01', WATCHING, dye=(0.2, 0.2, 0.24), triangles=12000),
]
AUDIENCE = [
    Person('fan-arms-up', WOMAN, 'young_caucasian_female2', 'female_casualsuit02', 'long01', ARMS_UP, dye=(0.5, 0.3, 0.32), triangles=2600),
    Person('fan-fist-up', MAN, 'young_african_male', 'male_casualsuit05', 'short02', FIST_UP, triangles=2600),
    Person('fan-clapping', MAN, 'young_caucasian_male', 'male_casualsuit04', 'short02', CLAPPING, dye=(0.6, 0.6, 0.6), triangles=2600),
    Person('fan-listening', WOMAN, 'young_asian_female', 'female_casualsuit01', 'bob02', LISTENING, dye=(0.45, 0.42, 0.4), hair_dye=(0.3, 0.2, 0.15), triangles=2600),
]
EVERYONE = BAND_AND_CREW + AUDIENCE


def feet_on_the_ground(parts):
    lowest = min(part.points[np.unique(np.concatenate(part.faces)), 1].min() for part in parts)
    for part in parts:
        part.points = part.points - (0, lowest, 0)
    return parts
