"""Puts the textures of all people on one picture, so that the page draws each person in one go."""
from pathlib import Path

import numpy as np
from PIL import Image

SHEET = 2048
# Where each part's texture stands inside one person's rectangle: left, top, width and height, as parts of it.
PLACES = {'outfits': (0, 0, 0.5, 1), 'skin': (0.5, 0, 0.25, 0.5), 'hair': (0.75, 0, 0.25, 0.5), 'shoes': (0.5, 0.5, 0.25, 0.5),
          'eyebrows': (0.75, 0.5, 0.125, 0.25), 'eyes': (0.875, 0.5, 0.125, 0.25)}
EDGE = 2      # pixels between neighbours, or they would bleed into each other from far away


def rectangles(people, audience):
    """Every person's rectangle on the sheet, in pixels: large ones for the band and the crew."""
    large = [(column * 1024, row * 512, 1024, 512) for row in range(3) for column in range(2)]
    small = [(column * 512, 1536, 512, 256) for column in range(4)]
    return dict(zip([p.name for p in people], large)) | dict(zip([p.name for p in audience], small))


def place_of(part, rectangle):
    left, top, width, height = rectangle
    x, y, w, h = PLACES[part.kind]
    return [round(v) for v in (left + x * width, top + y * height, w * width, h * height)]


def uvs_on_sheet(part, rectangle):
    x, y, w, h = place_of(part, rectangle)
    uvs = np.clip(part.uvs, 0, 1)
    across = (x + EDGE + uvs[:, 0] * (w - 2 * EDGE)) / SHEET
    down = (y + EDGE + (1 - uvs[:, 1]) * (h - 2 * EDGE)) / SHEET
    return np.stack([across, 1 - down], 1)


class Sheet:
    def __init__(self, textures: Path):
        self.textures = textures
        self.colour = Image.new('RGBA', (SHEET, SHEET), (60, 50, 45, 255))
        self.bumps = Image.new('RGB', (SHEET, SHEET), (128, 128, 255))

    def add(self, person, part, rectangle):
        x, y, width, height = place_of(part, rectangle)
        picture = Image.open(self.textures / part.texture).convert('RGBA').resize((width, height), Image.LANCZOS)
        dye = {'outfits': person.dye, 'hair': person.hair_dye}.get(part.kind, (1, 1, 1))
        if part.kind not in ('hair', 'eyebrows'):
            picture.putalpha(255)
        self.colour.paste(dyed(picture, dye), (x, y))
        if part.normal_texture:
            self.bumps.paste(Image.open(self.textures / part.normal_texture).convert('RGB').resize((width, height), Image.LANCZOS), (x, y))

    def linear_colours(self):
        """The sheet as rows of red, green and blue from 0 to 1, in amounts of light; slightly blurred to skip details."""
        return (np.asarray(self.colour.convert('RGB').resize((SHEET // 8, SHEET // 8), Image.BOX)) / 255) ** 2.2

    def save(self, folder: Path):
        self.colour.save(folder / 'people-colour.webp', quality=78, method=6)
        self.bumps.resize((SHEET // 2, SHEET // 2), Image.LANCZOS).save(folder / 'people-bumps.webp', quality=70, method=6)


def dyed(picture, dye):
    pixels = np.asarray(picture).astype(float)
    pixels[..., :3] = np.clip(pixels[..., :3] * dye, 0, 255)
    return Image.fromarray(pixels.astype(np.uint8))
