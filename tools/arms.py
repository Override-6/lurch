"""Makes the arm of game/assets/arms (arms.mesh, and arms.bones to copy into arms.model).

    blender -b --factory-startup --disable-autoexec -P tools/arms.py -- BUNDLE.blend OUTDIR [PICTURE]

BUNDLE is human_base_meshes_bundle.blend of Blender Studio's Human Base Meshes v1.4.1 (CC0,
https://www.blender.org/download/demo-files/). Its realistic woman's left arm is cut off, given
bones, stretched out straight ahead with the palm down, mirrored to a right arm, and dressed in a
sleeve and a fingerless glove.

arms.mesh is little-endian: "ARMS", the number of vertices and of indices (u32), then for each
vertex its place in 1/400 cm (3 i16), its normal (3 i8), its sRGB colour (3 u8), its bones (4 u8)
and their weights (4 u8), then the indices (u16).
"""
import heapq
import struct
import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector, noise

args = sys.argv[sys.argv.index("--") + 1:]
bundle, out = args[:2]
SCALE = 110.0
DETAIL = 2

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
with bpy.data.libraries.load(bundle) as (_, wanted):
    wanted.objects = ["GEO-body_female_realistic"]
body = wanted.objects[0]
scene.collection.objects.link(body)
body.matrix_world = Matrix.Identity(4)


def graph(me):
    near = [[] for _ in me.vertices]
    for e in me.edges:
        a, b = e.vertices
        d = (me.vertices[a].co - me.vertices[b].co).length
        near[a].append((b, d))
        near[b].append((a, d))
    return near


def walk(near, start):
    far, queue = {start: 0.0}, [(0.0, start)]
    while queue:
        d, i = heapq.heappop(queue)
        if d > far[i]:
            continue
        for j, step in near[i]:
            if d + step < far.get(j, 1e9):
                far[j] = d + step
                heapq.heappush(queue, (d + step, j))
    return far


# The fingertips of the coarse mesh; its vertices stay the first ones of the finer mesh.
TIPS = {"index": 9871, "middle": 9888, "ring": 9840, "little": 9901, "thumb": 9921}
body.modifiers[0].levels = DETAIL
body.modifiers[0].sculpt_levels = DETAIL
body.modifiers[0].render_levels = DETAIL
fine = bpy.data.meshes.new_from_object(body.evaluated_get(bpy.context.evaluated_depsgraph_get()))
near = graph(fine)
away = walk(near, TIPS["middle"])
keep = {i for i, d in away.items() if d < 0.62 and fine.vertices[i].co.x > 0.1}

# Mirrored to a right arm, so the faces turn round.
number = {old: new for new, old in enumerate(sorted(keep))}
points = [fine.vertices[i].co * SCALE for i in sorted(keep)]
points = [Vector((-p.x, p.y, p.z)) for p in points]
faces = [[number[v] for v in reversed(p.vertices)] for p in fine.polygons if all(v in keep for v in p.vertices)]
me = bpy.data.meshes.new("arm")
me.from_pydata(points, [], faces)
arm = bpy.data.objects.new("arm", me)
scene.collection.objects.link(arm)
bpy.data.objects.remove(body)
near = graph(me)
P = np.array([v.co for v in me.vertices])
reach = {n: walk(near, number[t]) for n, t in TIPS.items()}
closest = {i: min(TIPS, key=lambda n: reach[n][i]) for i in range(len(P))}


def ring(finger, depth, wide=0.12):
    """The middle of a finger at a way from its tip along the skin."""
    near_by = [i for i in range(len(P)) if closest[i] == finger and abs(reach[finger][i] - depth) < wide]
    return P[near_by].mean(axis=0)


unit = lambda v: v / np.linalg.norm(v)
# From the tip along the skin to the two outer joints, and from the second joint to the knuckle.
DEPTHS = {"index": (2.75, 5.2, 4.5), "middle": (2.85, 5.7, 4.9), "ring": (2.8, 5.5, 4.6), "little": (2.4, 4.3, 3.7)}
bones = {}
for name, (one, two, last) in DEPTHS.items():
    outer, inner = ring(name, one), ring(name, two)
    behind = ring(name, two + 1.6)
    bones[name + "3"], bones[name + "2"], bones[name + "1"] = outer, inner, inner + unit(behind - inner) * last
bones["thumb3"], bones["thumb2"] = ring("thumb", 3.2), ring("thumb", 6.2)
tips = {n: P[number[t]] for n, t in TIPS.items()}


