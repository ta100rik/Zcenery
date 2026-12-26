"""Makes the repeating surface textures: a roughness and a bump picture, some with a colour, that join up at the edges.

One tile covers one metre, except the stage deck and the floor (see TILE_METRES in site/stage/materials.mjs).
"""
from pathlib import Path

import numpy as np
from PIL import Image

SIZE = 512
random = np.random.default_rng(7)     # the same textures on every run
down, across = np.mgrid[0:SIZE, 0:SIZE] / SIZE


def noise(finest, coarsest=1.0, stretch=(1, 1)):
    """Repeating noise from 0 to 1. `finest` and `coarsest` are the numbers of waves in one tile."""
    waves_down, waves_across = np.meshgrid(np.fft.fftfreq(SIZE, 1 / SIZE) * stretch[0], np.fft.fftfreq(SIZE, 1 / SIZE) * stretch[1], indexing='ij')
    waves = np.hypot(waves_down, waves_across)
    strength = np.where(waves >= coarsest, 1 / np.maximum(waves, 1), 0) * np.exp(-(waves / finest) ** 2)
    field = np.fft.ifft2(np.fft.fft2(random.standard_normal((SIZE, SIZE))) * strength).real
    low, high = np.percentile(field, [1, 99])
    return np.clip((field - low) / (high - low), 0, 1)


def scratches(count, longest, darkest=1.0):
    """Thin straight lines in random directions, wrapped around the edges."""
    field = np.zeros((SIZE, SIZE))
    for _ in range(count):
        angle, length = random.uniform(0, np.pi), random.integers(longest // 5, longest)
        steps = np.arange(length)
        y = (random.integers(SIZE) + steps * np.sin(angle)).astype(int) % SIZE
        x = (random.integers(SIZE) + steps * np.cos(angle)).astype(int) % SIZE
        field[y, x] = random.uniform(0.3, darkest)
    return field


def honeycomb(columns):
    """How far every point is from the middle of its cell, 0 to 1, in a repeating pattern of cells."""
    rows = round(columns / np.sqrt(3))
    distances = []
    for shift in (0, 0.5):
        y, x = (down * rows + shift) % 1 - 0.5, (across * columns + shift) % 1 - 0.5
        distances.append(np.hypot(y * np.sqrt(3), x))
    return np.clip(np.minimum(*distances) / 0.58, 0, 1)


def bumps(height, depth):
    """The picture that tells the light which way each point of the surface leans."""
    lean_x = (np.roll(height, 1, 1) - np.roll(height, -1, 1)) * depth
    lean_y = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * depth
    direction = np.dstack([lean_x, lean_y, np.ones_like(height)])
    return direction / np.linalg.norm(direction, axis=2, keepdims=True) * 0.5 + 0.5


def grey(value):
    return np.dstack([value] * 3)


def deck():
    """Black stage plates of one by one metre on a tile of two: anti-slip pattern, seams, scuffs and tape marks."""
    gap = np.clip((np.maximum(np.abs((down * 2) % 1 - 0.5), np.abs((across * 2) % 1 - 0.5)) - 0.492) / 0.008, 0, 1)
    grip = np.clip(1.3 - honeycomb(64) * 1.6, 0, 1)
    scuffs = np.clip(noise(20) * 1.6 - 0.7, 0, 1)
    marks = scratches(140, 220)
    colour = 0.2 + 0.07 * noise(60) + 0.10 * scuffs + 0.10 * marks - 0.14 * gap
    roughness = 0.52 + 0.2 * noise(16) - 0.2 * scuffs + 0.1 * grip + 0.3 * gap
    return grey(colour), roughness, bumps(grip * 0.35 - gap * 2 + noise(120, 30) * 0.2, 1.4)


def floor():
    """Polished concrete, with worn and shinier patches."""
    worn, fine = noise(6), noise(200, 12)
    colour = 0.24 + 0.1 * worn + 0.07 * fine + 0.04 * scratches(60, 300)
    return np.dstack([colour, colour * 1.0, colour * 1.03]), 0.38 + 0.35 * worn + 0.12 * fine, bumps(fine * 0.6 + worn * 0.4, 1.2)


def metal():
    """Brushed aluminium with small scratches."""
    brushed = noise(250, 4, stretch=(1, 0.06))
    marks = scratches(160, 120)
    return grey(0.78 + 0.12 * brushed + 0.1 * marks), 0.24 + 0.26 * brushed + 0.25 * noise(10), bumps(brushed * 0.5 + marks * 0.8, 0.5)


def paint():
    """The speckled paint of speakers and lamps."""
    grain = noise(220, 40)
    return grey(0.72 + 0.28 * noise(30)), 0.5 + 0.25 * grain, bumps(grain, 1.6)


def grille():
    """Steel plate with round holes."""
    hole = np.clip((0.62 - honeycomb(72)) * 8, 0, 1)
    return grey(0.75 * (1 - hole) + 0.03), 0.45 + 0.5 * hole, bumps(1 - hole, 2.0)


def laminate():
    """The dimpled plastic of a flight case, scratched by the road."""
    dimple, marks = honeycomb(56), scratches(60, 90, 0.7)
    return grey(0.7 + 0.12 * noise(12) + 0.15 * marks), 0.34 + 0.2 * noise(20) + 0.3 * marks, bumps(dimple * 0.7 - marks * 0.3, 1.2)


def cloth():
    """Woven black stage cloth, in soft folds."""
    weave = 0.5 + 0.25 * np.sin(across * np.pi * 2 * 128) * np.sign(np.sin(down * np.pi * 2 * 64)) + 0.25 * np.sin(down * np.pi * 2 * 128)
    folds = 0.5 + 0.5 * np.sin(across * np.pi * 2 * 6 + 1.5 * np.sin(across * np.pi * 2 * 2))
    return grey(0.6 + 0.2 * folds + 0.1 * weave), 0.85 + 0.1 * weave, bumps(weave * 0.2 + folds * 9, 1.0)


ALL = {'deck': deck, 'floor': floor, 'metal': metal, 'paint': paint, 'grille': grille, 'laminate': laminate, 'cloth': cloth}
WITH_COLOUR = {'deck', 'floor', 'grille'}     # the others get one plain colour in site/stage/materials.mjs
SMALLER_TILE = {'grille'}                     # a quarter of the pattern repeats just as well


def save(folder: Path):
    for name, make in ALL.items():
        colour, roughness, bump = make()
        pictures = {'roughness': (grey(roughness), 60), 'bumps': (bump, 72)}
        if name in WITH_COLOUR:
            pictures['colour'] = (colour, 70)
        size = SIZE // 2 if name in SMALLER_TILE else SIZE
        for part, (picture, quality) in pictures.items():
            pixels = (np.clip(picture[:size, :size], 0, 1) * 255).astype(np.uint8)
            Image.fromarray(pixels).save(folder / f'{name}-{part}.webp', quality=quality, method=6)
