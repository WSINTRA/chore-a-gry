# Third-party Blender models (Blendswap and the like) made game-ready: imported from a .blend in
# assets/blendswap/incoming/, turned and scaled to real size, stood on the ground, cleaned and
# decimated to a budget, unwrapped into one atlas, its own materials (image textures included,
# through their own UVs) baked into colour, occlusion, normal and roughness maps, and exported as
# game/assets/<name>.{hwm,png,json} (+ _n.png, _r.png) like the props of assets/props.py.
# assets/blendswap/README.md says how a model is chosen, and CREDITS.md who made each one.
#
#   CAG_SLOT=blendswap harness/remote.sh blender run assets/blendswap.py only=busstop quick=1   look first: stats and an unbaked render
#   CAG_SLOT=blendswap harness/remote.sh blender run assets/blendswap.py only=busstop            bake and export
#   ... file=incoming/x/y.blend tris=4000 height=2.7 yaw=90                                     override the recipe
#
# Downloads are untrusted: Blender is told never to run scripts inside them, and they are only
# ever appended from (bpy.data.libraries.load), never opened as the main file.
import sys, os, importlib, math, json, glob, struct, zipfile, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
import person_kit as pk
importlib.reload(pk)
import bpy, bmesh
from mathutils import Vector, Matrix
import numpy as np

ARGS = globals().get("ARGS", {})
ONLY = [s for s in str(ARGS.get("only", "")).split(",") if s]
QUICK = bool(int(ARGS.get("quick", 0)))
INCOMING = os.path.join(HERE, "blendswap", "incoming")
GREY = (0.22, 0.22, 0.23)

# One recipe per model. `blend` is its Blendswap page, https://blendswap.com/blend/<id>; its
# download goes in incoming/<id>/ (or is incoming/<id>.zip), and the first .blend found there is
# used. `height` or `length` (the longer side on the ground) is its real size in metres, or neither
# when the file is already built to scale; `yaw` (degrees about up) turns its front to Blender -y
# (the game's +z, as the props); `tris` is the budget, `tex` the shipped atlas; `keep` / `drop` are
# object-name substrings (run quick=1 first: it lists the names); `glass` are material-name
# substrings drawn as see-through glass (part `glass`, alpha 0.34 in the atlas: assets/MAPS.md
# "Glass"); `planar` the angle in degrees under which flat detail is merged first (0: none, for
# scans). Licences and authors are in assets/blendswap/CREDITS.md: add a model there before it ships.
RECIPES = {
    "bs_busstop": dict(blend=25638, tris=3000, tex=512, glass=["glass", "steklo", "plexi"]),
    "bs_shelter": dict(blend=11310, height=2.6, tris=2500, tex=512, glass=["glass"]),
    "bs_lamp": dict(blend=25810, tris=1500, tex=256),
    "bs_railing": dict(blend=25813, tris=800, tex=256),
    "bs_cabinet": dict(blend=25814, tris=600, tex=256),
    "bs_pole": dict(blend=9220, height=9.0, tris=800, tex=256),
    "bs_pylon": dict(blend=25938, height=45.0, tris=6000, tex=512),
    "bs_flats": dict(blend=6198, tris=20000, tex=1024),
    "bs_factory": dict(blend=2742, tris=8000, tex=512),
    "bs_rollerdoor": dict(blend=30220, tris=2500, tex=512, planar=0),
    "bs_allotshed": dict(blend=23529, height=2.4, tris=2000, tex=512),
    "bs_dockcrane": dict(blend=9893, tris=12000, tex=512),
    "bs_prison": dict(blend=6093, length=90.0, tris=30000, tex=1024),
}
for nm, r in RECIPES.items():
    r.setdefault("yaw", 0.0)


def unzip_all():
    """Every zip in incoming/ is unpacked once into a folder of its own name (paths that would
    leave that folder are skipped)."""
    for z in glob.glob(os.path.join(INCOMING, "*.zip")):
        dest = z[:-4]
        if os.path.isdir(dest):
            continue
        with zipfile.ZipFile(z) as f:
            for m in f.infolist():
                p = os.path.realpath(os.path.join(dest, m.filename))
                if not p.startswith(os.path.realpath(dest) + os.sep) or m.is_dir():
                    continue
                os.makedirs(os.path.dirname(p), exist_ok=True)
                with f.open(m) as src, open(p, "wb") as out:
                    out.write(src.read())


