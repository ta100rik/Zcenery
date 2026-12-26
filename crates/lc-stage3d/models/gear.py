"""The lights and furniture that only Studio and Live show, modelled piece by piece like the website's parts.py.

A light's body has its origin at the point it tilts around and shines along -z. Its bracket has the same origin, and
its clamp closes around a truss tube 0.3 metres above that. Things on the floor have their origin on the ground.
Material names are the website's (see parts.py); `lens` glows in the colour of the light.
"""
import math

from mathutils import Matrix

from parts import LIGHTS, laptop_pieces
from shapes import Model, turned

SIDEWAYS = turned(0, 90)


def lens(model, radius, place, segments=16):
    """A bulging glass that looks along -z."""
    model.ball(radius, Matrix.Translation(place) @ Matrix.Diagonal((1, 1, 0.3, 1)), 'lens', segments)


def cooling_fins(model, count, radius, z, length):
    for i in range(count):
        around = Matrix.Rotation(i * math.tau / count, 4, 'Z')
        model.box((0.005, 0.024, length), around @ Matrix.Translation((0, radius, z)), 'dark', 0.0015, 1)


def bracket():
    """The fork that a fixed light hangs in, with its clamp and safety cable."""
    model = Model('bracket')
    for x in (-0.18, 0.18):
        model.box((0.006, 0.045, 0.2), (x, 0, 0.09), 'dark', 0.002)
        model.cylinder(0.028, 0.03, Matrix.Translation((x * 1.09, 0, 0)) @ SIDEWAYS, 'rubber', 20, bevel=0.005)
        model.cylinder(0.012, 0.05, Matrix.Translation((x * 0.93, 0, 0)) @ SIDEWAYS, 'metal', 16)
    model.box((0.366, 0.045, 0.006), (0, 0, 0.19), 'dark', 0.002)
    model.cylinder(0.01, 0.07, (0, 0, 0.22), 'metal', 16)
    model.box((0.035, 0.05, 0.05), (0, 0, 0.25), 'metal')
    model.cylinder(0.042, 0.035, Matrix.Translation((0, 0, 0.3)) @ SIDEWAYS, 'metal', 24, bevel=0.005)
    model.bent_tube([(0.1, 0.02, 0.19), (0.13, 0.05, 0.25), (0.11, 0.04, 0.33), (0.07, 0, 0.34), (0.06, -0.03, 0.29)], 0.003, 'metal')
    return model.finish()


def floor_stand():
    """The same fork, folded open as a stand on the floor. The floor is 0.24 metres under the origin."""
    model = Model('floor-stand')
    for x in (-0.18, 0.18):
        model.cylinder(0.028, 0.03, Matrix.Translation((x * 1.09, 0, 0)) @ SIDEWAYS, 'rubber', 20, bevel=0.005)
        model.cylinder(0.012, 0.05, Matrix.Translation((x * 0.93, 0, 0)) @ SIDEWAYS, 'metal', 16)
        for lean in (-24, 24):
            model.box((0.006, 0.035, 0.25), turned(lean) @ Matrix.Translation((x, 0, -0.12)), 'dark', 0.002)
    for y in (-0.1, 0.1):
        model.box((0.366, 0.035, 0.008), (0, y, -0.234), 'dark', 0.002)
    return model.finish()


def par():
    """An LED par: a short can with a ring of lenses."""
    model = Model('par')
    model.cylinder(0.132, 0.13, (0, 0, -0.03), 'plastic', 48, top=0.126, bevel=0.008)
    model.cylinder(0.11, 0.07, (0, 0, 0.065), 'plastic', 48, top=0.085, bevel=0.01)
    cooling_fins(model, 28, 0.1, 0.062, 0.062)
    model.cylinder(0.142, 0.03, (0, 0, -0.105), 'dark', 48, bevel=0.006)
    model.cylinder(0.128, 0.012, (0, 0, -0.117), 'rubber', 48)
    for count, ring in ((1, 0), (6, 0.045), (12, 0.092)):
        for i in range(count):
            angle = i * math.tau / count
            place = (ring * math.cos(angle), ring * math.sin(angle), -0.122)
            model.cylinder(0.0205, 0.012, place, 'dark', 20, bevel=0.002)
            lens(model, 0.0175, (place[0], place[1], -0.128), 14)
    if Model.plain:   # one glass for the small lenses it does without
        model.cylinder(0.1, 0.012, (0, 0, -0.126), 'lens')
    model.box((0.1, 0.02, 0.05), Matrix.Translation((0, 0.03, 0.105)), 'screen', 0.003)
    model.bent_tube([(0.05, -0.04, 0.09), (0.05, -0.05, 0.16), (0.03, 0.02, 0.24), (0.0, 0.03, 0.31)], 0.006, 'rubber')
    return model.finish()


