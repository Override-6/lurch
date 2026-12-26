"""Closes the hands of game/assets/arms on what they hold, and writes it into arms.model.

    blender -b --factory-startup -P tools/grips.py -- game/assets/arms

Each item is moved until its handle touches the palm. Then the fingers are bent so that
their skin lies on it and none goes into it; the thumb is searched for the same way: over the first two
fingers round a handle, along the side of a gun. The turns are those of `solve` in
game/src/ownarms/mod.rs. It rewrites the lines of each item.
"""
import re
import struct
import sys

import numpy as np

folder = sys.argv[sys.argv.index("--") + 1]
text = open(folder + "/arms.model").read()
raw = open(folder + "/arms.mesh", "rb").read()
count = struct.unpack("<I", raw[4:8])[0]
kind = np.dtype([("p", "<i2", 3), ("n", "i1", 3), ("c", "u1", 3), ("b", "u1", 4), ("w", "u1", 4)])
data = np.frombuffer(raw, kind, count, 12)
P, N = data["p"] / 400.0, data["n"] / 127.0
names, parents, rest = [], [], []
for line in re.findall(r"^bone .*$", text, re.M):
    w = line.split()
    names.append(w[1])
    parents.append(names.index(w[2]) if w[2] in names else None)
    rest.append([float(x) for x in w[3:6]])
rest = np.array(rest)
W = np.zeros((count, len(names)))
for k in range(4):
    np.add.at(W, (np.arange(count), data["b"][:, k]), data["w"][:, k] / 255.0)
strong = W.argmax(axis=1)
unit = lambda v: v / np.linalg.norm(v)
AXIS = unit(np.array([-0.56, -0.56, 0.49]))
FINGERS = ["index", "middle", "ring", "little"]
# Closing fingers press against each other: how far each leans, as `GATHER` in mod.rs.
GATHER = {"index": -7.0, "middle": 0.0, "ring": 7.0, "little": 13.0}


def about(v):
    """The turn by a vector: its way the axis, its length the angle in degrees."""
    a = np.radians(np.linalg.norm(v))
    if a < 1e-9:
        return np.eye(3)
    x, y, z = np.array(v) / np.linalg.norm(v)
    k = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return np.eye(3) + np.sin(a) * k + (1 - np.cos(a)) * k @ k


def turns(name, angles):
    """The turns of a finger's three joints."""
    a, b = rest[names.index(name + "1")], rest[names.index(name + "2")]
    if name == "thumb":
        return [about(angles[:3]), about(AXIS * angles[3]), about(AXIS * angles[4])]
    # A closing finger comes in line with the others.
    splay = np.degrees(np.arctan2(b[0] - a[0], a[2] - b[2]))
    ease = min(max(angles[0] / 60, 0), 1)
    side = about([0, splay, 0])
    axis = side.T @ np.array([1.0, 0, 0])
    return [about([0, 0, -GATHER[name] * ease]) @ about([0, splay * ease, 0]) @ about(-axis * angles[0])] + [about(-axis * x) for x in angles[1:]]


def pose(name, angles):
    """The finger's skin (its places, and which joint each follows most) and its joints."""
    ids = [names.index(name + d) for d in "123"]
    r, t, out = np.eye(3), np.zeros(3), []
    for i, turn in zip(ids, turns(name, angles)):
        t = r @ (rest[i] - turn @ rest[i]) + t
        r = r @ turn
        out.append((r, t))
    mine = np.isin(strong, ids)
    p = P[mine] * (1 - W[mine][:, ids].sum(axis=1))[:, None]
    n = np.zeros_like(p)
    for i, (r, t) in zip(ids, out):
        p += W[mine][:, i:i + 1] * (P[mine] @ r.T + t)
        n += W[mine][:, i:i + 1] * (N[mine] @ r.T)
    joints = [r @ rest[i] + t for i, (r, t) in zip(ids, out)]
    end = P[mine][np.argmin(P[mine][:, 2] if name != "thumb" else P[mine] @ np.array([0.57, 0.31, 0.76]))]
    joints.append(out[2][0] @ end + out[2][1])
    return p, n, strong[mine] - ids[0], joints


