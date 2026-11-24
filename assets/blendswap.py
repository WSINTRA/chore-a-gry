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
# scans), `delimit` what that merge stops at (default "material,seam,uv,sharp"; an old file's
# scattered UVs can stop it altogether); `plain` maps material-name substrings to the flat colour
# they bake as, their pictures left out; `base` is the colour of faces with no material; `clip` a
# box in the file's coordinates outside which faces are cut; `zscale` squashes the height alone.
# For a file with no textures: `paint` maps object-name substrings to (rgb, roughness, grime) that
# the object's faces bake as (all of its materials but the `plain` and `glass` ones), with
# `grime` the strength of a weathering noise (stains, rain streaks) over the colour; `roof`
# (rgb, roughness, grime) is given to every level face more than 2.5 m up (flat roofs, copings);
# `outward` turns faces that wind the wrong way to face out (`reduce`). `proud` maps object-name
# substrings to metres that object is fattened by (moved out along its normals), for a file whose
# parts share faces with each other: the two would flicker in the game (z-fighting, worst on WebGL),
# so the one that should show is set that far in front.
# Licences and authors are in assets/blendswap/CREDITS.md: add a model there before it ships.
RECIPES = {
    # the file's ground and backdrop, the chain-link hangers (24k triangles), the Russian stop sign
    # and the free-standing advert are left out; the timetable and route map in the frame were a
    # Moscow operator's own (not the author's to give away, and wrong for Skelby): blank cards
    "bs_busstop": dict(blend=25638, tris=3000, tex=512, glass=["glass"], drop=["plane", "chain", "bus sign", "advertising"],
                       plain={"schedule": (0.86, 0.85, 0.8), "bus route": (0.8, 0.8, 0.77), "advertisement": (0.8, 0.8, 0.77)}),
    # the file's paving slab and kerb (Plane.001) is left out; its front faces +x. Its graffiti and
    # paint-flake pictures (Flickr photos) are not wired into its materials, so they never bake.
    "bs_shelter": dict(blend=11310, height=2.7, tris=2500, tex=512, yaw=-90.0, glass=["glass"], drop=["plane.001"]),
    "bs_lamp": dict(blend=25810, tris=1500, tex=256),
    "bs_railing": dict(blend=25813, tris=800, tex=256),
    "bs_cabinet": dict(blend=25814, tris=600, tex=256),
    "bs_pole": dict(blend=9220, height=9.0, tris=800, tex=256),
    "bs_pylon": dict(blend=25938, height=45.0, tris=6000, tex=512),
    "bs_flats": dict(blend=6198, tris=20000, tex=1024),
    # one sawtooth works shed, fitted to a works plot (24 m on its long side, 6 m to the eaves);
    # no materials in the file: galvanised sheet. Its glazing bars shred under about 25k
    "bs_factory": dict(blend=2742, length=24.0, tris=25000, tex=1024, planar=3.0, delimit="material", drop=["cube"], base=(0.42, 0.45, 0.45)),
    "bs_rollerdoor": dict(blend=30220, tris=2500, tex=512, planar=0),
    "bs_allotshed": dict(blend=23529, height=2.4, tris=2000, tex=512),
    # a slewing crane on a gantry over three trestles; the gantry beam is an array that runs out
    # for kilometres (cut back to the crane by `clip`), the ground plane is left out
    "bs_dockcrane": dict(blend=9893, height=26.0, tris=20000, tex=512, drop=["ground"], clip=[[-2.0, -5.0, -1.0], [1.0, 2.0, 6.0]], base=(0.55, 0.42, 0.18)),
    # a modern two-storey cell block (36 m, two bands of barred windows) with an entrance block and
    # tower at its front, untextured: the inner wings of HMP North Sands, over its wall. Its fences
    # (300k triangles), garden plants, street and ground, front steps and the "PRISON" lettering
    # are left out; built in metres, made 1.3 times bigger (the cell block 9.4 m to its roof, the tower 15.8 m: a wing
    # that shows over a 5.5 m wall). Painted: grey cement render, a red-brown brick tower, concrete
    # trim, black steel bars and glazing, dark felt roofs
    "bs_prison": dict(blend=6093, length=47.0, tris=16000, tex=1024, planar=2.0, delimit="material",
                      drop=["fence", "metal_bars", "plant", "plane_grass", "plane_ground", "plane_street", "house_ground", "text", "stair", "structure_weight", "air_con", "air con"],
                      plain={"window_glas": (0.025, 0.03, 0.035), "jail_bars": (0.03, 0.032, 0.035)},
                      paint={"prison_building_main": ((0.3, 0.13, 0.075), 0.85, 0.25), "prison_edges": ((0.2, 0.2, 0.19), 0.8, 0.6),
                             "outer_pillars": ((0.24, 0.235, 0.22), 0.8, 0.6), "brick_rectangles": ((0.22, 0.1, 0.06), 0.85, 0.25),
                             "window_rail": ((0.04, 0.045, 0.05), 0.5, 0.0), "window": ((0.05, 0.055, 0.06), 0.5, 0.0),
                             "door": ((0.08, 0.1, 0.12), 0.6, 0.2), "jail_structure_bars": ((0.03, 0.032, 0.035), 0.45, 0.0),
                             "": ((0.36, 0.355, 0.33), 0.85, 0.4)},
                      roof=((0.05, 0.05, 0.052), 0.9, 0.4), outward=True,
                      # the tower and the trim stand on the block's own wall faces, the roof sheet
                      # on the wing's top: set in front of them
                      proud={"prison_building_main": 0.03, "outer_pillars": 0.05, "brick_rectangles": 0.06, "prison_edges": 0.04,
                             "window_rail": 0.03, "window": 0.015, "door": 0.02, "jail_structure_bars": 0.03, "plane": 0.025, "window_mirror": 0.0}),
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
    src = out.inputs["Surface"].links[0].from_node if out is not None and out.inputs["Surface"].links else None
    src_name = src.name if src is not None else None
    # one fresh output for every renderer: an old file's may be for EEVEE only, or muted, and the
    # bakes (hwm.emit_swap) take the first they find
    for nm in [n.name for n in nt.nodes if n.type == "OUTPUT_MATERIAL"]:
        nt.nodes.remove(nt.nodes[nm])
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    src = nt.nodes.get(src_name) if src_name else None     # (removing nodes can move the others)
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
    bsdf.mute = False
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


def paint_mat(key, rgb, rough=0.85, grime=0.5):
    """A plain material of colour `rgb`, weathered by `grime`: blotches and rain streaks that
    darken it by up to that fraction, in world space (so that one bakes the same on every face)."""
    name = "paint_" + key
    m = bpy.data.materials.get(name)
    if m is not None:
        return m
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    bsdf.inputs["Roughness"].default_value = rough
    col = tuple(rgb) + (1.0,)
    if grime <= 0:
        bsdf.inputs["Base Color"].default_value = col
        return m
    geo = nt.nodes.new("ShaderNodeNewGeometry")
    # streaks: noise stretched up and down; blotches: plain noise
    st = nt.nodes.new("ShaderNodeMapping")
    st.inputs["Scale"].default_value = (1.2, 1.2, 0.25)
    nt.links.new(geo.outputs["Position"], st.inputs["Vector"])
    n1 = nt.nodes.new("ShaderNodeTexNoise")
    n1.inputs["Scale"].default_value = 1.0
    n1.inputs["Detail"].default_value = 4.0
    nt.links.new(st.outputs[0], n1.inputs["Vector"])
    n2 = nt.nodes.new("ShaderNodeTexNoise")
    n2.inputs["Scale"].default_value = 0.35
    n2.inputs["Detail"].default_value = 6.0
    nt.links.new(geo.outputs["Position"], n2.inputs["Vector"])
    mul = nt.nodes.new("ShaderNodeMath")
    mul.operation = "MULTIPLY"
    nt.links.new(n1.outputs["Fac"], mul.inputs[0])
    nt.links.new(n2.outputs["Fac"], mul.inputs[1])
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = 0.12
    ramp.color_ramp.elements[0].color = col
    ramp.color_ramp.elements[1].position = 0.45
    ramp.color_ramp.elements[1].color = tuple(c * (1.0 - grime) for c in rgb) + (1.0,)
    inv = nt.nodes.new("ShaderNodeMath")
    inv.operation = "SUBTRACT"
    inv.inputs[0].default_value = 0.55
    nt.links.new(mul.outputs[0], inv.inputs[1])
    nt.links.new(inv.outputs[0], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])
    return m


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
    seen = set()
    for inst in dg.object_instances:
        ob = inst.object
        orig = ob.original
        if ob.type not in ("MESH", "CURVE", "SURFACE", "META", "FONT"):
            continue
        # a curve can come through twice (its curve and its mesh); take each placed object once
        key = (orig.name, inst.is_instance, tuple(round(v, 4) for row in inst.matrix_world for v in row))
        if key in seen:
            continue
        seen.add(key)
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
        proud = recipe.get("proud") or {}
        hit = next((s for s in sorted(proud, key=len, reverse=True) if s in nm), None)
        if hit is not None and proud[hit]:
            # (in the file's own units: `fit` scales it with the rest)
            for v in me.vertices:
                v.co += v.normal * float(proud[hit])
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
        # `paint`: the first matching substring (longest first, so "" is the catch-all) recolours
        # every material but the `plain` and `glass` ones
        paint = recipe.get("paint") or {}
        hit = next((s for s in sorted(paint, key=len, reverse=True) if s in nm), None)
        if hit is not None:
            keepm = [s.lower() for s in list(recipe.get("plain") or {}) + list(recipe.get("glass") or [])]
            pm = paint_mat(hit or "rest", *paint[hit])
            for i, m in enumerate(me.materials):
                if m is None or not any(s in m.name.lower() for s in keepm):
                    me.materials[i] = pm
        pieces.append(me)
        stats["objects"] += 1
        co = np.zeros(len(me.vertices) * 3)
        me.vertices.foreach_get("co", co)
        co = co.reshape(-1, 3)
        lo, hi = co.min(axis=0), co.max(axis=0)
        stats.setdefault("names", []).append("%s (%d faces, %s to %s)" % (orig.name, len(me.polygons), [round(float(v), 1) for v in lo], [round(float(v), 1) for v in hi]))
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
    # loose points (a curve's leftovers, a clip's corners) would throw the measuring off
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    bm.to_mesh(me)
    bm.free()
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
    # `zscale`: squashes the height alone, for a file whose storeys are drawn too tall for its plan
    zs = float(ARGS.get("zscale", recipe.get("zscale", 1.0)))
    if zs != 1.0:
        me.transform(Matrix.Diagonal((1.0, 1.0, zs, 1.0)))
    me.update()
    return {"source_size": [round(float(v), 3) for v in size], "scale": round(s, 5), "size": [round(float(v) * s, 3) for v in size[:2]] + [round(float(size[2]) * s * zs, 3)]}


