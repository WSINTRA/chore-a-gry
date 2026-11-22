# Checks a skinned export ("HWM3") without Blender: turns the head and reports triangles in the
# neck that fold over, and edges whose ends are weighted very differently (one triangle taking a
# whole twist). Needs numpy (Blender's python has it):
#   python3 assets/skin_check.py game/assets/player.hwm [head yaw in radians, default -0.8]
import sys, struct, math
import numpy as np
d = open(sys.argv[1], 'rb').read()
yaw = float(sys.argv[2]) if len(sys.argv) > 2 else -0.8
nb = struct.unpack_from('<I', d, 8)[0]
o = 12
bones = []
for _ in range(nb):
    name = d[o:o + 16].split(b'\0')[0].decode()
    parent, px, py, pz, kind, a, b, bx, by, bz = struct.unpack_from('<i3fIii3f', d, o + 16)
    bones.append((name, (px, py, pz), kind, a, b))
    o += 56
nv, nt = struct.unpack_from('<II', d, o + 16)
o += 36 + 4
raw = np.frombuffer(d, dtype=np.dtype([('v', '<f4', 8), ('j', 'u1', 4), ('w', 'u1', 4)]), count=nv, offset=o)
o += nv * 40
tri = np.frombuffer(d, dtype='<u4', count=nt * 3, offset=o).reshape(nt, 3)
v = raw['v'].astype(np.float64)
J = raw['j'].astype(int)
W = raw['w'] / 255.0
ix = {b[0]: i for i, b in enumerate(bones)}
print(nv, nt, [b[0] for b in bones])


def ry(a):
    c, s = math.cos(a), math.sin(a)
    return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])


R = {i: np.eye(3) for i in range(nb)}
R[ix['head']] = ry(yaw)
R[ix['neck']] = ry(yaw / 2)
P = np.zeros((nv, 3))
N = np.zeros((nv, 3))
for k in range(4):
    for i in range(nb):
        sel = (J[:, k] == i) & (W[:, k] > 0)
        piv = np.array(bones[i][1])
        P[sel] += W[sel, k][:, None] * ((v[sel, :3] - piv) @ R[i].T + piv)
        N[sel] += W[sel, k][:, None] * (v[sel, 3:6] @ R[i].T)
N /= np.linalg.norm(N, axis=1, keepdims=True)


def fn(P):
    n = np.cross(P[tri[:, 1]] - P[tri[:, 0]], P[tri[:, 2]] - P[tri[:, 0]])
    return n


n0, n1 = fn(v[:, :3]), fn(P)
a0, a1 = np.linalg.norm(n0, axis=1), np.linalg.norm(n1, axis=1)
c = v[tri, 1].mean(axis=1)
neck = (c > 1.40) & (c < 1.75)
vn = N[tri].mean(axis=1)
dot1 = (n1 * vn).sum(axis=1) / np.maximum(a1, 1e-12)
vn0 = v[tri, 3:6].mean(axis=1)
dot0 = (n0 * vn0).sum(axis=1) / np.maximum(a0, 1e-12)
flip = neck & (dot1 < 0.2) & (dot0 > 0.5)
print('neck tris', neck.sum(), 'flipped after pose', flip.sum(), 'already odd at rest', (neck & (dot0 < 0.2)).sum())
ratio = a1 / np.maximum(a0, 1e-12)
print('area ratio min/max in neck', ratio[neck].min(), ratio[neck].max())
# weights of the head-part region: how many distinct weight patterns per height band
hw = np.zeros(nv)
for k in range(4):
    hw += np.where(J[:, k] == ix['head'], W[:, k], 0) + 0.5 * np.where(J[:, k] == ix['neck'], W[:, k], 0)
bw = np.zeros(nv)
for k in range(4):
    bw += np.where(J[:, k] == ix['body'], W[:, k], 0)
# edges with a big jump in head weight
e = np.concatenate([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]])
jump = np.abs(hw[e[:, 0]] - hw[e[:, 1]])
el = np.linalg.norm(v[e[:, 0], :3] - v[e[:, 1], :3], axis=1)
big = (jump > 0.5) & (v[e[:, 0], 1] > 1.40)
print('edges with head-weight jump > 0.5:', big.sum())
for i in np.nonzero(big)[0][:12]:
    a, b = e[i]
    print('  ', np.round(v[a, :3], 3), hw[a].round(2), bw[a].round(2), '|', np.round(v[b, :3], 3), hw[b].round(2), bw[b].round(2), 'len', el[i].round(3))
