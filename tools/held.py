"""Models what our own hands hold: knife.mesh, rifle.mesh and shotgun.mesh of game/assets/arms.

    blender -b --factory-startup -P tools/held.py -- OUTDIR

Everything is drawn here for this project; no mesh or texture comes from a game. The guns are shaped
after the two whose numbers they have, the Flatline and the Peacekeeper. Lengths are in cm from the
middle of the grip: f ahead, u up, s to the right. Edges are bevelled and worn, and what is closed
in is darkened.

The files are those of tools/arms.py, but each vertex's first bone is what it belongs to: twice the
part (0 what stays, 1 the magazine, 2 the bolt or the lever, 3 the flash of a shot, 4 what
shines by itself), and one more for bare metal. Places are written along the hand's axes: x is -u, y is s and z is -f.
"""
import math
import random
import struct
import sys

import bmesh
import bpy
from mathutils import Vector, noise
from mathutils.bvhtree import BVHTree

args = sys.argv[sys.argv.index("--") + 1:]
out = args[0]

BODY, DARK, BLACK = (0.235, 0.255, 0.30), (0.125, 0.135, 0.155), (0.045, 0.05, 0.06)
STEEL, BRIGHT, RUST = (0.40, 0.43, 0.48), (0.66, 0.69, 0.74), (0.66, 0.30, 0.13)
BRASS, TAN, WOOD = (0.72, 0.54, 0.24), (0.47, 0.43, 0.40), (0.44, 0.26, 0.15)
SLATE, GUNMETAL, GREEN = (0.165, 0.17, 0.185), (0.25, 0.275, 0.30), (0.15, 0.31, 0.25)
OLIVE, BRONZE, CORD = (0.34, 0.32, 0.24), (0.42, 0.29, 0.15), (0.36, 0.30, 0.25)
YELLOW, RUBBER, STRAP, RED = (0.74, 0.52, 0.12), (0.17, 0.21, 0.21), (0.23, 0.33, 0.21), (0.42, 0.14, 0.11)
BLUE, WHITE, AMBER = (0.16, 0.50, 1.0), (0.74, 0.93, 1.0), (1.0, 0.62, 0.20)
STAYS, MAGAZINE, SLIDE, FLASH, GLOW = 0, 1, 2, 3, 4
pieces = []


def finish(bm, colour, metal, part, bevel, wear, sharp=28.0):
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index = 0
    if bevel:
        edges = [e for e in bm.edges if len(e.link_faces) == 2 and e.calc_face_angle(0) > math.radians(sharp)]
        bmesh.ops.bevel(bm, geom=edges, offset=bevel, offset_type="OFFSET", segments=2, profile=0.6, affect="EDGES", clamp_overlap=True, material=1)
    pieces.append((bm, colour, metal, part, wear))