class Handle:
    """A straight handle: through `at` along `along`, half as wide as `half` across and thick."""

    def __init__(self, at, along, half, ends, square):
        self.at, self.along = np.array(at, float), unit(np.array(along, float))
        self.half, self.ends, self.square = half, ends, square
        self.thick = np.array([0, 1.0, 0])
        self.wide = np.cross(self.along, self.thick)

    def off(self, p):
        d = p - self.at
        u, v, w = d @ self.along, abs(d @ self.thick), abs(d @ self.wide)
        if self.square:
            r = 0.35
            q = np.stack([w - self.half[0] + r, v - self.half[1] + r], axis=-1)
            s = np.linalg.norm(np.maximum(q, 0), axis=-1) + np.minimum(q.max(axis=-1), 0) - r
        else:
            s = (np.sqrt((w / self.half[0]) ** 2 + (v / self.half[1]) ** 2) - 1) * min(self.half)
        return np.where((u > self.ends[0]) & (u < self.ends[1]), s, 9.0)


def seat(handle):
    """Puts the handle against the palm."""
    palm = P[(strong == names.index("hand")) & (P[:, 1] < 0.5)]
    for y in np.arange(-6, 0, 0.02):
        handle.at[1] = y
        if handle.off(palm).min() < -0.12:
            break


def close(handle, first=62.0):
    """The four fingers round the handle: skin on it, none in it, each bent like its neighbour."""
    held, last = {}, first
    for f in FINGERS:
        def cost(a):
            p, _, joint, _ = pose(f, a)
            off = handle.off(p)
            far = sum(w * min(abs(off[joint == j].min()), 1.5) for j, w in ((0, 0.5), (1, 1.0), (2, 1.0)))
            deep = np.clip(-off - 0.06, 0, None).max()
            return far + deep * 10 + 0.012 * abs(a[0] - last) + 0.008 * abs(a[1] - 1.1 * a[0] - 12) + 0.012 * abs(a[2] - 0.55 * a[1])

        rng = np.random.default_rng(2)
        best = min((np.array([a, b, 0.5 * b]) for a in range(15, 86, 10) for b in range(20, 106, 12)), key=cost)
        value, wide = cost(best), 8.0
        for _ in range(250):
            a = np.clip(best + rng.normal(size=3) * wide, 0, [88, 108, 72])
            c = cost(a)
            if c < value:
                best, value = a, c
            else:
                wide = max(wide * 0.985, 0.7)
        held[f], last = list(best), best[0]
        print("GRIPS", f, np.round(value, 2))
    return held


def capsule(p, a, b, r):
    k = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
    return np.linalg.norm(p - a - k[:, None] * (b - a), axis=1) - r


def thumb(handle, held, over):
    """Its skin just touches the handle and the fingers, its tip where it is wanted."""
    bars = []
    for f, a in held.items():
        j = pose(f, a)[3]
        bars += [(j[k], j[k + 1], 0.82 if f != "little" else 0.7) for k in range(3)]
    # Over the middle bones of the first two fingers, or ahead along the handle's near side.
    if over:
        i, m = pose("index", held["index"])[3], pose("middle", held["middle"])[3]
        goal = (i[1] + i[2]) * 0.2 + (m[1] + m[2]) * 0.3
    else:
        goal = handle.at + np.array([-3.2, -0.2, -5.5]) if handle.square else handle.at
    rng = np.random.default_rng(1)

    def cost(a):
        p, n, joint, j = pose("thumb", a)
        off = handle.off(p)
        for bar in bars:
            off = np.minimum(off, capsule(p, *bar))
        deep = np.clip(-off - 0.05, 0, None)
        tip = joint == 2
        rub = np.sort(off[tip])[:20].mean()
        return deep.max() * 14 + deep.mean() * 60 + abs(rub) * 2.5 + np.linalg.norm(j[3] - goal) * 0.8 + 0.012 * np.linalg.norm(a[:3]) + 0.004 * (a[3] + a[4])

    low, high = np.array([-55, -55, -55, 0, 0]), np.array([55, 55, 55, 50, 65])
    best = min((np.append(AXIS * k, [10, 20]) for k in range(-20, 50, 10)), key=cost)
    value, wide = cost(best), 14.0
    for _ in range(900):
        a = np.clip(best + rng.normal(size=5) * wide, low, high)
        c = cost(a)
        if c < value:
            best, value = a, c
        else:
            wide = max(wide * 0.994, 0.6)
    print("GRIPS thumb", np.round(value, 2), "tip off by", np.round(np.linalg.norm(pose("thumb", best)[3][3] - goal), 2))
    return best