def slice_at(origin, along, half=0.35, wide=7.0):
    d = (P - origin) @ along
    side = np.linalg.norm((P - origin) - np.outer(d, along), axis=1)
    cut = P[(abs(d) < half) & (side < wide)]
    return (cut.max(axis=0) + cut.min(axis=0)) / 2 if len(cut) else origin


knuckles = (bones["index1"] + bones["little1"]) / 2
wide = [i for i in range(len(P)) if abs(reach["middle"][i] - 24.5) < 0.4]
way = unit(knuckles - P[wide].mean(axis=0))
wrist = slice_at(bones["middle1"] - way * 9.4, way)
up_arm = [i for i in range(len(P)) if abs(reach["middle"][i] - 32.0) < 0.4]
way = unit(wrist - P[up_arm].mean(axis=0))
elbow = slice_at(wrist - way * 26.0, way)
top = [i for i in range(len(P)) if abs(reach["middle"][i] - 58.0) < 0.5]
way = unit(elbow - P[top].mean(axis=0))
shoulder = elbow - way * 28.0
bones.update(upper=shoulder, fore=elbow, hand=wrist)
# The thumb's root is by the wrist, inside the ball of the hand.
bones["thumb1"] = wrist + (bones["thumb2"] - wrist) * 0.34

ORDER = ["upper", "fore", "hand"] + [f + d for f in ("index", "middle", "ring", "little", "thumb") for d in "123"]
PARENT = {"upper": None, "fore": "upper", "hand": "fore"}
END = {"upper": "fore", "fore": "hand", "hand": "middle1"}
for f in TIPS:
    PARENT.update({f + "1": "hand", f + "2": f + "1", f + "3": f + "2"})
    END.update({f + "1": f + "2", f + "2": f + "3"})
end = lambda b: bones[END[b]] if b in END else tips[b[:-1]]

rig = bpy.data.objects.new("rig", bpy.data.armatures.new("rig"))
scene.collection.objects.link(rig)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
for b in ORDER:
    e = rig.data.edit_bones.new(b)
    e.head, e.tail = bones[b], end(b)
    if PARENT[b]:
        e.parent = rig.data.edit_bones[PARENT[b]]
# The palm's other bones: they only hold its skin.
for f in ("index", "ring", "little"):
    e = rig.data.edit_bones.new("palm_" + f)
    e.head, e.tail = bones["hand"] * 0.75 + bones[f + "1"] * 0.25, bones[f + "1"]
    e.parent = rig.data.edit_bones["hand"]
bpy.ops.object.mode_set(mode="OBJECT")
arm.select_set(True)
rig.select_set(True)
bpy.ops.object.parent_set(type="ARMATURE_AUTO")

groups = {g.index: ("hand" if g.name.startswith("palm_") else g.name) for g in arm.vertex_groups}
W = np.zeros((len(P), len(ORDER)))
for v in me.vertices:
    for g in v.groups:
        W[v.index, ORDER.index(groups[g.group])] += g.weight
print("ARMS vertices", len(P), "without weight", int((W.sum(axis=1) < 1e-4).sum()))
W /= np.maximum(W.sum(axis=1, keepdims=True), 1e-9)


# Straight ahead (-z), palm down, thumb to the left.
def frame(ahead, side):
    z = -unit(ahead)
    x = -unit(side - z * (side @ z))
    return np.array([x, np.cross(z, x), z]).T


side = bones["index1"] - bones["little1"]
turn = {"hand": frame(bones["middle1"] - wrist, side).T}
turn["fore"] = frame(wrist - elbow, side).T
turn["upper"] = frame(elbow - shoulder, side).T


def between(a, b):
    return np.array(Vector(a).rotation_difference(Vector(b)).to_matrix())


for f in TIPS:
    if f == "thumb":
        turn.update({f + d: turn["hand"] for d in "123"})
        continue
    lead = turn["hand"] @ (bones[f + "2"] - bones[f + "1"])
    lead = unit(np.array([lead[0] * 0.45, 0.0, lead[2]]))
    for d in "123":
        now = turn["hand"] @ (end(f + d) - bones[f + d])
        if d == "3":
            # A fingertip's skin ends above the bone's line.
            now = turn["hand"] @ (bones[f + "3"] - bones[f + "2"])
        turn[f + d] = between(now, lead) @ turn["hand"]
rest = {"upper": np.zeros(3)}
for b in ORDER[1:]:
    p = PARENT[b]
    rest[b] = rest[p] + turn[p] @ (bones[b] - bones[p])