def profile():
    """A profile spot: a lamp house, the gate with its shutters, and a long barrel."""
    model = Model('profile')
    model.box((0.24, 0.24, 0.24), (0, 0, 0.17), 'plastic', 0.025, 4)
    for i in range(9):
        model.box((0.252, 0.2, 0.006), (0, 0, 0.085 + i * 0.022), 'dark', 0.002, 1)
    model.cylinder(0.1, 0.06, (0, 0, 0.03), 'dark', 48, bevel=0.006)
    for i in range(4):
        around = Matrix.Rotation(i * math.tau / 4 + 0.4, 4, 'Z')
        model.box((0.05, 0.07, 0.003), around @ Matrix.Translation((0, 0.115, 0.03)), 'metal', 0.001)
        model.box((0.03, 0.03, 0.012), around @ Matrix.Translation((0, 0.155, 0.03)), 'rubber', 0.004)
    model.cylinder(0.088, 0.3, (0, 0, -0.14), 'plastic', 48, bevel=0.006)
    for z in (-0.08, -0.2):
        model.cylinder(0.094, 0.025, (0, 0, z), 'dark', 48, bevel=0.005)
        model.cylinder(0.01, 0.03, Matrix.Translation((0.105, 0, z)) @ SIDEWAYS, 'rubber', 16, bevel=0.002)
    model.box((0.2, 0.2, 0.012), (0, 0, -0.292), 'dark', 0.004)
    model.cylinder(0.082, 0.02, (0, 0, -0.3), 'rubber', 48)
    lens(model, 0.076, (0, 0, -0.305), 32)
    return model.finish()


def fresnel():
    """A theatre fresnel: a deep drum with a ribbed glass and four barn doors."""
    model = Model('fresnel')
    model.cylinder(0.15, 0.24, (0, 0, 0.01), 'plastic', 56, bevel=0.012)
    model.cylinder(0.12, 0.05, (0, 0, 0.15), 'plastic', 48, top=0.1, bevel=0.01)
    cooling_fins(model, 32, 0.146, 0.05, 0.1)
    model.cylinder(0.158, 0.025, (0, 0, -0.115), 'dark', 56, bevel=0.005)
    model.cylinder(0.135, 0.012, (0, 0, -0.124), 'rubber', 48)
    for step in range(5):
        model.cylinder(0.126 - step * 0.024, 0.005, (0, 0, -0.131 - step * 0.004), 'lens', 48, bevel=0.002)
    for i in range(4):
        around = Matrix.Rotation(i * math.tau / 4, 4, 'Z')
        door = around @ Matrix.Translation((0, 0.155, -0.13)) @ turned(28)
        wide, narrow = (0.13, 0.17) if i % 2 else (0.09, 0.13)
        model.outline([(-wide, 0), (wide, 0), (narrow, -0.16), (-narrow, -0.16)], 0.003, door, 'dark', 0.001)
        model.cylinder(0.006, 0.2, door @ SIDEWAYS, 'metal', 10)
    model.bent_tube([(-0.05, 0.05, 0.17), (-0.05, 0.05, 0.21), (0.05, 0.05, 0.21), (0.05, 0.05, 0.17)], 0.008, 'rubber')
    return model.finish()


