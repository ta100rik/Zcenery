"""The things on and behind the stage, modelled piece by piece. Every function returns one Blender object.

Material names: metal (bright aluminium), dark (painted steel), plastic, rubber, cloth, grille, case (flight case
laminate), wood, lacquer (a shiny instrument), glass, screen, and lights: green, amber, blue.
"""
import math

from mathutils import Matrix

from shapes import Model, turned

LIGHTS = ['green', 'green', 'amber', 'blue']


def truss():
    """One metre of square truss along x. The page puts these end to end."""
    model, half = Model('truss'), 0.145
    corners = [(half, half), (half, -half), (-half, -half), (-half, half)]
    for i, (y, z) in enumerate(corners):
        next_y, next_z = corners[(i + 1) % 4]
        model.tube((-0.5, y, z), (0.5, y, z), 0.025, 'metal', 12)
        model.tube((-0.5, y, z), (0, next_y, next_z), 0.011, 'metal', 6)
        model.tube((0, next_y, next_z), (0.5, y, z), 0.011, 'metal', 6)
        for x in (-0.485, 0.485):
            model.cylinder(0.034, 0.03, Matrix.Translation((x, y, z)) @ turned(0, 90), 'metal', 12)
    return model.finish()


def lamp_base():
    """The part of a moving head that stays put, with the clamp around the truss above it."""
    model = Model('lamp-base')
    model.box((0.3, 0.24, 0.09), (0, 0, 0.3), 'plastic', 0.02, 3)
    model.box((0.1, 0.012, 0.035), (0, -0.121, 0.3), 'screen', 0.003)
    for x in (-0.08, 0.08):
        model.box((0.03, 0.05, 0.05), (x, 0, 0.37), 'metal')
        model.cylinder(0.042, 0.03, Matrix.Translation((x, 0, 0.42)) @ turned(0, 90), 'metal', 16, bevel=0.004)
    for x in (-0.151, 0.151):
        model.bent_tube([(x, -0.07, 0.3), (x * 1.18, -0.07, 0.3), (x * 1.18, 0.07, 0.3), (x, 0.07, 0.3)], 0.008, 'rubber')
    return model.finish()


def lamp_yoke():
    """The fork that turns around under the base."""
    model = Model('lamp-yoke')
    model.cylinder(0.085, 0.03, (0, 0, 0.245), 'dark', 32, bevel=0.004)
    model.box((0.35, 0.12, 0.05), (0, 0, 0.21), 'plastic', 0.018, 3)
    for x in (-0.155, 0.155):
        model.box((0.045, 0.12, 0.26), (x, 0, 0.09), 'plastic', 0.018, 3)
        model.cylinder(0.05, 0.05, Matrix.Translation((x, 0, 0)) @ turned(0, 90), 'plastic', 32, bevel=0.008)
    return model.finish()


def lamp_head():
    """The head, which shines along -z."""
    model = Model('lamp-head')
    model.cylinder(0.118, 0.2, (0, 0, 0.0), 'plastic', 40, top=0.105, bevel=0.012)
    model.cylinder(0.095, 0.09, (0, 0, 0.135), 'plastic', 40, top=0.07, bevel=0.015)
    for i in range(12):
        model.box((0.006, 0.02, 0.07), Matrix.Rotation(i * math.tau / 12, 4, 'Z') @ Matrix.Translation((0, 0.092, 0.135)), 'dark', 0.002, 1)
    model.cylinder(0.126, 0.035, (0, 0, -0.105), 'dark', 40, bevel=0.006)
    model.cylinder(0.108, 0.02, (0, 0, -0.118), 'rubber', 40)
    return model.finish()


def lamp_lens():
    """The glass in front of the light: this part glows in the colour of the beam."""
    model = Model('lamp-lens')
    model.ball(0.1, Matrix.Translation((0, 0, -0.122)) @ Matrix.Diagonal((1, 1, 0.18, 1)), 'lens', 24)
    return model.finish()