def side(points, half, colour, metal=False, part=STAYS, bevel=0.12, s=0.0, wear=0.55, holes=()):
    """A flat outline, points (f, u), as thick as twice `half` around s; `holes` go through it."""
    bm = bmesh.new()
    a = [bm.verts.new((s - half, f, u)) for f, u in points]
    b = [bm.verts.new((s + half, f, u)) for f, u in points]
    bm.faces.new(a)
    bm.faces.new(b[::-1])
    for i in range(len(a)):
        j = (i + 1) % len(a)
        bm.faces.new((a[i], b[i], b[j], a[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if holes:
        bm = pierced(bm, holes)
    finish(bm, colour, metal, part, bevel, wear)


def pierced(bm, holes):
    def thing(b, name):
        me = bpy.data.meshes.new(name)
        b.to_mesh(me)
        b.free()
        o = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(o)
        return o

    whole = thing(bm, "whole")
    tool = bmesh.new()
    for f0, f1, u0, u1, s0, s1 in holes:
        m = bmesh.new()
        slab(m, f0, f1, u0, u1, s0, s1)
        me = bpy.data.meshes.new("hole")
        m.to_mesh(me)
        m.free()
        tool.from_mesh(me)
    tool = thing(tool, "tool")
    cut = whole.modifiers.new("cut", "BOOLEAN")
    cut.object, cut.operation, cut.solver = tool, "DIFFERENCE", "EXACT"
    done = bmesh.new()
    done.from_mesh(whole.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh())
    bpy.data.objects.remove(whole)
    bpy.data.objects.remove(tool)
    bmesh.ops.dissolve_limit(done, angle_limit=0.01, verts=done.verts, edges=done.edges)
    return done


def slab(bm, f0, f1, u0, u1, s0, s1):
    v = [bm.verts.new((s, f, u)) for s in (s0, s1) for f in (f0, f1) for u in (u0, u1)]
    for q in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
        bm.faces.new([v[i] for i in q])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)


def box(f0, f1, u0, u1, s0, s1, colour, metal=False, part=STAYS, bevel=0.08, wear=0.55):
    bm = bmesh.new()
    slab(bm, f0, f1, u0, u1, s0, s1)
    finish(bm, colour, metal, part, bevel, wear)


def both(f0, f1, u0, u1, s0, s1, *rest, **more):
    box(f0, f1, u0, u1, s0, s1, *rest, **more)
    box(f0, f1, u0, u1, -s1, -s0, *rest, **more)


def loft(rings, colour, metal=False, part=STAYS, bevel=0.0, wear=0.4, sharp=28.0):
    """Closed rings of as many points (s, f, u), joined one to the next and closed at the ends."""
    bm = bmesh.new()
    rows = [[bm.verts.new(p) for p in r] for r in rings]
    n = len(rows[0])
    for a, b in zip(rows, rows[1:]):
        for i in range(n):
            bm.faces.new((a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]))
    bm.faces.new(rows[0][::-1])
    bm.faces.new(rows[-1])
    finish(bm, colour, metal, part, bevel, wear, sharp)


def tube(steps, u, colour, metal=True, part=STAYS, s=0.0, sides=20, bevel=0.0, wear=0.4):
    """Turned round a line going ahead: steps (f, radius)."""
    ring = lambda f, r: [(s + r * math.cos(math.tau * i / sides), f, u + r * math.sin(math.tau * i / sides)) for i in range(sides)]
    loft([ring(*p) for p in steps], colour, metal, part, bevel, wear, 40.0)


def pin(f, u, r, reach, colour=STEEL, metal=True):
    """A pin through the gun, its heads out on both sides."""
    ring = lambda s, r: [(s, f + r * math.cos(math.tau * i / 12), u + r * math.sin(math.tau * i / 12)) for i in range(12)]
    loft([ring(-reach, r * 0.8), ring(-reach + 0.05, r), ring(reach - 0.05, r), ring(reach, r * 0.8)], colour, metal)


def flash(f, u):
    """A star of fire before the muzzle, seen from behind and from the side."""
    rng = random.Random(4)
    for k in range(7):
        a = math.tau * k / 7 + rng.uniform(-0.2, 0.2)
        far, wide = rng.uniform(4.5, 8.0), 0.9
        way, across = Vector((math.cos(a), 0.55, math.sin(a))).normalized(), Vector((-math.sin(a), 0, math.cos(a)))
        root = Vector((0, f, u))
        bm = bmesh.new()
        v = [bm.verts.new(p) for p in (root, root + way * far * 0.35 + across * wide, root + way * far, root + way * far * 0.35 - across * wide)]
        bm.faces.new(v)
        pieces.append((bm, (1.0, 0.62, 0.22), False, FLASH, 0))
    for turn in (0, 1):
        bm = bmesh.new()
        across = Vector((1, 0, 0)) if turn else Vector((0, 0, 1))
        root = Vector((0, f, u))
        v = [bm.verts.new(root + Vector((0, a, 0)) + across * b) for a, b in ((0, -0.6), (4, -1.9), (15, 0), (4, 1.9), (0, 0.6))]
        bm.faces.new(v)
        pieces.append((bm, (1.0, 0.86, 0.55), False, FLASH, 0))


def trigger(f, u):
    side([(f - 0.45, u + 0.9), (f + 0.35, u + 0.9), (f + 0.25, u - 0.4), (f + 0.75, u - 1.7), (f + 0.3, u - 1.8), (f - 0.3, u - 0.5)], 0.28, STEEL, True, bevel=0.06)


def run(path, r, colour, metal=False, part=STAYS, sides=8, wear=0.0, smooth=True):
    """A cable or a bent bar through the places (s, f, u) of `path`."""
    p = [Vector(x) for x in path]
    if smooth:
        q = [p[0]] + p + [p[-1]]
        p = []
        for a, b, c, d in zip(q, q[1:], q[2:], q[3:]):
            for t in (0, 0.2, 0.4, 0.6, 0.8):
                p.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
        p.append(q[-1])
    rings, n = [], None
    for i, x in enumerate(p):
        way = (p[min(i + 1, len(p) - 1)] - p[max(i - 1, 0)]).normalized()
        n = way.orthogonal() if n is None else n - way * n.dot(way)
        n.normalize()
        m = way.cross(n)
        rings.append([x + (n * math.cos(math.tau * k / sides) + m * math.sin(math.tau * k / sides)) * r for k in range(sides)])
    loft(rings, colour, metal, part, 0.0, wear)


def swept(path, colour, bevel=0.4, wear=0.15, part=STAYS, metal=False):
    """A stock or a grip along places (f, u, half its depth, half its width), its corners cut."""
    rings = []
    for i, (f, u, deep, wide) in enumerate(path):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        way = Vector((b[0] - a[0], b[1] - a[1])).normalized()
        across = Vector((-way.y, way.x))
        ring = []
        for x, y in ((1, 0.45), (0.62, 1), (-0.62, 1), (-1, 0.45), (-1, -0.45), (-0.62, -1), (0.62, -1), (1, -0.45)):
            ring.append((y * wide, f + across.x * x * deep, u + across.y * x * deep))
        rings.append(ring)
    loft(rings, colour, metal, part, bevel, wear)


def rifle():
    """A bullpup in tan sheet and worn wood, a screen before the eye and its magazine behind the grip."""
    line = lambda u: 0.27 * u - 1.0
    side([(line(-5.6) - 1.9, -5.5), (line(-5.6) + 1.45, -6.1), (line(-3) + 1.7, -3), (line(0) + 1.5, 0), (line(2.6) + 1.7, 2.6), (line(4.9) + 2.6, 4.9), (line(4.9) - 4.4, 4.9), (line(3.4) - 2.3, 3.6), (line(1.5) - 1.55, 1.5), (line(-2.5) - 1.75, -2.5)], 1.22, WOOD, bevel=0.55, wear=0.1)
    trigger(4.6, 4.2)
    side([(1.6, 4.8), (2.2, 1.3), (9.8, 1.3), (11.2, 2.8), (11.2, 4.8)], 0.75, DARK, bevel=0.14, holes=[(2.7, 9.8, 2.0, 5.2, -3, 3)])
    # The frame below the hand, back to the body.
    side([(-0.6, -5.8), (0.4, -7.4), (-7.6, -9.4), (-11.6, -6.6), (-12.2, 3.8), (-10.6, 3.8), (-10.4, -5.6), (-7.4, -7.6), (-2.0, -6.2)], 0.6, DARK, bevel=0.16, wear=0.8,
         holes=[(-6.6, -4.4, -8.3, -7.7, -3, 3), (-3.4, -1.6, -7.5, -6.95, -3, 3), (-11.8, -10.9, -4.4, -1.6, -3, 3)])
    # The body: one long pressing from the butt to the screen.
    side([(-31, -5.0), (-29.6, -5.8), (-22.6, -4.2), (-21.6, 3.4), (-12.0, 3.4), (-9.8, 4.5), (10, 4.5), (12.5, 5.2), (12.5, 8.8), (-30.4, 8.8), (-31.4, 7.6)], 1.65, TAN, bevel=0.24, wear=0.8,
         holes=[(-29.4, -27.6, -3.4, -1.4, -3, 3), (-26.8, -25.0, -3.0, -1.0, -3, 3), (-29.4, -27.6, -0.4, 1.6, -3, 3), (-26.8, -25.0, 0.0, 2.0, -3, 3), (-5.6, 1.6, 6.2, 7.6, 1.2, 3), (-5.6, 1.6, 6.2, 7.6, -3, -1.2)])
    side([(-32.0, -5.4), (-30.8, -5.6), (-30.2, 8.9), (-31.6, 9.0), (-32.5, 7.2)], 1.85, BLACK, bevel=0.4, wear=0.1)
    side([(-24.6, 5.0), (-14.0, 5.0), (-13.0, 6.0), (-13.0, 7.6), (-24.6, 7.6)], 1.76, TAN, bevel=0.12, wear=0.9)
    side([(-11.6, 5.2), (-7.4, 5.2), (-9.4, 7.8), (-11.6, 7.8)], 1.78, DARK, bevel=0.12)
    side([(2.6, 5.0), (7.2, 5.0), (9.2, 6.4), (9.2, 8.0), (3.6, 8.0)], 1.78, DARK, bevel=0.12, wear=0.8)
    box(-21.8, -11.8, 2.6, 4.0, -1.5, 1.5, DARK, bevel=0.15)
    for f, u in ((-27.2, 6.6), (-22.8, 2.6), (-12.4, 4.4), (-6.8, 5.4), (2.2, 5.6), (8.4, 5.6), (11.4, 7.8), (-15.0, 8.1)):
        pin(f, u, 0.34, 1.86)
    pin(6.0, 6.6, 0.62, 2.05)
    # The dark cover along the top, drilled.
    side([(-30.6, 8.4), (3.6, 8.4), (3.6, 9.4), (2.6, 9.8), (-29.6, 9.8), (-30.8, 9.2)], 1.2, DARK, bevel=0.32, wear=0.5)
    both(-29.8, 3.4, 8.7, 9.1, 1.3, 1.66, STEEL, True, bevel=0.1)
    for k in range(19):
        for s in (-0.6, 0, 0.6):
            box(-28.6 + k * 1.6, -28.2 + k * 1.6, 9.72, 9.83, s - 0.13, s + 0.13, BLACK, bevel=0)
    # The screen, tilted to the eye, in its tan housing.
    side([(2.8, 8.2), (8.6, 8.2), (10.8, 9.4), (10.2, 11.1), (4.2, 11.3)], 1.4, TAN, bevel=0.26, wear=0.9)
    side([(4.6, 8.9), (8.4, 8.9), (9.6, 9.6), (9.2, 10.6), (5.2, 10.7)], 1.48, DARK, bevel=0.1)
    tilt = lambda u: 2.8 + (u - 8.2) * 0.45
    side([(tilt(9.2) - 0.1, 9.2), (tilt(9.2) + 0.3, 9.2), (tilt(11.0) + 0.3, 11.0), (tilt(11.0) - 0.1, 11.0)], 1.05, BLACK, bevel=0.06, wear=0.3)
    for u, a, b in ((10.7, -0.8, 0.5), (10.35, -0.8, 0.1), (10.0, -0.8, 0.75), (9.65, -0.8, -0.2)):
        side([(tilt(u) - 0.14, u), (tilt(u) + 0.1, u), (tilt(u) + 0.15, u + 0.12), (tilt(u) - 0.09, u + 0.12)], (b - a) / 2, AMBER, part=GLOW, bevel=0, s=(a + b) / 2)
    for s in (-0.55, 0.55):
        side([(tilt(8.55) - 0.15, 8.55), (tilt(8.55) + 0.3, 8.55), (tilt(8.95) + 0.3, 8.95), (tilt(8.95) - 0.15, 8.95)], 0.36, BLACK, bevel=0.08, s=s)
    # Ahead of the trigger: the dark block the barrel sits in.
    side([(10.2, 2.4), (14.6, 1.9), (16.4, 3.0), (16.4, 9.2), (10.2, 9.2)], 1.86, DARK, bevel=0.24, wear=0.8)
    side([(11.2, 3.4), (14.8, 3.2), (15.4, 4.0), (15.4, 5.4), (11.2, 5.4)], 1.98, BLACK, bevel=0.14, wear=0.5)
    side([(11.4, 6.2), (15.2, 6.2), (15.2, 7.0), (11.4, 7.0)], 2.0, RED, bevel=0.08)
    box(9.6, 11.6, 7.4, 8.3, 1.4, 1.9, BRIGHT, True, SLIDE)
    box(10.2, 11.0, 7.5, 8.2, 1.8, 3.1, STEEL, True, SLIDE, bevel=0.2)
    # Wood under the barrel and along it.
    side([(16.0, 3.4), (18.4, 2.7), (25.0, 3.3), (31.4, 4.2), (32.0, 6.4), (16.0, 6.7)], 1.7, WOOD, bevel=0.6, wear=0.1)
    side([(21.0, 6.8), (29.6, 6.8), (30.2, 7.6), (29.6, 8.5), (21.0, 8.5), (20.4, 7.6)], 1.62, WOOD, bevel=0.4, wear=0.1)
    tube([(15, 0.9), (32, 0.9)], 7.4, STEEL)
    for f in (17.2, 18.6, 20.0):
        both(f, f + 0.9, 7.0, 8.4, 0.9, 1.6, DARK, bevel=0.14, wear=0.8)
    for f in (19.0, 24.6, 28.2):
        run([(1.72, f, 6.3), (1.82, f + 0.2, 7.4), (1.55, f + 0.4, 8.6)], 0.13, STRAP)
        run([(-1.72, f, 6.3), (-1.82, f + 0.2, 7.4), (-1.55, f + 0.4, 8.6)], 0.13, STRAP)
    box(31.6, 36.4, 4.4, 7.0, -1.25, 1.25, DARK, bevel=0.3, wear=0.7)
    tube([(35.8, 0.8), (37.2, 0.8), (37.2, 0.5), (36.0, 0.5)], 5.7, BLACK, False)
    # The tan shroud above it, with its cuts, and the rail on top.
    side([(12.0, 8.4), (20.0, 8.7), (33.0, 8.2), (38.6, 7.9), (40.4, 9.0), (39.4, 10.8), (33.0, 11.0), (14.0, 11.0), (12.0, 10.0)], 1.5, TAN, bevel=0.26, wear=0.9,
         holes=[(16.0, 18.6, 9.3, 10.3, -3, 3), (20.6, 24.4, 9.2, 10.3, -3, 3), (26.4, 30.2, 9.2, 10.3, -3, 3)])
    box(15.0, 31.0, 9.0, 10.5, -0.9, 0.9, BLACK, bevel=0.1)
    for f, u in ((14.0, 9.6), (19.6, 9.8), (25.4, 9.8), (32.0, 9.6), (37.4, 9.4)):
        pin(f, u, 0.32, 1.64)
    for k in range(11):
        box(16.0 + k * 1.7, 17.0 + k * 1.7, 10.8, 11.5, -0.95, 0.95, DARK, bevel=0.12, wear=0.8)
    tube([(38, 0.95), (41.0, 0.95), (41.2, 1.2), (43.6, 1.2), (43.9, 1.0), (43.9, 0.6), (43.0, 0.55)], 9.4, DARK, wear=0.8)
    # The sights: a block with its knobs behind, a post between ears ahead.
    side([(11.6, 10.8), (16.0, 10.8), (16.0, 11.4), (15.0, 11.75), (11.6, 11.75)], 1.35, DARK, bevel=0.14, wear=0.8)
    both(11.8, 13.4, 11.5, 12.75, 0.62, 1.15, DARK, bevel=0.12, wear=0.9)
    ring = lambda s, r: [(s, 14.2 + r * math.cos(math.tau * i / 14), 11.5 + r * math.sin(math.tau * i / 14)) for i in range(14)]
    loft([ring(-2.1, 0.5), ring(-2.0, 0.6), ring(-1.3, 0.6)], BLACK, bevel=0.0)
    loft([ring(1.3, 0.6), ring(1.9, 0.6), ring(2.0, 0.5)], BLACK, bevel=0.0)
    both(35.6, 37.2, 10.6, 12.6, 0.62, 0.86, DARK, bevel=0.08)
    box(35.4, 37.4, 10.6, 11.3, -0.86, 0.86, DARK, bevel=0.1)
    box(36.2, 36.5, 11.0, 12.3, -0.1, 0.1, AMBER, bevel=0.03)
    # Cables looped from the block to the shroud, and the sling's hook.
    for m in (-1, 1):
        run([(m * 1.7, 11.6, 3.0), (m * 2.9, 10.9, 3.1), (m * 3.35, 11.5, 4.6), (m * 3.0, 13.4, 6.4)], 0.42, RUBBER)
        run([(m * 3.02, 13.3, 6.3), (m * 2.75, 15.0, 7.4), (m * 2.3, 17.4, 8.2)], 0.46, YELLOW, wear=0.5)
        run([(m * 2.32, 17.3, 8.17), (m * 1.95, 21.0, 8.9), (m * 1.8, 28.0, 9.0), (m * 1.6, 34.0, 8.5)], 0.32, RUBBER)
        run([(m * 1.7, 12.6, 5.2), (m * 2.5, 13.6, 7.4), (m * 2.1, 14.6, 9.6), (m * 1.2, 15.4, 10.6)], 0.17, STRAP)
    run([(-1.3, 38.6, 9.4), (-2.3, 39.6, 9.2), (-2.6, 40.6, 8.2), (-2.0, 40.4, 7.2), (-1.4, 39.2, 7.8)], 0.17, STEEL, True)
    # The magazine, behind the grip.
    front, back = [], []
    for k in range(9):
        t = k / 8
        a, f, u = math.radians(2 + 16 * t), -16.9 + 2.2 * t * t, 5.0 - 13.6 * t
        front.append((f + 2.35 * math.cos(a), u + 2.35 * math.sin(a)))
        back.append((f - 2.35 * math.cos(a), u - 2.35 * math.sin(a)))
    side(front + back[::-1], 1.12, DARK, part=MAGAZINE, bevel=0.25, wear=0.7)
    for k in (2, 3, 4, 5, 6, 7):
        (f0, u0), (f1, u1) = back[k], front[k]
        lean = (u1 - u0) / (f1 - f0)
        side([(f0 + 0.5, u0 + 0.5 * lean - 0.24), (f1 - 0.5, u1 - 0.5 * lean - 0.24), (f1 - 0.5, u1 - 0.5 * lean + 0.24), (f0 + 0.5, u0 + 0.5 * lean + 0.24)], 1.24, BLACK, part=MAGAZINE, bevel=0.08, wear=0.8)
    side([back[8], front[8], (front[7][0] + 0.2, front[7][1] + 0.6), (back[7][0] - 0.2, back[7][1] + 0.6)], 1.3, TAN, part=MAGAZINE, bevel=0.14, wear=0.9)
    for k in range(3):
        tube([(-18.6, 0.45), (-16.2, 0.45), (-15.1, 0.1)], 5.15 + k * 0.05, BRASS, True, MAGAZINE, s=(k - 1) * 0.35, sides=10)
    flash(44.4, 9.4)


def shotgun():
    """Two ringed barrels side by side over glowing coils, a lever below and a bound stock."""
    # The stock: one bent piece, bound in green, which the hand goes round.
    swept([(2.4, 6.6, 2.7, 1.75), (1.5, 5.0, 2.2, 1.45), (0.4, 2.8, 1.7, 1.25), (-1.0, 0, 1.55, 1.2), (-2.5, -3.0, 1.62, 1.2), (-4.4, -6.2, 1.8, 1.25), (-7.4, -9.4, 2.2, 1.4), (-12.0, -12.4, 2.7, 1.55), (-17.5, -15.2, 3.0, 1.65)], GREEN, wear=0.1)
    for f, u, deep, wide, lean in ((0.9, 3.9, 1.95, 1.4, 0.5), (0.0, 2.0, 1.66, 1.3, 0.47), (-0.95, 0.1, 1.6, 1.26, 0.48), (-1.95, -1.9, 1.63, 1.26, 0.5), (-3.0, -3.9, 1.7, 1.28, 0.55), (-4.3, -5.9, 1.84, 1.32, 0.75), (-6.3, -8.2, 2.12, 1.42, 0.95), (-8.9, -10.4, 2.42, 1.52, 1.45), (-12.4, -12.6, 2.76, 1.64, 1.8)):
        way = Vector((lean, 1)).normalized()
        swept([(f - way.x * 1.08, u - way.y * 1.08, deep + 0.02, wide), (f + way.x * 1.08, u + way.y * 1.08, deep + 0.1, wide + 0.07)], GREEN, bevel=0.1, wear=0.45)
    swept([(-16.8, -14.9, 3.1, 1.75), (-18.6, -15.8, 3.2, 1.75)], BLACK, wear=0.1)
    # The receiver, its corners cut, darker toward the hand.
    def hull(steps, colour, **more):
        rings = []
        for f, w, u0, u1, c in steps:
            rings.append([(w, f, u0 + c), (w, f, u1 - c), (w - c, f, u1), (c - w, f, u1), (-w, f, u1 - c), (-w, f, u0 + c), (c - w, f, u0), (w - c, f, u0)])
        loft(rings, colour, **more)
    hull([(-1.6, 1.85, 4.6, 8.0, 0.7), (0.2, 2.15, 4.1, 9.4, 0.9), (4.4, 2.35, 3.9, 10.2, 1.0)], SLATE, bevel=0.2, wear=0.8)
    hull([(4.2, 2.45, 3.8, 10.3, 1.0), (16.6, 2.45, 3.8, 10.3, 1.0), (17.2, 2.2, 4.2, 10.1, 0.9)], GUNMETAL, bevel=0.2, wear=0.9)
    for m in (-1, 1):
        side([(6.4, 5.0), (11.6, 5.0), (12.6, 5.8), (12.6, 7.8), (6.4, 7.8)], 0.08, STEEL, bevel=0.05, s=m * 2.5, wear=0.9)
        side([(6.8, 5.4), (11.4, 5.4), (12.2, 6.0), (12.2, 7.4), (6.8, 7.4)], 0.1, SLATE, bevel=0.05, s=m * 2.54)
        side([(5.4, 4.2), (15.6, 4.2), (15.6, 4.8), (5.4, 4.8)], 0.09, BRONZE, bevel=0.05, s=m * 2.5)
        for k in range(4):
            side([(10.2 + k * 0.95, 8.5), (10.75 + k * 0.95, 8.5), (10.75 + k * 0.95, 9.05), (10.2 + k * 0.95, 9.05)], 0.08, AMBER, part=GLOW, bevel=0, s=m * 2.46)
    pin(14.4, 6.6, 0.85, 2.7)
    pin(8.4, 8.6, 0.6, 2.68, BLACK, False)
    for f, u in ((5.2, 4.8), (5.2, 8.6), (15.8, 5.2), (15.8, 8.7), (2.0, 5.2), (2.6, 8.2)):
        pin(f, u, 0.36, 2.58)
    # The plate on top, between its screws.
    side([(5.0, 10.2), (9.8, 10.2), (9.8, 10.42), (5.0, 10.42)], 0.95, SLATE, bevel=0.07, wear=0.9)
    side([(0.6, 9.45), (4.0, 10.1), (4.0, 10.4), (0.6, 9.8)], 0.85, DARK, bevel=0.08, wear=0.9)
    for f in (5.6, 9.2):
        both(f, f + 0.6, 10.2, 10.45, 1.05, 1.45, STEEL, True, bevel=0.08)
    # Two barrels: rings around, and between them the coils, brightest at the receiver.
    for s in (-1.42, 1.42):
        tube([(16.8, 0.95), (43.0, 0.95)], 8.5, STEEL, s=s, sides=18)
        tube([(16.9, 1.24), (34.6, 1.24)], 8.5, BLUE, False, GLOW, s=s, sides=18)
        tube([(17.2, 1.4), (23.6, 1.4)], 8.5, WHITE, False, GLOW, s=s, sides=18)
        for f in (16.9, 20.0, 23.2):
            tube([(f, 1.2), (f + 0.06, 1.5), (f + 0.4, 1.5), (f + 0.46, 1.2)], 8.5, STEEL, s=s, sides=18, wear=0.9)
        for k in range(8):
            f = 24.8 + k * 2.3
            tube([(f, 1.12), (f + 0.15, 1.44), (f + 1.1, 1.44), (f + 1.25, 1.12)], 8.5, GUNMETAL, s=s, sides=18, wear=0.9)
        tube([(42.6, 1.3), (42.8, 1.45), (43.8, 1.45), (44.0, 1.3), (44.0, 0.85), (42.9, 0.8)], 8.5, DARK, s=s, sides=18, wear=0.9)
    # The bar that ties them, and the rail over them.
    side([(16.8, 6.9), (22.0, 6.9), (22.0, 8.0), (16.8, 8.0)], 2.75, BLACK, bevel=0.2, wear=0.7)
    for f in (17.4, 19.2, 20.6):
        both(f, f + 0.8, 7.0, 7.9, 2.6, 2.95, DARK, bevel=0.1, wear=0.9)
    side([(16.4, 9.3), (42.0, 9.3), (42.0, 10.2), (16.4, 10.2)], 0.62, DARK, bevel=0.12, wear=0.8)
    for k in range(15):
        box(17.0 + k * 1.68, 18.0 + k * 1.68, 10.0, 10.65, -0.85, 0.85, DARK, bevel=0.12, wear=0.9)
    # The sights: a crown ahead, a notch behind between two tall plates.
    side([(38.8, 10.1), (41.6, 10.1), (41.2, 10.9), (39.2, 10.9)], 0.9, DARK, bevel=0.1)
    both(39.8, 40.6, 10.7, 12.1, 0.55, 0.8, DARK, bevel=0.07, wear=0.9)
    box(40.0, 40.3, 10.8, 12.3, -0.1, 0.1, BRIGHT, True, bevel=0.03)
    box(9.8, 16.6, 10.2, 11.0, -1.15, 1.15, SLATE, bevel=0.15, wear=0.9)
    both(10.6, 15.8, 10.4, 11.2, 0.9, 1.6, DARK, bevel=0.12, wear=0.9)
    for m in (-1, 1):
        side([(9.6, 10.9), (15.2, 10.9), (16.8, 11.6), (15.4, 12.7), (10.4, 13.5), (9.4, 12.9)], 0.2, STEEL, bevel=0.1, s=m * 1.5, wear=1.0)
        for f, u in ((10.8, 12.5), (14.8, 11.8)):
            side([(f + 0.34 * math.cos(math.tau * i / 10), u + 0.34 * math.sin(math.tau * i / 10)) for i in range(10)], 0.08, BRIGHT, True, bevel=0.03, s=m * 1.74)
    box(10.0, 10.7, 10.9, 11.65, -1.35, 1.35, DARK, bevel=0.1, wear=0.9)
    both(10.0, 10.7, 11.5, 12.35, 0.62, 1.3, DARK, bevel=0.1, wear=0.9)
    # The canister below, which the left hand holds.
    tube([(17.0, 1.2), (17.3, 1.75), (18.2, 1.9), (31.4, 1.9), (32.4, 1.7), (32.7, 1.2)], 4.7, OLIVE, False, sides=26, wear=0.4)
    for f in (18.4, 21.6, 24.8, 28.0, 31.0):
        tube([(f, 1.88), (f + 0.08, 1.98), (f + 0.32, 1.98), (f + 0.4, 1.88)], 4.7, OLIVE, False, sides=26, wear=0.5)
    tube([(16.0, 1.5), (17.4, 1.5)], 4.9, BLACK, False)
    side([(33.0, 4.6), (34.4, 4.6), (34.4, 8.2), (33.0, 8.2)], 0.8, DARK, bevel=0.2)
    tube([(32.0, 0.9), (35.4, 0.9), (35.8, 0.6)], 5.4, STEEL)
    # The lever: a ring about the trigger, then a corded bar.
    trigger(4.4, 3.4)
    side([(1.9, 3.9), (2.2, 0.9), (3.2, 0.1), (8.0, 0.0), (9.4, 1.2), (9.6, 3.9)], 0.62, BRIGHT, True, SLIDE, bevel=0.25, wear=0.6, holes=[(2.9, 8.5, 0.95, 5.0, -3, 3)])
    bar = lambda t: (0, 8.0 - 4.4 * t, 0.6 - 10.6 * t)
    run([(0, 8.2, 1.4), bar(0), bar(0.5), bar(0.98), (0, 2.6, -11.1), (0, 0.2, -11.4), (0, -2.6, -10.4), (0, -4.6, -8.9)], 0.52, BRIGHT, True, SLIDE, sides=10, wear=0.5)
    for k in range(13):
        t = 0.14 + k * 0.062
        run([bar(t), bar(t + 0.02), bar(t + 0.052)], 0.82, CORD, part=SLIDE, sides=12, smooth=False)
    # The block of shells it is fed with.
    side([(10.4, 1.0), (14.8, 1.2), (15.0, 1.7), (15.0, 5.2), (10.2, 5.2), (10.2, 1.4)], 1.5, SLATE, part=MAGAZINE, bevel=0.25, wear=0.9)
    side([(10.0, 2.2), (15.2, 2.2), (15.2, 2.8), (10.0, 2.8)], 1.6, BRONZE, part=MAGAZINE, bevel=0.1)
    for m in (-1, 1):
        for f in (11.6, 13.7):
            ring = lambda u, r: [(m * 0.72 + r * math.cos(math.tau * i / 14), f + r * math.sin(math.tau * i / 14), u) for i in range(14)]
            loft([ring(4.8, 0.66), ring(5.7, 0.66), ring(5.8, 0.55)], BRASS, True, MAGAZINE)
    flash(44.6, 8.5)


def knife():
    # The blade: a leaf with a spine, its edges ground.
    leaf = [(6.4, 1.05, 0.44), (7.2, 0.95, 0.44), (9.0, 1.25, 0.42), (11.0, 1.62, 0.39), (12.4, 1.66, 0.36), (14.6, 1.2, 0.29), (16.8, 0.58, 0.18), (18.6, 0.06, 0.03)]
    rows = []
    for u, w, t in leaf:
        rows.append([(0, w, u), (t * 0.62, w * 0.5, u), (t, 0, u), (t * 0.62, -w * 0.5, u), (0, -w, u), (-t * 0.62, -w * 0.5, u), (-t, 0, u), (-t * 0.62, w * 0.5, u)])
    loft(rows, (0.56, 0.59, 0.65), True, bevel=0.035, wear=1.0, sharp=9.0)
    # The guard, swept toward the blade.
    side([(-2.6, 6.5), (-3.0, 7.1), (-2.4, 7.05), (-1.2, 6.65), (1.2, 6.65), (2.4, 7.05), (3.0, 7.1), (2.6, 6.5), (1.3, 5.7), (-1.3, 5.7)], 0.95, BODY, True, bevel=0.2, wear=0.7)
    # The grip, bound with cord.
    ring = lambda u, a, b: [(b * math.cos(math.tau * i / 16), a * math.sin(math.tau * i / 16), u) for i in range(16)]
    swell = lambda u: 1.16 + 0.12 * math.cos((u + 0.4) * 0.33)
    turns = []
    for k in range(17):
        u = -4.9 + k * 0.62
        for du, r in ((0.0, 0.9), (0.12, 1.0), (0.42, 1.0), (0.55, 0.9)):
            turns.append(ring(u + du, swell(u) * 1.12 * r, swell(u) * 0.96 * r))
    loft(turns, DARK, wear=0.0)
    for u in (-5.3, 5.35):
        loft([ring(u - 0.3, 1.2, 1.05), ring(u - 0.2, 1.36, 1.2), ring(u + 0.2, 1.36, 1.2), ring(u + 0.3, 1.2, 1.05)], RUST, True)
    # The ring at its end.
    bm = bmesh.new()
    rows = []
    for i in range(24):
        a = math.tau * i / 24
        rows.append([bm.verts.new((0.34 * math.sin(b), math.cos(a) * (1.25 + 0.34 * math.cos(b)), -7.0 + math.sin(a) * (1.25 + 0.34 * math.cos(b)))) for b in (math.tau * j / 10 for j in range(10))])
    for i in range(24):
        for j in range(10):
            bm.faces.new((rows[i][j], rows[(i + 1) % 24][j], rows[(i + 1) % 24][(j + 1) % 10], rows[i][(j + 1) % 10]))
    finish(bm, STEEL, True, STAYS, 0, 0.4)


SKY = [Vector((math.sqrt(1 - z * z) * math.cos(i * 2.399963), math.sqrt(1 - z * z) * math.sin(i * 2.399963), z)) for i in range(48) for z in [1 - (i + 0.5) / 48]]


def write(name):
    """Puts the pieces together: shaded, worn, and in triangles short enough to carry it."""
    points, faces = [], []
    for bm, _, _, part, _ in pieces:
        if part != FLASH:
            base = len(points)
            bm.verts.ensure_lookup_table()
            bm.verts.index_update()
            points += [v.co.copy() for v in bm.verts]
            faces += [[base + v.index for v in f.verts] for f in bm.faces]
    tree = BVHTree.FromPolygons(points, faces)
    vertices, triangles, index = [], [], {}
    for bm, colour, metal, part, wear in pieces:
        for _ in range(7):
            long = [e for e in bm.edges if e.calc_length() > (0.8 if colour == WOOD else 2.6)]
            if not long or part == FLASH:
                break
            bmesh.ops.subdivide_edges(bm, edges=long, cuts=1)
            bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
        bmesh.ops.triangulate(bm, faces=bm.faces)
        bm.normal_update()
        shade = {}
        for f in bm.faces:
            corners = []
            for v in f.verts:
                n = Vector()
                for g in v.link_faces:
                    if g.normal.dot(f.normal) > 0.62:
                        n += g.normal * g.calc_area()
                n = n.normalized() if n.length > 1e-9 else f.normal.copy()
                if part in (FLASH, GLOW):
                    c = colour
                else:
                    key = (v.index, tuple(round(x, 1) for x in n), f.material_index)
                    if key not in shade:
                        turn = n.to_track_quat("Z", "Y")
                        hits = sum(1 - min(h[3] / 5.0, 1) for h in (tree.ray_cast(v.co + n * 0.03, turn @ d, 5.0) for d in SKY) if h[0] is not None)
                        light = 1 - 0.72 * hits / len(SKY)
                        light *= 1 + 0.09 * noise.noise(v.co * 0.55) + 0.05 * noise.noise(v.co * 2.3)
                        if colour == WOOD:
                            grain = noise.noise(Vector((v.co.x * 0.4, v.co.y * 0.13, v.co.z * 0.35)))
                            light *= 1.12 + 0.2 * math.sin(grain * 9 + v.co.z * 4.2 + v.co.x) + 0.12 * noise.noise(Vector((v.co.x * 2, v.co.y * 0.3, v.co.z * 3)))
                        # Worn edges show the metal, more in some places than in others.
                        k = 0.0
                        if f.material_index == 1:
                            k = wear * min(max(0.62 + 0.75 * noise.noise(v.co * 0.8 + Vector((7, 1, 3))), 0.12), 1.0)
                        under = [min(1.0, x * 1.35 + 0.17) for x in colour]
                        shade[key] = [min(max((a + (b - a) * k) * light, 0), 1) for a, b in zip(colour, under)]
                    c = shade[key]
                place = (-v.co.z, v.co.x, -v.co.y)
                normal = (-n.z, n.x, -n.y)
                record = struct.pack("<3h3b3B4B4B", *(round(x * 400) for x in place), *(round(x * 127) for x in normal), *(round(x * 255) for x in c), 2 * part + metal, 0, 0, 0, 255, 0, 0, 0)
                corners.append(index.setdefault(record, len(index)))
                if index[record] == len(vertices):
                    vertices.append(record)
            triangles += corners
    assert len(vertices) < 65536
    with open(f"{out}/{name}.mesh", "wb") as file:
        file.write(b"ARMS" + struct.pack("<II", len(vertices), len(triangles)) + b"".join(vertices) + struct.pack(f"<{len(triangles)}H", *triangles))
    print("HELD", name, len(vertices), "vertices", len(triangles) // 3, "triangles")


for make in (knife, rifle, shotgun):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    pieces.clear()
    make()
    write(make.__name__)