def led_bar():
    """A metre of LED bar with eighteen lenses."""
    model = Model('led-bar')
    model.box((1.0, 0.075, 0.08), (0, 0, 0.0), 'plastic', 0.01, 3)
    for i in range(24):
        model.box((0.006, 0.06, 0.02), (-0.46 + i * 0.04, 0, 0.046), 'dark', 0.0015, 1)
    model.box((0.98, 0.062, 0.006), (0, 0, -0.042), 'rubber', 0.002)
    for i in range(18):
        x = -0.459 + i * 0.054
        model.cylinder(0.024, 0.01, (x, 0, -0.046), 'dark', 24, bevel=0.002)
        lens(model, 0.02, (x, 0, -0.05), 16)
    if Model.plain:   # one glass for the small lenses it does without
        model.box((0.95, 0.04, 0.008), (0, 0, -0.05), 'lens')
    for x in (-0.505, 0.505):
        model.box((0.012, 0.08, 0.085), (x, 0, 0), 'dark', 0.004)
        model.cylinder(0.01, 0.03, Matrix.Translation((x * 1.03, 0, 0.01)) @ SIDEWAYS, 'rubber', 14, bevel=0.002)
    return model.finish()


def strobe():
    """A strobe or blinder: a flat case with four lit fields behind a wire guard."""
    model = Model('strobe')
    model.box((0.34, 0.27, 0.09), (0, 0, 0.03), 'plastic', 0.012, 3)
    for i in range(12):
        model.box((0.006, 0.22, 0.03), (-0.143 + i * 0.026, 0, 0.085), 'dark', 0.0015, 1)
    model.box((0.33, 0.26, 0.012), (0, 0, -0.018), 'dark', 0.004)
    for x in (-0.078, 0.078):
        for y in (-0.061, 0.061):
            model.box((0.142, 0.108, 0.01), (x, y, -0.024), 'metal', 0.003)
            model.box((0.13, 0.096, 0.008), (x, y, -0.029), 'lens', 0.003)
    for i in range(5):
        model.tube((-0.155 + i * 0.0775, -0.125, -0.042), (-0.155 + i * 0.0775, 0.125, -0.042), 0.0018, 'metal', 6)
    for y in (-0.122, 0, 0.122):
        model.tube((-0.16, y, -0.042), (0.16, y, -0.042), 0.0018, 'metal', 6)
    return model.finish()


def laser():
    """A show laser: a cooled metal box with a small window."""
    model = Model('laser')
    model.box((0.28, 0.17, 0.3), (0, 0, 0.09), 'dark', 0.008, 3)
    for side in (-1, 1):
        for i in range(9):
            model.box((0.012, 0.15, 0.006), (side * 0.144, 0, -0.02 + i * 0.026), 'metal', 0.002, 1)
    model.box((0.26, 0.15, 0.008), (0, 0, -0.063), 'metal', 0.003)
    model.box((0.1, 0.07, 0.012), (0, 0.01, -0.068), 'rubber', 0.003)
    model.box((0.075, 0.045, 0.004), (0, 0.01, -0.075), 'lens', 0.001)
    model.box((0.05, 0.02, 0.003), (0.085, -0.05, -0.068), 'amber', 0.001)
    for x in (-0.07, 0.07):
        model.cylinder(0.045, 0.01, (x, 0, 0.245), 'grille', 32, bevel=0.002)
    return model.finish()


def hazer():
    """A hazer on the floor. The haze leaves at the front (-y)."""
    model = Model('hazer')
    model.box((0.5, 0.36, 0.26), (0, 0, 0.17), 'dark', 0.018, 4)
    model.box((0.46, 0.012, 0.2), (0, -0.181, 0.17), 'plastic', 0.004)
    model.cylinder(0.05, 0.05, Matrix.Translation((0.11, -0.2, 0.18)) @ turned(90), 'metal', 40, top=0.06, bevel=0.004)
    model.cylinder(0.04, 0.052, Matrix.Translation((0.11, -0.203, 0.18)) @ turned(90), 'rubber', 32)
    model.box((0.12, 0.006, 0.05), (-0.12, -0.189, 0.21), 'screen', 0.002)
    for i in range(4):
        model.cylinder(0.008, 0.012, Matrix.Translation((-0.165 + i * 0.03, -0.19, 0.155)) @ turned(90), LIGHTS[i], 16, bevel=0.002)
    for i in range(8):
        for x in (-0.252, 0.252):
            model.box((0.006, 0.2, 0.008), (x, 0.03, 0.09 + i * 0.022), 'rubber', 0.002, 1)
    for x in (-0.2, 0.2):
        for y in (-0.13, 0.13):
            model.cylinder(0.022, 0.045, (x, y, 0.022), 'rubber', 20, bevel=0.004)
    model.bent_tube([(-0.09, 0, 0.295), (-0.09, 0, 0.345), (0.09, 0, 0.345), (0.09, 0, 0.295)], 0.011, 'rubber', 12)
    model.cylinder(0.035, 0.02, (0.16, 0.08, 0.305), 'amber', 32, bevel=0.004)
    return model.finish()