def words(side, held):
    return "".join(f"hold {side} {f:6} " + " ".join(f"{x:.0f}" for x in a) + "\n" for f, a in held.items())


def rewrite(item, lines):
    global text
    a = text.index(f"item {item}\n") + len(f"item {item}\n")
    b = text.find("\nitem ", a)
    b = len(text) if b < 0 else b
    body = re.sub(r"^(place|hold|support|magazine) .*\n", "", text[a:b], flags=re.M)
    text = text[:a] + lines + body + text[b:]


# The knife lies across the palm from the first finger's middle to the heel of the hand.
TILT = 24.0
slope = about([0, -TILT, 0])
knife = Handle([0.6, 0, -60.2], slope @ np.array([1.0, 0, 0]), (1.45, 1.25), (-6.0, 6.0), False)
seat(knife)
held = close(knife)
held["thumb"] = thumb(knife, held, True)
rewrite("knife", "place {:.2f} {:.2f} {:.2f} {:.0f}\n".format(*knife.at, -TILT) + words("right", held))

# A gun's own grip already leans; it must stay straight ahead. The left hand comes from below, its
# fingers across the gun, or from the left with its thumb up to the magazine (`left_on` in mod.rs).
def turned(ahead, up):
    z = -unit(np.array(ahead, float))
    x = unit(np.cross(np.array(up, float), z))
    return np.array([x, np.cross(z, x), z]).T


def left(word, side, at, turn, along, half, ends, first):
    """The left hand on a part of the gun that goes `along` through `at`."""
    # In the left hand's own rest, mirrored to a right one.
    bar = Handle([0.4 if side == "magazine" else 0, 0, -61.0], turn.T @ unit(np.array(along, float)) * [-1, 1, 1], half, ends, True)
    seat(bar)
    held = close(bar, first)
    held["thumb"] = thumb(bar, held, False)
    return "{} {} {} {}  {:.2f} {:.2f} {:.2f}\n".format(word, *at, *bar.at) + words(side, held)


BELOW, ASIDE = turned((0, 0.8, -0.6), (1, 0, 0)), turned((0, 0.25, -0.97), (0, -1, 0))
for item, slope, fore, at, box, mid, lean in [
    ("rifle", 0.27, (1.95, 1.7), (-5.1, 0, -23.0), (2.35, 1.2), (2.6, 0, 16.4), (-1, 0, 0.2)),
    ("shotgun", 0.5, (1.95, 1.95), (-4.7, 0, -24.0), (2.4, 1.55), (-2.4, 0, -12.6), (-1, 0, 0.02)),
]:
    grip = Handle([0.3, 0, -61.0], [1.0, 0, slope], (1.65, 1.22), (-4.8, 5.8), True)
    seat(grip)
    held = close(grip)
    # On the trigger's side, not round the grip.
    held["index"] = [min(held["index"][0], 40.0), 46.0, 24.0]
    held["thumb"] = thumb(grip, held, False)
    lines = "place 0.00 {:.2f} -62.00 0\n".format(grip.at[1]) + words("right", held)
    lines += left("support", "left", at, BELOW, (0, 0, -1), (fore[1], fore[0]), (-9, 9), 40.0)
    lines += left("magazine", "magazine", mid, ASIDE, lean, box, (-5.5, 5.5), 55.0)
    rewrite(item, lines)
open(folder + "/arms.model", "w").write(text)
print("\n".join("GRIPS " + l for l in re.findall(r"^(?:item|place|hold|support|magazine) .*$", text, re.M)))