def speaker():
    """Two bass speakers with a full-range speaker on top."""
    model = Model('speaker')
    for z in (0.35, 1.05):
        model.box((1.1, 0.8, 0.68), (0, 0, z), 'wood', 0.02, 3)
        model.box((1.02, 0.02, 0.6), (0, -0.4, z), 'grille', 0.008)
        for x in (-0.556, 0.556):
            model.box((0.012, 0.22, 0.12), (x, 0.05, z + 0.1), 'rubber', 0.005)
    model.box((0.75, 0.55, 0.6), (0, -0.08, 1.7), 'wood', 0.03, 3)
    model.box((0.68, 0.02, 0.53), (0, -0.355, 1.7), 'grille', 0.008)
    for x in (-0.45, 0.45):
        for y in (-0.3, 0.3):
            model.cylinder(0.03, 0.02, (x, y, 0.01), 'rubber', 12)
    return model.finish()


def line_array():
    """Six curved speakers that hang from the truss."""
    model = Model('line-array')
    lean, y, z = 0, 0, 0
    model.box((0.95, 0.6, 0.06), (0, 0, 0.12), 'metal')
    for x in (-0.4, 0.4):
        model.tube((x, 0, 0.12), (x * 0.4, 0, 0.75), 0.008, 'metal')
    for _ in range(6):
        place = Matrix.Translation((0, y, z)) @ turned(lean)
        model.box((0.95, 0.5, 0.27), place @ Matrix.Translation((0, 0, -0.14)), 'wood', 0.018, 3)
        model.box((0.9, 0.015, 0.23), place @ Matrix.Translation((0, -0.25, -0.14)), 'grille', 0.006)
        for x in (-0.482, 0.482):
            model.box((0.012, 0.3, 0.06), place @ Matrix.Translation((x, 0, -0.14)), 'metal', 0.004)
        y, z = y + 0.29 * math.sin(math.radians(lean)), z - 0.29 * math.cos(math.radians(lean))
        lean += 4
    return model.finish()


def monitor():
    """The wedge in front of a musician."""
    model = Model('monitor')
    outline = [(-0.24, 0), (0.24, 0), (0.24, 0.1), (0.02, 0.36), (-0.24, 0.36)]
    model.outline(outline, 0.62, turned(0, 0, 90), 'wood', 0.012)
    lean = math.degrees(math.atan2(0.26, 0.22))
    model.box((0.56, 0.3, 0.015), Matrix.Translation((0, 0.13, 0.232)) @ turned(-lean), 'grille', 0.005)
    return model.finish()


def laptop_pieces(model, place, brightness='screen'):
    model.box((0.36, 0.25, 0.018), place, 'metal', 0.007, 3)
    model.box((0.31, 0.11, 0.004), place @ Matrix.Translation((0, 0.04, 0.01)), 'rubber', 0.002)
    lid = place @ Matrix.Translation((0, 0.12, 0.008)) @ turned(-18)
    model.box((0.36, 0.012, 0.25), lid @ Matrix.Translation((0, 0.006, 0.125)), 'metal', 0.005, 3)
    model.box((0.335, 0.004, 0.222), lid @ Matrix.Translation((0, -0.002, 0.128)), brightness, 0.0)


def booth():
    """The DJ's table, with two decks, a mixer and a laptop. The DJ stands behind it, on the +y side."""
    model = Model('booth')
    model.box((1.9, 0.72, 0.05), (0, 0, 0.93), 'plastic', 0.015, 3)
    model.box((1.84, 0.03, 0.9), (0, -0.32, 0.46), 'dark', 0.012)
    for x in (-0.9, 0.9):
        model.box((0.04, 0.6, 0.9), (x, 0, 0.46), 'dark', 0.01)
        model.tube((x * 1.045, -0.34, 0.02), (x * 1.045, -0.34, 0.93), 0.018, 'metal', 12)
    model.box((1.8, 0.012, 0.03), (0, -0.342, 0.8), 'blue', 0.003)
    for side in (-1, 1):
        deck_player(model, side * 0.5)
    mixer(model)
    laptop_pieces(model, Matrix.Translation((0.62, 0.02, 1.13)) @ turned(0, 0, 160))
    model.box((0.3, 0.22, 0.012), (0.62, 0.02, 1.112), 'metal')
    for x in (0.5, 0.74):
        model.tube((x, 0.02, 0.96), (x, 0.02, 1.11), 0.01, 'metal')
    return model.finish()