posed = np.zeros_like(P)
for k, b in enumerate(ORDER):
    posed += W[:, k:k + 1] * ((P - bones[b]) @ turn[b].T + rest[b])
P = posed
place = {b: rest[b] for b in ORDER}
end_at = {f: rest[f + "3"] + turn[f + "3"] @ (tips[f] - bones[f + "3"]) for f in TIPS}

ways = [np.array([j for j, _ in n]) for n in near]


def smooth(values, times):
    for _ in range(times):
        values = np.array([values[w].mean(axis=0) for w in ways]) * 0.5 + values * 0.5
    return values


def normals():
    for v, p in zip(me.vertices, P):
        v.co = p
    me.update()
    return np.array([n.vector for n in me.vertex_normals])


# What is smooth is found on the sculpt's own even mesh, before it is cut.
N = normals()
hollow = smooth(np.array([((P[w].mean(axis=0) - p) @ n) for w, p, n in zip(ways, P, N)]), 2)
flat = smooth(P, 14)
me.calc_loop_triangles()
tris = [tuple(t.vertices) for t in me.loop_triangles]


def cut(field, level):
    """Splits the triangles where the field crosses the level, so that a hem is a clean line."""
    global P, N, W, hollow, flat, tris
    value = field(P) - level
    made, new, whole = {}, [], len(P)

    def between_(a, b):
        a, b = min(a, b), max(a, b)
        if (a, b) not in made:
            made[a, b] = whole + len(new)
            new.append((a, b, value[a] / (value[a] - value[b])))
        return made[a, b]

    out_ = []
    for t in tris:
        up = [value[v] > 0 for v in t]
        if all(up) or not any(up):
            out_.append(t)
            continue
        # The corner alone on its side comes first.
        k = next(k for k in range(3) if up[k] != up[k - 1] and up[k] != up[k - 2])
        a, b, c = t[k], t[(k + 1) % 3], t[(k + 2) % 3]
        ab, ac = between_(a, b), between_(a, c)
        out_ += [(a, ab, ac), (ab, b, c), (ab, c, ac)]
    tris = out_
    if new:
        a, b = np.array([n[0] for n in new]), np.array([n[1] for n in new])
        k = np.array([n[2] for n in new])
        mix = lambda v: np.concatenate([v, v[a] + (v[b] - v[a]) * (k if v.ndim == 1 else k[:, None])])
        P, N, W, hollow, flat = map(mix, (P, N, W, hollow, flat))


def bare(p):
    """How far past the glove's hem a finger's skin is; below 0 in the glove."""
    most = np.full(len(p), -9.0)
    for f in TIPS:
        thumb = f == "thumb"
        joint = place[f + "2"]
        along = unit(end_at[f] - joint) if thumb else unit(place[f + "3"] - joint)
        d = (p - joint) @ along
        off = np.linalg.norm((p - joint) - np.outer(d, along), axis=1)
        most = np.maximum(most, np.minimum(d - (0.5 if thumb else -0.9), (2.0 if thumb else 1.35) - off))
    return most


def pads(p):
    """Above 0 on the pads over the knuckles."""
    most = np.full(len(p), -9.0)
    for f in ("index", "middle", "ring", "little"):
        d = p - place[f + "1"]
        most = np.maximum(most, np.where(d[:, 1] > 0, 0.7 - np.sqrt((d[:, 0] / 1.0) ** 2 + ((d[:, 2] - 0.1) / 1.25) ** 2), -9.0))
    return most


CUFF, LINE = place["hand"][2] + 3.2, 0.03
STRAP = (place["hand"][2] + 0.4, place["hand"][2] + 2.2)
ahead = lambda p: p[:, 2]
for field, level in [(bare, 0.0), (bare, -0.38), (ahead, CUFF), (ahead, CUFF + 1.1), (ahead, STRAP[0]), (ahead, STRAP[1]), (pads, 0.0)]:
    cut(field, level - LINE)
    cut(field, level + LINE)
past = lambda value, level: np.clip((value - level) / (2 * LINE) + 0.5, 0, 1)
skin, padded, z = bare(P), pads(P), P[:, 2].copy()
sleeve = past(z, CUFF)
glove = (1 - past(skin, 0.0)) * (1 - sleeve)
roll = past(skin, -0.38) * glove
hem = sleeve * (1 - past(z, CUFF + 1.1))
strap = past(z, STRAP[0]) * (1 - past(z, STRAP[1])) * glove
pad = past(padded, 0.0) * glove