def chair():
    """A stacking chair with a padded seat, 0.9 metres high. Who sits on it looks along +y."""
    model = Model('chair')
    for x in (-0.21, 0.21):
        model.bent_tube([(x, 0.22, 0.01), (x, 0.19, 0.2), (x, 0.17, 0.43), (x, 0.1, 0.435), (x, -0.1, 0.43), (x, -0.19, 0.44), (x, -0.22, 0.6), (x * 0.98, -0.25, 0.86)],
                        0.011, 'metal', 12)
        model.bent_tube([(x, -0.25, 0.01), (x, -0.2, 0.2), (x, -0.13, 0.42)], 0.011, 'metal', 12)
        for y in (0.22, -0.25):
            model.cylinder(0.015, 0.02, (x, y, 0.01), 'rubber', 14, bevel=0.003)
    for y, z in ((0.12, 0.42), (-0.12, 0.42)):
        model.tube((-0.21, y, z), (0.21, y, z), 0.009, 'metal', 10)
    model.box((0.43, 0.42, 0.05), (0, 0.0, 0.455), 'cloth', 0.022, 5)
    model.box((0.4, 0.04, 0.34), Matrix.Translation((0, -0.235, 0.72)) @ turned(7), 'cloth', 0.018, 5)
    return model.finish()


def desk_gear():
    """What stands on the sound and light desk: a lighting console with two screens, and a laptop. The crew sits at +y."""
    model = Model('desk-gear')
    console = Matrix.Translation((-0.28, 0.08, 0.07)) @ turned(-7)
    model.box((0.86, 0.46, 0.09), console, 'plastic', 0.015, 4)
    model.box((0.82, 0.42, 0.004), console @ Matrix.Translation((0, 0, 0.046)), 'dark', 0.001)
    for i in range(12):
        x = -0.36 + i * 0.044
        model.box((0.005, 0.12, 0.003), console @ Matrix.Translation((x, 0.11, 0.049)), 'rubber', 0)
        height = 0.11 + 0.045 * math.sin(i * 1.7)
        model.box((0.02, 0.03, 0.016), console @ Matrix.Translation((x, height, 0.057)), 'metal', 0.004)
        for row in range(3):
            model.box((0.026, 0.02, 0.008), console @ Matrix.Translation((x, 0.01 - row * 0.035, 0.051)), LIGHTS[(i + row) % 4] if (i * 5 + row) % 3 == 0 else 'rubber', 0.003)
    for i in range(4):
        model.cylinder(0.018, 0.024, console @ Matrix.Translation((0.2 + i * 0.05, -0.08, 0.058)), 'metal', 28, top=0.015, bevel=0.003)
    for row in range(4):
        for column in range(5):
            model.box((0.03, 0.026, 0.01), console @ Matrix.Translation((0.2 + column * 0.038, -0.01 + row * 0.036, 0.051)), 'rubber', 0.004)
    for x in (-0.5, -0.06):
        monitor = Matrix.Translation((x, -0.2, 0.3)) @ turned(6)
        model.box((0.42, 0.03, 0.26), monitor, 'plastic', 0.008, 3)
        model.box((0.4, 0.004, 0.235), monitor @ Matrix.Translation((0, 0.016, 0)), 'rubber', 0)
        for tile in range(15):
            column, row = tile % 5, tile // 5
            light = LIGHTS[(tile * 7 + row) % 4] if tile % 3 else 'dark'
            model.box((0.062, 0.002, 0.045), monitor @ Matrix.Translation((-0.15 + column * 0.075, 0.019, 0.062 - row * 0.062)), light, 0)
        model.cylinder(0.014, 0.2, (x, -0.215, 0.1), 'metal', 20)
        model.box((0.18, 0.14, 0.01), (x, -0.21, 0.005), 'metal', 0.004)
    laptop_pieces(model, Matrix.Translation((0.5, 0.05, 0.012)) @ turned(0, 0, 180))
    return model.finish()


ALL = [bracket, floor_stand, par, profile, fresnel, led_bar, strobe, laser, hazer, chair, desk_gear]