def deck_player(model, x):
    model.box((0.33, 0.42, 0.09), (x, 0.08, 1.0), 'plastic', 0.012, 3)
    model.cylinder(0.105, 0.022, (x, 0.13, 1.055), 'metal', 48, bevel=0.005)
    model.cylinder(0.085, 0.008, (x, 0.13, 1.069), 'rubber', 48)
    model.box((0.16, 0.09, 0.004), Matrix.Translation((x, -0.06, 1.052)), 'screen', 0.001)
    for i in range(6):
        model.box((0.03, 0.018, 0.008), (x - 0.11 + i * 0.044, 0.265, 1.048), LIGHTS[i % 4], 0.002)


def mixer(model):
    model.box((0.3, 0.4, 0.1), (0, 0.08, 1.005), 'dark', 0.01, 3)
    for column in range(4):
        x = -0.105 + column * 0.07
        for row in range(4):
            model.cylinder(0.011, 0.022, (x, -0.06 + row * 0.05, 1.066), 'metal', 16, top=0.009, bevel=0.002)
        model.box((0.006, 0.09, 0.003), (x, 0.2, 1.056), 'rubber', 0)
        model.box((0.022, 0.014, 0.016), (x, 0.17 + column * 0.018, 1.064), 'metal', 0.004)


def flight_case():
    """A road case on wheels, 1.2 metres wide."""
    model, (width, depth, height) = Model('flight-case'), (1.2, 0.76, 0.78)
    low, middle = 0.14, 0.14 + height / 2
    model.box((width, depth, height), (0, 0, middle), 'case', 0.004, 1)
    x, y, top = width / 2, depth / 2, low + height
    for sx in (-1, 1):
        for sy in (-1, 1):
            model.box((0.045, 0.045, height), (sx * (x - 0.018), sy * (y - 0.018), middle), 'metal', 0.006)
            for z in (low, top):
                model.ball(0.045, (sx * (x - 0.012), sy * (y - 0.012), z), 'metal', 14)
            model.cylinder(0.05, 0.035, Matrix.Translation((sx * (x - 0.12), sy * (y - 0.12), 0.05)) @ turned(0, 90), 'rubber', 24, bevel=0.006)
            model.box((0.06, 0.09, 0.03), (sx * (x - 0.12), sy * (y - 0.12), 0.12), 'metal', 0.006)
        for z in (low, top, top - 0.24):
            model.box((0.045, depth, 0.045 if z != top - 0.24 else 0.06), (sx * (x - 0.018), 0, z), 'metal', 0.006)
        model.box((0.02, 0.2, 0.14), (sx * x, 0, middle), 'dark', 0.006)
        model.bent_tube([(sx * (x + 0.012), -0.06, middle), (sx * (x + 0.05), -0.05, middle), (sx * (x + 0.05), 0.05, middle), (sx * (x + 0.012), 0.06, middle)], 0.01, 'rubber')
    for sy in (-1, 1):
        for z in (low, top, top - 0.24):
            model.box((width, 0.045, 0.045 if z != top - 0.24 else 0.06), (0, sy * (y - 0.018), z), 'metal', 0.006)
        for place in (-0.35, 0.35):
            model.box((0.11, 0.016, 0.11), (place, sy * (y + 0.002), top - 0.24), 'metal', 0.005)
            model.box((0.05, 0.02, 0.018), (place, sy * (y + 0.012), top - 0.24), 'dark', 0.004)
    return model.finish()


def rack():
    """A dimmer rack. Its front, with the status lights, looks towards the crew (+y)."""
    model, height = Model('rack'), 1.9
    model.box((0.8, 0.66, height - 0.12), (0, 0, height / 2 + 0.04), 'dark', 0.012, 3)
    for x in (-0.35, 0.35):
        model.box((0.05, 0.04, height - 0.2), (x, 0.33, height / 2 + 0.04), 'metal', 0.005)
        for y in (-0.24, 0.24):
            model.cylinder(0.05, 0.035, Matrix.Translation((x, y, 0.05)) @ turned(0, 90), 'rubber', 24, bevel=0.006)
    for unit in range(9):
        rack_unit(model, unit, 0.32 + unit * 0.18)
    return model.finish()


