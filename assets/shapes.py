# Extra shape helpers shared by the animal scripts.
import math


def loft(k, name, sections, mat, n=14, subdiv=2):
    """Smooth body from cross-sections (x, centre z, half width, half height, top narrowing).
    Rounder and cleaner than the skin modifier for a barrel."""
    verts, faces = [], []
    for (x, zc, w, h, narrow) in sections:
        for i in range(n):
            a = i / n * 2 * math.pi
            c, s = math.cos(a), math.sin(a)
            y = math.copysign(abs(c) ** 0.85, c) * w
            z = math.copysign(abs(s) ** 0.9, s) * h
            if z > 0:
                y *= 1.0 - (1.0 - narrow) * (z / h) ** 1.5
            verts.append((x, y, zc + z))
    m = len(sections)
    for j in range(m - 1):
        for i in range(n):
            a, b = j * n + i, j * n + (i + 1) % n
            faces.append((a, b, b + n, a + n))
    faces.append(tuple(range(n))[::-1])
    faces.append(tuple(range((m - 1) * n, m * n)))
    ob = k.mesh(name, verts, faces, mat, smooth=True)
    md = ob.modifiers.new("sub", "SUBSURF")
    md.levels = subdiv
    md.render_levels = subdiv
    return ob