# Cloth hides what is under it, and folds.
P = P + (flat - P) * (glove * 0.35 + sleeve * 0.9)[:, None]
folds = np.array([
    noise.noise(Vector((p[0] * 0.10, p[1] * 0.10, p[2] * 0.42 + p[0] * 0.12))) + 0.5 * noise.noise(Vector((p[0] * 0.3, p[1] * 0.3, p[2] * 0.7 + 9)))
    for p in P])
behind = np.clip((z - CUFF - 1) / 6, 0, 1)
P = P + N * (glove * 0.1 + roll * 0.05 + strap * 0.07 + pad * 0.08 + sleeve * (0.35 + 0.2 * folds * behind) + hem * 0.1)[:, None]
me = bpy.data.meshes.new("dressed")
me.from_pydata([tuple(p) for p in P], [], tris)
me.update()
N = np.array([n.vector for n in me.vertex_normals])

colour = np.tile([0.77, 0.57, 0.46], (len(P), 1))
red = np.zeros(len(P))
for f in TIPS:
    for d in "23":
        red = np.maximum(red, np.exp(-(np.linalg.norm(P - place[f + d], axis=1) / 1.0) ** 2))
    red = np.maximum(red, 0.8 * np.exp(-(np.linalg.norm(P - end_at[f], axis=1) / 0.9) ** 2))
colour += red[:, None] * [0.03, -0.055, -0.055]
paint = lambda c, k: colour + (np.array(c) - colour) * k[:, None]
colour = paint([0.125, 0.135, 0.16], glove)
colour = paint([0.21, 0.225, 0.26], roll)
colour = paint([0.30, 0.33, 0.38], pad)
colour = paint([0.47, 0.25, 0.16], strap)
colour = paint([0.185, 0.205, 0.26], sleeve)
colour = paint([0.125, 0.14, 0.18], hem)
# Creases are darker than what stands out.
shade = np.clip(1 - np.clip(hollow, -0.02, 0.05) * 9 * (1 - sleeve) - np.clip(-folds, 0, 0.6) * 0.3 * sleeve * behind, 0.55, 1.12)
colour = np.clip(colour * shade[:, None], 0, 1)

# Four bones a vertex, and only those next to the strongest.
most = np.argsort(-W, axis=1)[:, :4]
share = np.take_along_axis(W, most, axis=1)
share /= share.sum(axis=1, keepdims=True)
bytes_ = np.round(share * 255).astype(int)
bytes_[:, 0] += 255 - bytes_.sum(axis=1)
tris = [i for t in tris for i in t]
with open(out + "/arms.mesh", "wb") as file:
    file.write(b"ARMS" + struct.pack("<II", len(P), len(tris)))
    for p, n, c, b, w in zip(P, N, colour, most, bytes_):
        file.write(struct.pack("<3h3b3B4B4B", *np.round(p * 400).astype(int), *np.round(n * 127).astype(int), *np.round(c * 255).astype(int), *b, *w))
    file.write(struct.pack(f"<{len(tris)}H", *tris))
with open(out + "/arms.bones", "w") as file:
    for b in ORDER:
        file.write(f"bone {b:7} {PARENT[b] or '-':7} {place[b][0]:.2f} {place[b][1]:.2f} {place[b][2]:.2f}\n")
print("ARMS triangles", len(tris) // 3)

if len(args) > 2:
    layer = me.color_attributes.new("c", "FLOAT_COLOR", "POINT")
    for i, c in enumerate(colour):
        layer.data[i].color = (*(c ** 2.2), 1)
    me.color_attributes.active_color = layer
    for p in me.polygons:
        p.use_smooth = True
    arm.modifiers.clear()
    arm.parent = None
    arm.data = me
    arm.matrix_world = Matrix.Identity(4)
    rig.hide_render = True
    cam = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    scene.collection.objects.link(cam)
    scene.camera = cam
    cam.data.type, cam.data.clip_end = "ORTHO", 1000
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "VERTEX"
    scene.render.film_transparent = False
    scene.render.resolution_x, scene.render.resolution_y = 700, 520
    for name, toward, size, up in [("top", (0, 1, 0.01), 26, -62), ("palm", (0, -1, 0.01), 26, -62), ("side", (-1, 0.5, 0.3), 26, -62), ("all", (-0.6, 1, 0.5), 80, -36)]:
        toward = Vector(toward).normalized()
        cam.location = Vector((0, 0, up)) + toward * 200
        cam.rotation_euler = toward.to_track_quat("Z", "X").to_euler()
        cam.data.ortho_scale = size
        scene.render.filepath = f"{args[2]}_{name}.png"
        bpy.ops.render.render(write_still=True)