def rack_unit(model, number, z):
    model.box((0.62, 0.025, 0.165), (0, 0.335, z), 'plastic', 0.006)
    for x in (-0.28, 0.28):
        model.bent_tube([(x, 0.345, z - 0.05), (x, 0.385, z - 0.045), (x, 0.385, z + 0.045), (x, 0.345, z + 0.05)], 0.006, 'metal')
    if number % 3 == 2:
        for i in range(10):
            model.box((0.035, 0.008, 0.1), (-0.21 + i * 0.047, 0.35, z), 'dark', 0.002, 1)
        return
    for i in range(12):
        model.box((0.016, 0.01, 0.016), (-0.2 + i * 0.032, 0.35, z + 0.04), LIGHTS[(i * 7 + number * 3) % 4], 0.002, 1)
        model.box((0.02, 0.012, 0.035), (-0.2 + i * 0.032, 0.35, z - 0.025), 'rubber', 0.003, 1)
    model.box((0.07, 0.006, 0.045), (0.225, 0.35, z + 0.02), 'screen', 0.002, 1)


def wall_back():
    """One panel of the LED wall, one metre square, from behind: open strips that you can look through, a power box and a cable."""
    model = Model('wall-back')
    for edge in (-0.485, 0.485):
        model.box((1, 0.05, 0.03), (0, 0, edge), 'dark', 0.006)
        model.box((0.03, 0.05, 1), (edge, 0, 0), 'dark', 0.006)
    for i in range(1, 8):
        model.box((0.95, 0.018, 0.01), (0, -0.012, -0.485 + i * 0.97 / 8), 'dark', 0.002, 1)
    model.box((0.03, 0.035, 0.95), (0, 0.01, 0), 'dark', 0.006)
    model.box((0.17, 0.06, 0.2), (0, 0.035, 0.3), 'dark', 0.01, 3)
    model.box((0.03, 0.006, 0.015), (0.04, 0.067, 0.35), 'green', 0.002, 1)
    model.bent_tube([(-0.03, 0.04, 0.2), (-0.03, 0.07, 0.05), (0.03, 0.06, -0.25), (0.03, 0.03, -0.5)], 0.008, 'rubber')
    return model.finish()


def crew_desk():
    """A case with the crew's laptop, a second screen and a small mixing desk. The crew stands on the +y side."""
    model = Model('crew-desk')
    model.box((1.7, 0.75, 0.05), (0, 0, 0.93), 'wood', 0.012, 3)
    for x in (-0.78, 0.78):
        for y in (-0.3, 0.3):
            model.tube((x, y, 0), (x, y, 0.92), 0.02, 'metal', 12)
        model.tube((x, -0.3, 0.2), (x, 0.3, 0.2), 0.015, 'metal', 12)
    laptop_pieces(model, Matrix.Translation((-0.3, 0.08, 0.966)) @ turned(0, 0, 180))
    model.box((0.66, 0.035, 0.4), Matrix.Translation((0.35, -0.2, 1.32)), 'plastic', 0.01, 3)
    model.box((0.63, 0.004, 0.365), (0.35, -0.181, 1.322), 'plastic', 0)
    model.cylinder(0.02, 0.24, (0.35, -0.22, 1.06), 'metal', 16)
    model.box((0.24, 0.18, 0.015), (0.35, -0.2, 0.962), 'metal', 0.005)
    model.box((0.5, 0.26, 0.06), Matrix.Translation((0.38, 0.16, 0.985)), 'dark', 0.01, 3)
    for i in range(10):
        model.box((0.014, 0.028, 0.02), (0.17 + i * 0.047, 0.13 + 0.05 * math.sin(i * 1.3), 1.024), 'metal', 0.004)
        model.box((0.02, 0.012, 0.006), (0.17 + i * 0.047, 0.255, 1.018), LIGHTS[i % 4], 0.002, 1)
    return model.finish()


def barrier():
    """Two metres of the fence that keeps the audience off the stage."""
    model = Model('barrier')
    model.box((1.98, 0.03, 0.95), (0, 0, 0.6), 'metal', 0.006)
    model.tube((-0.98, 0, 1.12), (0.98, 0, 1.12), 0.03, 'metal', 16)
    for x in (-0.95, 0, 0.95):
        model.tube((x, -0.02, 0.05), (x, -0.02, 1.1), 0.022, 'metal', 12)
        model.tube((x, -0.02, 0.95), (x, -0.62, 0.05), 0.018, 'metal', 12)
    model.box((1.98, 1.15, 0.02), (0, -0.1, 0.02), 'metal', 0.004)
    return model.finish()


