# Loads the game's shipped models (game/assets/*.hwm + .png) into the CURRENT Blender scene, laid
# out in a row in a collection called "Chore-A-Gry", so they can be looked at and turned about.
# It does not reset or delete anything else in the scene.
#
#   node harness/blender.mjs run assets/show.py            (the Blender you have open)
#   node harness/blender.mjs run assets/show.py only=horse,cart
import bpy, os, struct, glob

HERE = os.path.dirname(os.path.abspath(__file__))
GAME = os.path.join(HERE, "..", "game", "assets")
only = [s for s in str(ARGS.get("only", "")).split(",") if s] if "ARGS" in globals() else []

old = bpy.data.collections.get("Chore-A-Gry")
if old:
    for ob in list(old.objects):
        bpy.data.objects.remove(ob, do_unlink=True)
    bpy.data.collections.remove(old)
col = bpy.data.collections.new("Chore-A-Gry")
bpy.context.scene.collection.children.link(col)


def read(path):
    b = open(path, "rb").read()
    v2 = b[:4] == b"HWM2"
    n = struct.unpack_from("<I", b, 4)[0]
    o = 8
    parts = []
    for _ in range(n):
        name = b[o:o + 16].split(b"\0")[0].decode()
        nv, nt = struct.unpack_from("<II", b, o + 16)
        o += 24
        pivot = (0.0, 0.0, 0.0)
        if v2:
            pivot = struct.unpack_from("<3f", b, o)
            o += 12
        verts = [struct.unpack_from("<8f", b, o + i * 32) for i in range(nv)]
        o += nv * 32
        tris = [struct.unpack_from("<3I", b, o + i * 12) for i in range(nt)]
        o += nt * 12
        parts.append((name, pivot, verts, tris))
    return parts


x = 0.0
shown = []
for path in sorted(glob.glob(os.path.join(GAME, "*.hwm"))):
    name = os.path.basename(path)[:-4]
    if only and name not in only:
        continue
    png = path[:-4] + ".png"
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    if os.path.exists(png):
        tex = mat.node_tree.nodes.new("ShaderNodeTexImage")
        tex.image = bpy.data.images.load(png, check_existing=True)
        bsdf = mat.node_tree.nodes["Principled BSDF"]
        mat.node_tree.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
        mat.node_tree.links.new(tex.outputs["Alpha"], bsdf.inputs["Alpha"])
        bsdf.inputs["Roughness"].default_value = 0.8
    parts = read(path)
    # game space (x, y up, z) -> Blender (x, -z, y)
    xs = [v[0] + p[1][0] for p in parts for v in p[2]]
    width = (max(xs) - min(xs)) if xs else 1.0
    x += width / 2 + 0.6
    tris_total = 0
    per_row = name == "trees"
    for i, (pname, pivot, verts, tris) in enumerate(parts):
        me = bpy.data.meshes.new(name + "." + pname)
        me.from_pydata([(v[0], -v[2], v[1]) for v in verts], [], [tuple(t) for t in tris])
        uv = me.uv_layers.new(name="UVMap")
        for poly in me.polygons:
            for li in poly.loop_indices:
                v = verts[me.loops[li].vertex_index]
                uv.data[li].uv = (v[6], 1.0 - v[7])
            poly.use_smooth = True
        # (custom normals are not applied: that call crashes Blender 5.3 on large meshes)
        try:
            me.set_sharp_from_angle(angle=0.75)
        except Exception:
            pass
        me.materials.append(mat)
        ob = bpy.data.objects.new(name + "." + pname, me)
        ob.location = (x + pivot[0] + (i * 9.0 if per_row else 0.0), -pivot[2] + (0.0), pivot[1])
        col.objects.link(ob)
        tris_total += len(tris)
    x += width / 2 + (len(parts) * 9.0 if per_row else 0.0)
    shown.append({"model": name, "parts": len(parts), "tris": tris_total})

# frame them in any open 3D viewport and switch it to material preview
for win in bpy.context.window_manager.windows:
    for area in win.screen.areas:
        if area.type == "VIEW_3D":
            for sp in area.spaces:
                if sp.type == "VIEW_3D":
                    sp.shading.type = "MATERIAL"
result = {"collection": "Chore-A-Gry", "models": shown}