def reduce(ob, budget, planar=1.0, delimit=("MATERIAL", "SEAM", "UV", "SHARP"), outward=False):
    """Welds, drops loose bits, then flattens planar detail and collapses to the budget.
    `outward`: turns every face to look out of its own piece (for a file whose faces wind both
    ways, which would bake and light some of them from behind)."""
    me = ob.data
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=0.0005)
    if outward:
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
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
        m.delimit = set(delimit)
        bpy.ops.object.modifier_apply(modifier=m.name)
        bmesh_tri(me)
    mid = tri_count(me)
    # the collapse stops short where it may not cross UV seams and borders: try again on what is left
    for _ in range(8):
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
    for key in ("keep", "drop"):          # as the command line gives them: keep=a,b drop=c
        if ARGS.get(key):
            recipe[key] = [s for s in str(ARGS[key]).split(",") if s]
    unzip_all()
    path = find_blend(recipe)
    scene = hwm.reset()
    k = hwm.Kit(scene)
    ob, stats = gather(path, recipe)
    me = ob.data
    stats["file"] = os.path.relpath(path, HERE)
    # `clip`: a box in the file's own coordinates, [[x0, y0, z0], [x1, y1, z1]]; faces whose middle
    # lies outside it are cut away (an array that runs on for kilometres, a backdrop joined to the
    # model)
    clip = recipe.get("clip")
    if ARGS.get("clip"):
        v = [float(s) for s in str(ARGS["clip"]).split(",")]
        clip = [v[:3], v[3:]]
    if clip:
        lo, hi = Vector(clip[0]), Vector(clip[1])
        bm = bmesh.new()
        bm.from_mesh(me)
        out = [f for f in bm.faces if not all(lo[i] <= f.calc_center_median()[i] <= hi[i] for i in range(3))]
        bmesh.ops.delete(bm, geom=out, context="FACES")
        # and the corners they leave, or the fit would still measure them
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
        bm.to_mesh(me)
        bm.free()
        stats["clipped_faces"] = len(out)
    stats.update(fit(ob, recipe))
    if recipe.get("roof"):
        # `roof`: every level face (up or down: some files draw roofs upside down) more than 2.5 m up
        rm = paint_mat("roof", *recipe["roof"])
        if rm.name not in me.materials:
            me.materials.append(rm)
        ri = list(me.materials).index(rm)
        n = 0
        for p in me.polygons:
            if abs(p.normal.z) > 0.8 and p.center.z > 2.5:
                p.material_index = ri
                n += 1
        stats["roof_faces"] = n
    stats["materials"] = {}
    missing = {}
    for m in me.materials:
        if m is None:
            continue
        was = (m.use_nodes, [round(v, 2) for v in m.diffuse_color])
        miss = principled(m)
        # `plain`: material-name substrings whose pictures are left out and baked as a flat colour
        # (posters, maps and signs that are someone else's work, or wrong for the town)
        for s, rgb in (recipe.get("plain") or {}).items():
            if s in m.name.lower():
                nt = m.node_tree
                bsdf = nt.nodes["Principled BSDF"]
                for l in list(bsdf.inputs["Base Color"].links):
                    nt.links.remove(l)
                bsdf.inputs["Base Color"].default_value = tuple(rgb) + (1.0,)
                for n in [n for n in nt.nodes if n.type == "TEX_IMAGE"]:
                    nt.nodes.remove(n)
                break
        imgs =[n.image.name for n in m.node_tree.nodes if n.type == "TEX_IMAGE" and n.image is not None]
        if ARGS.get("debug"):
            stats.setdefault("nodes", {})[m.name] = ["%s:%s%s <- %s" % (n.name, n.type, "*" if getattr(n, "is_active_output", False) else "", [(i.name, l.from_node.name) for i in n.inputs for l in i.links]) for n in m.node_tree.nodes]
        bc = m.node_tree.nodes["Principled BSDF"].inputs["Base Color"]
        stats["materials"][m.name] = {"images": imgs, "missing": miss, "nodes_before": was[0], "diffuse": was[1],
                                      "base": "linked" if bc.links else [round(v, 2) for v in bc.default_value]}
    if None in list(me.materials):
        grey = bpy.data.materials.new("plain")
        grey.use_nodes = True
        # `base`: the colour of faces the file gives no material (else Blender's pale grey)
        if recipe.get("base"):
            grey.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = tuple(recipe["base"]) + (1.0,)
            grey.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.75
        for i, m in enumerate(me.materials):
            if m is None:
                me.materials[i] = grey
    glass = set(m.name for m in me.materials if m is not None and any(s in m.name.lower() for s in recipe.get("glass") or []))
    delimit = str(ARGS.get("delimit", recipe.get("delimit", "material,seam,uv,sharp"))).upper().split(",")
    stats.update(reduce(ob, int(ARGS.get("tris", recipe["tris"])), float(ARGS.get("planar", recipe.get("planar", 1.0))), delimit, bool(recipe.get("outward"))))
    # stood on its middle again: the clean-up may have taken away bits that the fit measured
    co = np.zeros(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    lo, hi = co.min(axis=0), co.max(axis=0)
    me.transform(Matrix.Translation(Vector((-(lo[0] + hi[0]) / 2, -(lo[1] + hi[1]) / 2, -lo[2]))))
    me.update()
    stats["size"] = [round(float(v), 3) for v in hi - lo]
    size = stats["size"]
    R, h = max(size), size[2]
    views = (("a", (1.0 * R, -1.6 * R, 0.4 * h + 0.6 * R), (0, 0, h * 0.45), 50), ("b", (-1.2 * R, 1.4 * R, 0.4 * h + 0.5 * R), (0, 0, h * 0.45), 50))
    if QUICK:
        stats["previews"] = k.previews(name + "_q", ob, views, res=(800, 600), ground=GREY, samples=16, sheet=2)[-1:]
        # the pictures it uses, to look at (posters and signs may carry text or other people's work)
        seen = set()
        for m in me.materials:
            for n in (m.node_tree.nodes if m is not None and m.node_tree else []):
                img = n.image if n.type == "TEX_IMAGE" else None
                if img is None or img.name in seen or img.size[0] == 0:
                    continue
                seen.add(img.name)
                c = img.copy()
                w, h = c.size
                f = min(1.0, 512.0 / max(w, h))
                c.scale(max(1, int(w * f)), max(1, int(h * f)))
                p = os.path.join(HERE, "out", "%s_img_%s.png" % (name, "".join(ch if ch.isalnum() else "_" for ch in img.name)))
                c.save_render(p)
                stats.setdefault("images", []).append(os.path.basename(p))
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
    if ARGS.get("debug"):
        stats["means"] = {"col": [round(float(v), 3) for v in np.nanmean(col, axis=(0, 1))], "ao": round(float(np.nanmean(ao[:, :, 0])), 3), "nan": int(np.isnan(col).sum() + np.isnan(ao).sum())}
    col[:, :, :3] *=1.0 - 0.8 * (1.0 - ao[:, :, :1])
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