GUITAR_BODY = [(0, -0.23), (0.1, -0.225), (0.165, -0.17), (0.17, -0.09), (0.125, -0.01), (0.12, 0.06), (0.15, 0.13), (0.135, 0.19), (0.095, 0.185),
               (0.06, 0.12), (0.03, 0.1), (-0.03, 0.1), (-0.06, 0.14), (-0.08, 0.22), (-0.115, 0.23), (-0.14, 0.16), (-0.12, 0.06), (-0.125, -0.02), (-0.165, -0.1),
               (-0.155, -0.18), (-0.09, -0.228)]


def guitar(name='guitar', neck=0.62, strings=6):
    """An electric guitar that stands up, seen from the front, with the neck along z."""
    model = Model(name)
    model.outline(smooth_outline(GUITAR_BODY), 0.045, (0, 0, 0), 'lacquer', 0.01)
    model.outline(smooth_outline([(x * 0.6 - 0.01, z * 0.7 - 0.01) for x, z in GUITAR_BODY]), 0.004, (0, -0.024, 0), 'plastic', 0.001)
    model.box((0.052, 0.022, neck), (0, -0.018, 0.06 + neck / 2), 'wood', 0.008, 3)
    for i in range(18):
        model.box((0.05, 0.003, 0.002), (0, -0.031, 0.06 + neck * (1 - 0.944 ** (17 - i) * 0.98)), 'metal', 0)
    head = 0.06 + neck
    model.outline([(-0.03, 0), (0.026, 0), (0.05, 0.05), (0.035, 0.18), (-0.01, 0.2), (-0.035, 0.12)], 0.016, (0, -0.014, head), 'wood', 0.003)
    for i in range(strings):
        x = -0.018 + 0.036 * i / (strings - 1)
        model.tube((x, -0.036, -0.12), (x, -0.036, head), 0.0009, 'metal', 4)
        model.cylinder(0.006, 0.05, Matrix.Translation((-0.04, -0.012, head + 0.03 + i * 0.13 / (strings - 1))) @ turned(0, 90), 'metal', 10)
    for z in (-0.06, 0.02):
        model.box((0.08, 0.014, 0.03), (0, -0.028, z), 'dark', 0.006)
    model.box((0.08, 0.018, 0.04), (0, -0.028, -0.125), 'metal', 0.005)
    for i in range(3):
        model.cylinder(0.012, 0.018, Matrix.Translation((0.09 - i * 0.004, -0.03, -0.07 - i * 0.045)) @ turned(90), 'metal', 16, bevel=0.003)
    return model.finish()


def smooth_outline(points, steps=4):
    """Rounds a closed outline: a Catmull-Rom curve through the points."""
    result = []
    for i in range(len(points)):
        a, b, c, d = (points[(i + k - 1) % len(points)] for k in range(4))
        for step in range(steps):
            t = step / steps
            result.append(tuple(0.5 * (2 * q + (r - p) * t + (2 * p - 5 * q + 4 * r - s) * t * t + (3 * q - p - 3 * r + s) * t ** 3)
                                for p, q, r, s in zip(a, b, c, d)))
    return result


def microphone():
    """A hand-held microphone along z."""
    model = Model('microphone')
    model.cylinder(0.012, 0.17, (0, 0, 0), 'dark', 24, top=0.018)
    model.cylinder(0.026, 0.02, (0, 0, 0.095), 'metal', 24, bevel=0.004)
    model.ball(0.027, (0, 0, 0.122), 'grille', 24)
    return model.finish()


def deck_edge():
    """One metre of the stage's front, with its aluminium rim and a leg behind the cloth."""
    model = Model('deck-edge')
    model.box((1, 0.05, 0.1), (0, 0, -0.05), 'metal', 0.01)
    model.box((1, 0.02, 0.86), (0, 0.01, -0.53), 'cloth', 0)
    return model.finish()


ALL = [truss, lamp_base, lamp_yoke, lamp_head, lamp_lens, speaker, line_array, monitor, booth, flight_case, rack, wall_back,
       crew_desk, barrier, guitar, lambda: guitar('bass', 0.84, 4), microphone, deck_edge]