def find_blend(recipe):
    f = ARGS.get("file")
    if f:
        return f if os.path.isabs(f) else os.path.join(HERE, "blendswap", f)
    where = os.path.join(INCOMING, str(recipe.get("blend", "")))
    hits = sorted(glob.glob(os.path.join(where, "**", recipe.get("match", "*.blend")), recursive=True))
    if not hits:
        raise FileNotFoundError("nothing in %s: download https://blendswap.com/blend/%s and save it as incoming/%s.zip (or unpack it into incoming/%s/)" % (where, recipe.get("blend"), recipe.get("blend"), recipe.get("blend")))
    return hits[0]


def principled(m):
    """Makes material `m` end in a node named "Principled BSDF" (what the kit's bakes read),
    keeping whatever fed its colour; image textures read the model's own UVs ("src")."""
    if not m.use_nodes:
        m.use_nodes = True
        b = m.node_tree.nodes.get("Principled BSDF")
        if b is not None:
            b.inputs["Base Color"].default_value = tuple(m.diffuse_color)
            b.inputs["Roughness"].default_value = m.roughness
            b.inputs["Metallic"].default_value = m.metallic
    nt = m.node_tree
    out = next((n for n in nt.nodes if n.type == "OUTPUT_MATERIAL" and n.is_active_output), None) or next((n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"), None)
    if out is None:
        out = nt.nodes.new("ShaderNodeOutputMaterial")
    src = out.inputs["Surface"].links[0].from_node if out.inputs["Surface"].links else None
    bsdf = src if src is not None and src.type == "BSDF_PRINCIPLED" else next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
    if bsdf is None:
        bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
        # colour from the first shader that has one (diffuse, glossy, a mix's first input ...)
        donor = next((n for n in nt.nodes if "Color" in n.inputs and n.type.startswith("BSDF")), None)
        if donor is not None:
            ci = donor.inputs["Color"]
            if ci.links:
                nt.links.new(ci.links[0].from_socket, bsdf.inputs["Base Color"])
            else:
                bsdf.inputs["Base Color"].default_value = tuple(ci.default_value)
        else:
            bsdf.inputs["Base Color"].default_value = tuple(m.diffuse_color)
        bsdf.inputs["Roughness"].default_value = 0.7
    for n in nt.nodes:
        if n.type == "BSDF_PRINCIPLED" and n is not bsdf and n.name == "Principled BSDF":
            n.name = "Principled BSDF.old"
    bsdf.name = "Principled BSDF"
    nt.links.new(bsdf.outputs[0], out.inputs["Surface"])
    missing = []
    for n in list(nt.nodes):
        if n.type == "TEX_IMAGE":
            img = n.image
            if img is None or img.size[0] == 0:       # (reading the size loads it, from the pack or the disk)
                missing.append(img.name if img else "(none)")
                for l in list(n.outputs[0].links):     # a missing picture would bake magenta: let the plain colour through
                    nt.links.remove(l)
                continue
            uv = n.inputs["Vector"]
            if not uv.links:
                u = nt.nodes.new("ShaderNodeUVMap")
                u.uv_map = "src"
                nt.links.new(u.outputs[0], uv)
            elif uv.links[0].from_node.type == "UVMAP":
                uv.links[0].from_node.uv_map = "src"
    return missing


def gather(path, recipe):
    """Appends the file's objects and makes one mesh object of everything that renders, in world
    space, with one UV layer "src" (the model's own, for its textures)."""
    bpy.context.preferences.filepaths.use_scripts_auto_execute = False
    # the file's first scene, so that what its author hid (spare copies, levels of detail, helpers
    # in a switched-off collection) stays out
    with bpy.data.libraries.load(path, link=False) as (src, dst):
        dst.scenes = list(src.scenes[:1])
    scene = bpy.context.scene
    srcs = dst.scenes[0]
    vl = srcs.view_layers[0]

    def off(lc):
        out = set()
        if lc.exclude or lc.hide_viewport or lc.collection.hide_render:
            out |= set(o.name for o in lc.collection.all_objects)
        for c in lc.children:
            out |= off(c)
        return out
    hidden = off(vl.layer_collection)
    shown = set(o.name for o in srcs.objects if o.name not in hidden and not o.hide_render and not o.hide_get(view_layer=vl))
    keep = [s.lower() for s in recipe.get("keep") or []]
    drop = [s.lower() for s in recipe.get("drop") or []]
    holder = bpy.data.collections.new("incoming")
    scene.collection.children.link(holder)
    for ob in srcs.objects:
        if ob.name in shown:
            holder.objects.link(ob)
    dg = bpy.context.evaluated_depsgraph_get()
    pieces, stats = [], {"objects": 0, "skipped": sorted(set(o.name for o in srcs.objects) - shown)}
    for inst in dg.object_instances:
        ob = inst.object
        orig = ob.original
        if ob.type not in ("MESH", "CURVE", "SURFACE", "META", "FONT"):
            continue
        nm = (inst.parent.original.name if inst.is_instance and inst.parent else orig.name).lower()
        if (keep and not any(s in nm for s in keep)) or any(s in nm for s in drop):
            stats["skipped"].append(orig.name)
            continue
        me = bpy.data.meshes.new_from_object(ob, preserve_all_data_layers=True, depsgraph=dg)
        if not len(me.polygons):
            bpy.data.meshes.remove(me)
            continue
        me.transform(inst.matrix_world)
        if inst.matrix_world.determinant() < 0:
            me.flip_normals()
        # one UV layer, "src": the one its textures render with
        if me.uv_layers:
            keep_uv = next((l.name for l in me.uv_layers if l.active_render), me.uv_layers[0].name)
            for nm_ in [l.name for l in me.uv_layers if l.name != keep_uv]:
                me.uv_layers.remove(me.uv_layers[nm_])
            me.uv_layers[0].name = "src"
        else:
            me.uv_layers.new(name="src")
        if not me.materials:
            me.materials.append(None)
        pieces.append(me)
        stats["objects"] += 1
        stats.setdefault("names", []).append("%s (%d faces)" % (orig.name, len(me.polygons)))
    for ob in list(holder.objects):
        bpy.data.objects.remove(ob)
    bpy.data.collections.remove(holder)
    bpy.data.scenes.remove(srcs)
    if not pieces:
        raise RuntimeError("nothing to import in %s" % path)
    obs = []
    for me in pieces:
        o = bpy.data.objects.new(me.name, me)
        scene.collection.objects.link(o)
        obs.append(o)
    for o in scene.objects:
        o.select_set(False)
    for o in obs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = obs[0]
    if len(obs) > 1:
        bpy.ops.object.join()
    ob = bpy.context.view_layer.objects.active
    return ob, stats


def tri_count(me):
    return sum(len(p.vertices) - 2 for p in me.polygons)


def fit(ob, recipe):
    """Turns, scales and stands the model: origin on the ground under the middle."""
    me = ob.data
    me.transform(Matrix.Rotation(math.radians(float(ARGS.get("yaw", recipe["yaw"]))), 4, "Z"))
    co = np.zeros(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    lo, hi = co.min(axis=0), co.max(axis=0)
    size = hi - lo
    h = ARGS.get("height", recipe.get("height"))
    ln = ARGS.get("length", recipe.get("length"))
    s = float(h) / size[2] if h else (float(ln) / max(size[0], size[1]) if ln else 1.0)
    me.transform(Matrix.Translation(Vector((-(lo[0] + hi[0]) / 2, -(lo[1] + hi[1]) / 2, -lo[2]))))
    me.transform(Matrix.Scale(s, 4))
    me.update()
    return {"source_size": [round(float(v), 3) for v in size], "scale": round(s, 5), "size": [round(float(v) * s, 3) for v in size]}


def reduce(ob, budget, planar=1.0):
    """Welds, drops loose bits, then flattens planar detail and collapses to the budget."""
    me = ob.data
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=0.0005)
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    bmesh.ops.dissolve_degenerate(bm, edges=list(bm.edges), dist=0.0001)
    bm.to_mesh(me)
    bm.free()
    before = tri_count(me)
    if before > budget and planar:
        # flat walls and roofs drawn in many faces (architecture usually is) become few
        m = ob.modifiers.new("planar", "DECIMATE")
        m.decimate_type = "DISSOLVE"
        m.angle_limit = math.radians(planar)
        m.delimit = {"MATERIAL", "SEAM", "UV", "SHARP"}
        bpy.ops.object.modifier_apply(modifier=m.name)
        bmesh_tri(me)
    mid = tri_count(me)
    # the collapse stops short where it may not cross UV seams and borders: try again on what is left
    for _ in range(4):
        n = tri_count(me)
        if n <= budget * 1.05:
            break
        m = ob.modifiers.new("collapse", "DECIMATE")
        m.decimate_type = "COLLAPSE"
        m.ratio = budget / n
        m.use_collapse_triangulate = True
        bpy.ops.object.modifier_apply(modifier=m.name)
    bmesh_tri(me)
    return {"tris_source": before, "tris_after_planar": mid, "tris": tri_count(me)}


def bmesh_tri(me):
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    bm.to_mesh(me)
    bm.free()


def export(name, ob, glass_mats):
    """HWM2 with part `body` (and `glass`), pivots at the origin, as hwm.Kit.finish writes."""
    me = ob.data
    me.calc_loop_triangles()
    uv = me.uv_layers["UVMap"].data
    normals = me.corner_normals
    parts = ["body"] + (["glass"] if glass_mats else [])
    buckets = {p: ({}, [], []) for p in parts}
    for tri in me.loop_triangles:
        m = me.materials[tri.material_index] if me.materials else None
        p = "glass" if m is not None and m.name in glass_mats else "body"
        lookup, verts, tris = buckets[p]
        idx = []
        for li in tri.loops:
            co = me.vertices[me.loops[li].vertex_index].co
            n = normals[li].vector
            u = uv[li].uv
            key = (round(co.x, 4), round(co.y, 4), round(co.z, 4), round(n.x, 2), round(n.y, 2), round(n.z, 2), round(u.x, 4), round(u.y, 4))
            i = lookup.get(key)
            if i is None:
                i = len(verts)
                lookup[key] = i
                verts.append((co.x, co.z, -co.y, n.x, n.z, -n.y, u.x, 1.0 - u.y))
            idx.append(i)
        tris.append(idx)
    parts = [p for p in parts if buckets[p][2]]
    with open(os.path.join(hwm.GAME, name + ".hwm"), "wb") as f:
        f.write(b"HWM2")
        f.write(struct.pack("<I", len(parts)))
        for p in parts:
            _, verts, tris = buckets[p]
            f.write(p.encode("ascii")[:16].ljust(16, b"\0"))
            f.write(struct.pack("<II", len(verts), len(tris)))
            f.write(struct.pack("<3f", 0.0, 0.0, 0.0))
            for v in verts:
                f.write(struct.pack("<8f", *v))
            for t in tris:
                f.write(struct.pack("<3I", *t))
    with open(os.path.join(hwm.GAME, name + ".json"), "w") as f:
        json.dump({"parts": parts, "pivots": {p: [0.0, 0.0, 0.0] for p in parts}}, f, indent=1)
    return {p: {"verts": len(buckets[p][1]), "tris": len(buckets[p][2])} for p in parts}


def build(name):
    recipe = dict(RECIPES[name])
    unzip_all()
    path = find_blend(recipe)
    scene = hwm.reset()
    k = hwm.Kit(scene)
    ob, stats = gather(path, recipe)
    me = ob.data
    stats["file"] = os.path.relpath(path, HERE)
    stats.update(fit(ob, recipe))
    stats["materials"] = {}
    missing = {}
    for m in me.materials:
        if m is None:
            continue
        miss = principled(m)
        imgs = [n.image.name for n in m.node_tree.nodes if n.type == "TEX_IMAGE" and n.image is not None]
        stats["materials"][m.name] = {"images": imgs, "missing": miss}
    if None in list(me.materials):
        grey = bpy.data.materials.new("plain")
        grey.use_nodes = True
        for i, m in enumerate(me.materials):
            if m is None:
                me.materials[i] = grey
    glass = set(m.name for m in me.materials if m is not None and any(s in m.name.lower() for s in recipe.get("glass") or []))
    stats.update(reduce(ob, int(ARGS.get("tris", recipe["tris"])), float(ARGS.get("planar", recipe.get("planar", 1.0)))))
    size = stats["size"]
    R, h = max(size), size[2]
    views = (("a", (1.0 * R, -1.6 * R, 0.4 * h + 0.6 * R), (0, 0, h * 0.45), 50), ("b", (-1.2 * R, 1.4 * R, 0.4 * h + 0.5 * R), (0, 0, h * 0.45), 50))
    if QUICK:
        stats["previews"] = k.previews(name + "_q", ob, views, res=(800, 600), ground=GREY, samples=16, sheet=2)[-1:]
        return stats
    # one atlas over everything: a new UV layer, active for the bakes and the export; the
    # textures still read "src"
    uvl = me.uv_layers.new(name="UVMap")
    me.uv_layers.active = uvl
    uvl.active_render = True
    for o in scene.objects:
        o.select_set(False)
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.006)
    bpy.ops.object.mode_set(mode="OBJECT")
    try:
        me.set_sharp_from_angle(angle=math.radians(40))
    except Exception:
        pass
    tex = int(ARGS.get("tex", recipe["tex"]))
    ss = int(ARGS.get("ss", 2))
    T = tex * ss
    margin = max(3, T // 128)
    t0 = time.time()
    restore = hwm.emit_swap(me, lambda nt, bsdf: hwm.feed(nt, bsdf.inputs["Base Color"], True))
    col_img, col = hwm.bake_image(scene, me, name + "_col", "EMIT", T, 4, margin)
    restore()
    opacity = None
    if glass:
        def op(nt, bsdf):
            v = nt.nodes.new("ShaderNodeValue")
            m = next((m for m in me.materials if m.node_tree == nt), None)
            v.outputs[0].default_value = 0.34 if m is not None and m.name in glass else 1.0
            return v.outputs[0]
        restore = hwm.emit_swap(me, op)
        _, opacity = hwm.bake_image(scene, me, name + "_alpha", "EMIT", T, 1, margin, True)
        restore()
    _, ao = hwm.bake_image(scene, me, name + "_ao", "AO", T, 24, margin)
    for ax in (0, 1):
        ao = (np.roll(ao, 1, axis=ax) + 2.0 * ao + np.roll(ao, -1, axis=ax)) / 4.0
    nrm, orm = k.bake_maps(me, name, T, min(T, 1024), margin)
    col[:, :, :3] *= 1.0 - 0.8 * (1.0 - ao[:, :, :1])
    keep_alpha = opacity is not None
    col[:, :, 3] = np.where(opacity[:, :, 3] > 0.5, opacity[:, :, 0], 1.0) if keep_alpha else 1.0
    osz = orm.shape[0]
    f = T // osz
    orm[:, :, 0] = ao[:, :, 0].reshape(osz, f, osz, f).mean(axis=(1, 3)) if f * osz == T else 1.0
    r = {"png": os.path.join(hwm.GAME, name + ".png"), "normal": os.path.join(hwm.GAME, name + "_n.png"), "orm": os.path.join(hwm.GAME, name + "_r.png")}
    hwm.write_png(r["png"], col, alpha=keep_alpha)
    hwm.write_png(r["normal"], nrm)
    hwm.write_png(r["orm"], orm)
    stats["bake_seconds"] = round(time.time() - t0, 1)
    stats["parts"] = export(name, ob, glass)
    pk.downsample_all(r, ss, name, ("maps", views[0][1], views[0][2], 50), res=(900, 700), ground=GREY)
    col_small = bpy.data.images.load(r["png"], check_existing=False)
    baked = hwm.baked_material(name + "_baked", col_small)
    me.materials.clear()
    me.materials.append(baked)
    for p in me.polygons:
        p.material_index = 0
    stats["previews"] = k.previews(name, ob, views, res=(800, 600), ground=GREY, sheet=2)[-1:]
    stats["bytes"] = {os.path.basename(p): os.path.getsize(p) for p in (r["png"], r["normal"], r["orm"], os.path.join(hwm.GAME, name + ".hwm"))}
    stats["tex"] = tex
    return stats


result = {}
for nm in (ONLY or list(RECIPES)):
    if ARGS.get("file") or ARGS.get("match"):
        RECIPES.setdefault(nm, dict(tris=4000, tex=512, yaw=0.0))
    try:
        result[nm] = build(nm)
    except FileNotFoundError as e:
        result[nm] = {"error": str(e)}
