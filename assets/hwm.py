# Shared helpers for building game assets in Blender and exporting them.
#
# An asset script builds named parts out of ordinary Blender objects, then calls `finish()`, which
# unwraps everything into one atlas, bakes the materials into it, and writes
#   game/assets/<name>.png     base colour (sRGB), ambient occlusion multiplied in
#   game/assets/<name>_n.png   tangent-space normal map (linear data, OpenGL convention: +Y up)
#   game/assets/<name>_r.png   linear data: R ambient occlusion, G roughness, B metallic (glTF packing)
#   game/assets/<name>.hwm     the meshes, one per part, in the game's "HWM2" format
#   assets/out/<name>_*.png    preview renders; <name>_maps.png compares colour-only with all maps
# See assets/MAPS.md for the conventions. Every material made by the kit carries a "surface": a
# procedural height (baked to the normal map) and roughness / metallic variation, chosen by `surf`
# or guessed from the material's name (`guess_surf`).
#
# Parts matter when the game animates the asset: each part is a rigid piece with its own pivot.
# Blender is z-up; the exporter converts to the game's y-up (x, y, z) -> (x, z, -y).
#
# "HWM2": u32 mesh count, then per mesh: 16-byte name, u32 vertex count, u32 triangle count,
# 3 f32 pivot, vertices as 8 f32 (position relative to the pivot, normal, uv), u32 indices.
# ("HWM1", written by trees.py, is the same without the pivot.)
#
# "HWM3" (skinned characters: a kit with `k.skeleton` set, see HumanSkeleton below) adds a skeleton
# and per-vertex bone weights. All little-endian:
#   "HWM3", u32 mesh count, u32 bone count,
#   per bone (56 bytes): 16-byte name, i32 parent (-1 none), 3 f32 pivot (game space: the joint the
#       bone turns about in the rest pose), u32 kind, i32 a, i32 b, 3 f32 bulge
#       kind 0: driven by the game's part of that name (body, head, thigh_l ... hand_r)
#       kind 1: a helper the game derives: it sits at bone b's joint, turned exactly halfway between
#               bones a and b (shortest way), and moved by bulge * sin(angle between them / 2)
#               (metres, in its own turned frame). Vertices in the band round a joint are weighted
#               a -> helper -> b, which keeps a bent knee or elbow from collapsing.
#   per mesh: 16-byte name, u32 vertex count, u32 triangle count, 3 f32 pivot, u32 flags,
#       vertices as 8 f32 (as HWM2) each followed, when flags & 1, by 4 u8 bone indices and 4 u8
#       weights (sum 255; unused slots are bone 0, weight 0), then u32 indices.
# A character is one mesh "skin" (flags 1, pivot 0, positions in the model's rest pose). The skinned
# position is sum(w_i * Bone_i * translate(-pivot_i) * position): every inverse bind matrix is a
# translation.
import bpy, bmesh, math, os, struct, json, time, zlib
from mathutils import Vector, Matrix, Euler
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "out")
GAME = os.path.join(HERE, "..", "game", "assets")
os.makedirs(OUT, exist_ok=True)
os.makedirs(GAME, exist_ok=True)


def reset():
    bpy.ops.wm.read_homefile(use_empty=True, use_factory_startup=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.samples = 32
    s.cycles.use_denoising = False
    s.view_settings.view_transform = "Standard"
    return s


# Surface kinds, guessed from a material's name when the script does not say (first match wins).
SURF_WORDS = (
    ("glass", "glass"), ("lens", "glass"), ("glow", "glass"), ("bulb", "glass"), ("ember", "plain"), ("eye", "gloss"),
    ("pearl", "gloss"), ("china", "gloss"), ("vase", "gloss"), ("dial", "gloss"),
    ("chrome", "metal"), ("steel", "metal"), ("brass", "metal"), ("gold", "metal"), ("silver", "metal"), ("alu", "metal"),
    ("galv", "metal"), ("burner", "metal"), ("bowl", "metal"), ("stud", "metal"), ("buckle", "metal"), ("zip", "metal"),
    ("iron", "iron"), ("lug", "iron"), ("rust", "iron"),
    ("rubber", "rubber"), ("tyre", "rubber"), ("sole", "rubber"), ("hose", "rubber"), ("gasket", "rubber"), ("liner", "rubber"),
    ("leather", "leather"), ("belt", "leather"), ("boot", "leather"), ("shoe", "leather"), ("strap", "leather"), ("holster", "leather"),
    ("canvas", "canvas"),
    ("skin", "skin"), ("muzzle", "skin"), ("lip", "skin"),
    ("hair", "hair"), ("mane", "hair"), ("lash", "hair"), ("brow", "hair"),
    ("fur", "fur"), ("coat", "fur"), ("fawn", "fur"), ("belly", "fur"),
    ("hoof", "horn"),
    ("wood", "wood"), ("pine", "wood"), ("plank", "wood"), ("post", "wood"), ("timber", "wood"), ("slat", "wood"), ("hardboard", "wood"),
    ("stone", "stone"), ("rubble", "stone"), ("brick", "stone"), ("concrete", "stone"), ("plaster", "stone"), ("ash", "stone"),
    ("char", "stone"), ("cork", "stone"),
    ("rope", "fibre"), ("twine", "fibre"), ("lace", "fibre"), ("straw", "fibre"), ("stalk", "fibre"), ("hay", "fibre"),
    ("carpet", "cloth"), ("cloth", "cloth"), ("lining", "cloth"), ("linen", "cloth"), ("quilt", "cloth"), ("velvet", "cloth"),
    ("cushion", "cloth"), ("shirt", "cloth"), ("wool", "cloth"), ("tweed", "cloth"), ("trouser", "cloth"), ("satin", "cloth"),
    ("kerchief", "cloth"), ("tartan", "cloth"), ("jean", "cloth"), ("denim", "cloth"), ("sock", "cloth"), ("fleece", "cloth"),
    ("card", "paper"), ("carton", "paper"), ("book", "paper"), ("sleeve", "paper"), ("sign", "paper"), ("header", "paper"),
    ("plastic", "plastic"), ("trim", "plastic"), ("bumper", "plastic"), ("radio", "plastic"), ("knob", "plastic"), ("handle", "plastic"),
    ("cone", "plastic"), ("wrap", "plastic"), ("toy", "plastic"), ("tape", "plastic"), ("shelf", "plastic"), ("black", "plastic"),
    ("gapm", "plain"), ("ink", "plain"), ("stencil", "plain"),
    ("enamel", "paint"), ("paint", "paint"),
)
HARD = ("paint", "paint_wood", "wood", "metal", "iron", "plastic", "stone", "horn", "gloss")

# Material classes of the ID pass (`Kit.finish(ids=True)`, assets/MAPS.md "The ID pass"): how the
# WebGPU client shades a texel (webgpu/src/character.wesl). 0 is "anything else" (the standard
# material as before). A material's class is `m["hwm_class"]` if the script set it (by name),
# else it follows from its surface kind.
CLASSES = ("other", "skin", "cotton", "tweed", "leather", "metal", "hair", "eye")
CLASS_OF_SURF = {"skin": 1, "cloth": 2, "canvas": 2, "nylon": 2, "fibre": 2, "leather": 4, "rubber": 4,
                 "metal": 5, "iron": 5, "hair": 6, "fur": 6}


def class_of(m):
    """The ID-pass class (index into CLASSES) of a kit material."""
    if m is None:
        return 0
    if "hwm_class" in m:
        return CLASSES.index(m["hwm_class"])
    if m.name.split(".")[0].startswith("eye"):
        return CLASSES.index("eye")
    return CLASS_OF_SURF.get(m.get("surf", ""), 0)


def guess_surf(name, rough=0.6, metal=0.0, grain=0.0):
    n = name.lower()
    if metal >= 0.5:
        return "iron" if "iron" in n else "metal"
    for word, kind in SURF_WORDS:
        if word in n:
            if kind == "wood" or grain <= 0:
                return kind
    if grain > 0:
        return "paint_wood"
    return "paint" if rough < 0.7 else "plain"


class Kit:
    """Builds meshes with bmesh (no operators), so it works headless and inside the UI."""
    # radius of the rounding baked into the normal map along the hard edges of wood, metal, paint,
    # plastic and stone (metres; 0 turns it off). Scripts for small things set it lower.
    bevel_r = 0.004
    # scales every surface's relief
    bump_gain = 1.0

    def __init__(self, scene):
        self.scene = scene
        self.mats = {}
        self.objs = []  # (object, part name)
        self.part = "body"
        self.pivots = {"body": Vector((0, 0, 0))}
        # added to the position of everything built while it is set (moves a group of pieces)
        self.origin = Vector((0, 0, 0))
        self._count = 0
        self._relief = {}       # node tree -> [(socket, millimetres)] from painted layers
        self._gloss = {}        # node tree -> [(socket, roughness change)] from painted layers
        # set to a HumanSkeleton to export one skinned mesh ("HWM3") instead of rigid parts; a
        # piece's part name then says which limb it belongs to (which weights it gets)
        self.skeleton = None

    def rigid(self, ob):
        """Marks a piece as moving wholly with its part's bone when the model is skinned (a bag, a
        baton, a holster); returns it."""
        ob["hwm_rigid"] = 1
        return ob

    # ---- parts
    def face(self, ob):
        """Marks a piece as the skin of the face: weighted to the jaw, lips and brows as well as
        the head (HumanSkeleton, "face")."""
        ob["hwm_face"] = 1
        return ob

    def set_part(self, name, pivot=(0, 0, 0)):
        self.part = name
        self.pivots.setdefault(name, Vector(pivot))

    # ---- materials
    def mat(self, name, color, rough=0.6, metal=0.0, grain=0.0, grain_scale=30.0, wear=0.0, surf=None, bump=1.0, **surf_kw):
        """Principled material. `grain` adds wood-grain streaks to the colour (running along the
        longest side of each piece), `wear` adds blotchy fading; both end up in the baked colour
        and, through `surface()`, in the normal and roughness maps. `surf` names the kind of
        surface (see `surface`); left out, it is guessed from the name."""
        if name in self.mats:
            return self.mats[name]
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        b = nt.nodes["Principled BSDF"]
        b.inputs["Roughness"].default_value = rough
        b.inputs["Metallic"].default_value = metal
        col = (color[0], color[1], color[2], 1.0)
        base = nt.nodes.new("ShaderNodeRGB")
        base.outputs[0].default_value = col
        out = base.outputs[0]
        if grain > 0:
            nz = self._grain(nt, grain_scale)
            mix = nt.nodes.new("ShaderNodeMixRGB")
            mix.blend_type = "MULTIPLY"
            mix.inputs["Fac"].default_value = grain
            nt.links.new(out, mix.inputs["Color1"])
            nt.links.new(nz, mix.inputs["Color2"])
            out = mix.outputs["Color"]
        if wear > 0:
            out = self._scale(nt, out, self._range(nt, self._wear(nt), 0.35, 0.75, 1.0 - wear, 1.0 + wear * 0.4))
        nt.links.new(out, b.inputs["Base Color"])
        self.mats[name] = m
        self.surface(m, surf or guess_surf(name, rough, metal, grain), bump=bump, wear=wear, grain=grain, grain_scale=grain_scale, **surf_kw)
        return m

    def _grain(self, nt, grain_scale):
        """Streaky noise along each piece's own long axis (the "lp" attribute written by `_add`)."""
        n = nt.nodes.get("grain")
        if n:
            return n.outputs["Fac"]
        at = nt.nodes.new("ShaderNodeAttribute")
        at.attribute_name = "lp"
        mp = nt.nodes.new("ShaderNodeMapping")
        mp.inputs["Scale"].default_value = (grain_scale * 0.12, grain_scale, grain_scale)
        nt.links.new(at.outputs["Vector"], mp.inputs["Vector"])
        nz = nt.nodes.new("ShaderNodeTexNoise")
        nz.name = "grain"
        nz.inputs["Scale"].default_value = 4.0
        nz.inputs["Detail"].default_value = 6.0
        nt.links.new(mp.outputs["Vector"], nz.inputs["Vector"])
        return nz.outputs["Fac"]

    def _wear(self, nt):
        """The broad blotchy noise that fades colour; the same blotches roughen the surface."""
        n = nt.nodes.get("wear")
        if n:
            return n.outputs["Fac"]
        nz = nt.nodes.new("ShaderNodeTexNoise")
        nz.name = "wear"
        nz.inputs["Scale"].default_value = 3.0
        nz.inputs["Detail"].default_value = 8.0
        nt.links.new(self._pos(nt), nz.inputs["Vector"])
        return nz.outputs["Fac"]

    def mat_patches(self, name, a, b, scale=1.6, threshold=0.5, seed=0.0, rough=0.7, surf="fur", bump=1.0, **surf_kw):
        """Two-colour coat with hard-edged patches (piebald)."""
        if name in self.mats:
            return self.mats[name]
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        bsdf = nt.nodes["Principled BSDF"]
        bsdf.inputs["Roughness"].default_value = rough
        coord = nt.nodes.new("ShaderNodeTexCoord")
        mp = nt.nodes.new("ShaderNodeMapping")
        mp.inputs["Location"].default_value = (seed, seed * 0.7, seed * 1.3)
        nt.links.new(self._pos(nt), mp.inputs["Vector"])
        nz = nt.nodes.new("ShaderNodeTexNoise")
        nz.inputs["Scale"].default_value = scale
        nz.inputs["Detail"].default_value = 1.5
        nt.links.new(mp.outputs["Vector"], nz.inputs["Vector"])
        ramp = nt.nodes.new("ShaderNodeValToRGB")
        ramp.color_ramp.interpolation = "CONSTANT"
        ramp.color_ramp.elements[0].color = (a[0], a[1], a[2], 1)
        ramp.color_ramp.elements[1].color = (b[0], b[1], b[2], 1)
        ramp.color_ramp.elements[1].position = threshold
        nt.links.new(nz.outputs["Fac"], ramp.inputs["Fac"])
        # a little coat variation on top
        nz2 = nt.nodes.new("ShaderNodeTexNoise")
        nz2.inputs["Scale"].default_value = 40.0
        nt.links.new(self._pos(nt), nz2.inputs["Vector"])
        mr = nt.nodes.new("ShaderNodeMapRange")
        mr.inputs["To Min"].default_value = 0.82
        mr.inputs["To Max"].default_value = 1.08
        nt.links.new(nz2.outputs["Fac"], mr.inputs["Value"])
        sc = nt.nodes.new("ShaderNodeVectorMath")
        sc.operation = "SCALE"
        nt.links.new(ramp.outputs["Color"], sc.inputs[0])
        nt.links.new(mr.outputs["Result"], sc.inputs["Scale"])
        nt.links.new(sc.outputs["Vector"], bsdf.inputs["Base Color"])
        self.mats[name] = m
        self.surface(m, surf, bump=bump, **surf_kw)
        return m

    def _pos(self, nt):
        """Model-space position (parts are built where they sit). `finish()` moves parts apart for
        some bakes and records the move in the attribute "hwm_shift", which is taken off here so
        patterns stay put (a missing attribute reads as zero)."""
        n = nt.nodes.get("pos")
        if n:
            return n.outputs[0]
        g = nt.nodes.get("geo") or nt.nodes.new("ShaderNodeNewGeometry")
        g.name = "geo"
        at = nt.nodes.new("ShaderNodeAttribute")
        at.attribute_name = "hwm_shift"
        sub = nt.nodes.new("ShaderNodeVectorMath")
        sub.operation = "SUBTRACT"
        sub.name = "pos"
        nt.links.new(g.outputs["Position"], sub.inputs[0])
        nt.links.new(at.outputs["Vector"], sub.inputs[1])
        return sub.outputs[0]

    def _m(self, nt, op, a, b=None, c=None, clamp=False):
        """Math node on sockets or numbers."""
        n = nt.nodes.new("ShaderNodeMath")
        n.operation = op
        n.use_clamp = clamp
        for i, v in enumerate((a, b, c)):
            if v is None:
                continue
            if isinstance(v, (int, float)):
                n.inputs[i].default_value = v
            else:
                nt.links.new(v, n.inputs[i])
        return n.outputs[0]

    def _wave(self, nt, vec, direction, per, distortion=0.0):
        w = nt.nodes.new("ShaderNodeTexWave")
        w.wave_type = "BANDS"
        w.bands_direction = direction
        w.inputs["Scale"].default_value = (0.363 if direction == "DIAGONAL" else 0.314) / per
        w.inputs["Distortion"].default_value = distortion
        nt.links.new(vec, w.inputs["Vector"])
        return w.outputs[0]

    def _voronoi(self, nt, vec, scale, feature="F1"):
        v = nt.nodes.new("ShaderNodeTexVoronoi")
        v.feature = feature
        v.inputs["Scale"].default_value = scale
        nt.links.new(vec, v.inputs["Vector"])
        return v.outputs["Distance"]

    def _noise(self, nt, vec, scale, detail=2.0, stretch=None):
        if stretch is not None:
            mp = nt.nodes.new("ShaderNodeMapping")
            mp.inputs["Scale"].default_value = stretch
            nt.links.new(vec, mp.inputs["Vector"])
            vec = mp.outputs["Vector"]
        nz = nt.nodes.new("ShaderNodeTexNoise")
        nz.inputs["Scale"].default_value = scale
        nz.inputs["Detail"].default_value = detail
        nt.links.new(vec, nz.inputs["Vector"])
        return nz.outputs[0]

    def _range(self, nt, val, a, b, c, d):
        mr = nt.nodes.new("ShaderNodeMapRange")
        mr.inputs["From Min"].default_value = a
        mr.inputs["From Max"].default_value = b
        mr.inputs["To Min"].default_value = c
        mr.inputs["To Max"].default_value = d
        nt.links.new(val, mr.inputs["Value"])
        return mr.outputs["Result"]

    def _mul(self, nt, a, b):
        m = nt.nodes.new("ShaderNodeMath")
        m.operation = "MULTIPLY"
        nt.links.new(a, m.inputs[0])
        nt.links.new(b, m.inputs[1])
        return m.outputs[0]

    def _scale(self, nt, col, val):
        sc = nt.nodes.new("ShaderNodeVectorMath")
        sc.operation = "SCALE"
        nt.links.new(col, sc.inputs[0])
        nt.links.new(val, sc.inputs["Scale"])
        return sc.outputs["Vector"]

    def _mix(self, nt, a, color, fac, blend="MIX"):
        mix = nt.nodes.new("ShaderNodeMixRGB")
        mix.blend_type = blend
        nt.links.new(fac, mix.inputs["Fac"])
        nt.links.new(a, mix.inputs["Color1"])
        if isinstance(color, (tuple, list)):
            mix.inputs["Color2"].default_value = (color[0], color[1], color[2], 1.0)
        else:
            nt.links.new(color, mix.inputs["Color2"])
        return mix.outputs["Color"]

    def _layers(self, nt, out, layers):
        """Paints soft ellipsoids of colour, placed in model space, over `out`. Each layer is a
        dict: c (centre), r (radii), col, and optionally a (strength), soft (edge softness 0-1),
        rot (euler), noise (scale; breaks the layer into speckles), thresh, stretch, blend, and
        h (millimetres of relief where the layer is: seams and stitching cut in, piping proud),
        dr (change of roughness where the layer is: -0.3 for reflective tape)."""
        P = self._pos(nt)
        for L in layers:
            mp = nt.nodes.new("ShaderNodeMapping")
            mp.vector_type = "TEXTURE"
            mp.inputs["Location"].default_value = L["c"]
            mp.inputs["Rotation"].default_value = L.get("rot", (0, 0, 0))
            mp.inputs["Scale"].default_value = L["r"]
            nt.links.new(P, mp.inputs["Vector"])
            ln = nt.nodes.new("ShaderNodeVectorMath")
            ln.operation = "LENGTH"
            nt.links.new(mp.outputs["Vector"], ln.inputs[0])
            fac = self._range(nt, ln.outputs["Value"], 1.0, 1.0 - max(L.get("soft", 0.5), 1e-3), 0.0, L.get("a", 1.0))
            if L.get("noise"):
                th = L.get("thresh", 0.5)
                w = L.get("width", 0.08)
                n = self._noise(nt, P, L["noise"], 2.0, L.get("stretch"))
                fac = self._mul(nt, fac, self._range(nt, n, th - w, th + w, 0.0, 1.0))
            out = self._mix(nt, out, L["col"], fac, L.get("blend", "MIX"))
            if L.get("h"):
                # the layer is also relief: "h" millimetres proud (or, negative, cut in): seams, welts
                self._relief.setdefault(nt.as_pointer(), []).append((fac, L["h"] / max(L.get("a", 1.0), 1e-3)))
            if L.get("dr"):
                # ... and is smoother or rougher than what it is painted on (reflective tape, scuffs)
                self._gloss.setdefault(nt.as_pointer(), []).append((fac, L["dr"] / max(L.get("a", 1.0), 1e-3), "add"))
        return out

    def mat_paint(self, name, base, layers=(), rough=0.6, metal=0.0, mottle=0.05, mottle_scale=70.0, tint=None, tint_scale=9.0, surf=None, bump=1.0, **surf_kw):
        """Flat colour with fine mottling, an optional broad `tint` (colour, amount) drifting
        across it, and painted `layers` (see `_layers`): skin, leather, anything hand-coloured."""
        if name in self.mats:
            return self.mats[name]
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        b = nt.nodes["Principled BSDF"]
        b.inputs["Roughness"].default_value = rough
        b.inputs["Metallic"].default_value = metal
        P = self._pos(nt)
        rgb = nt.nodes.new("ShaderNodeRGB")
        rgb.outputs[0].default_value = (base[0], base[1], base[2], 1.0)
        out = rgb.outputs[0]
        if tint is not None:
            out = self._mix(nt, out, tint[0], self._range(nt, self._noise(nt, P, tint_scale, 3.0), 0.35, 0.7, 0.0, tint[1]))
        if mottle > 0:
            out = self._scale(nt, out, self._range(nt, self._noise(nt, P, mottle_scale, 4.0), 0.3, 0.7, 1.0 - mottle, 1.0 + mottle))
        out = self._layers(nt, out, layers)
        nt.links.new(out, b.inputs["Base Color"])
        self.mats[name] = m
        self.surface(m, surf or guess_surf(name, rough, metal), bump=bump, **surf_kw)
        return m

    def mat_cloth(self, name, base, weave=0.25, period=0.004, fleck=None, fleck_amt=0.5, check=None, check_period=0.05, check_amt=0.35, wear=0.12, rough=0.9, layers=(), surf="cloth", bump=1.0, **surf_kw):
        """Woven cloth: a fine twill of light and dark threads, optional coloured flecks (tweed),
        an optional windowpane check, and broad fading. Patterns are in model space."""
        if name in self.mats:
            return self.mats[name]
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        b = nt.nodes["Principled BSDF"]
        b.inputs["Roughness"].default_value = rough
        P = self._pos(nt)
        rgb = nt.nodes.new("ShaderNodeRGB")
        rgb.outputs[0].default_value = (base[0], base[1], base[2], 1.0)
        out = rgb.outputs[0]

        def wave(direction, per, distortion=0.0):
            w = nt.nodes.new("ShaderNodeTexWave")
            w.wave_type = "BANDS"
            w.bands_direction = direction
            w.inputs["Scale"].default_value = (0.363 if direction == "DIAGONAL" else 0.314) / per
            w.inputs["Distortion"].default_value = distortion
            nt.links.new(P, w.inputs["Vector"])
            return w.outputs[0]
        if weave > 0:
            thread = self._noise(nt, P, 2.0 / period, 1.0)
            twill = wave("DIAGONAL", period, 1.5)
            add = nt.nodes.new("ShaderNodeMath")
            add.operation = "MULTIPLY_ADD"
            nt.links.new(twill, add.inputs[0])
            add.inputs[1].default_value = 0.45
            nt.links.new(thread, add.inputs[2])
            out = self._scale(nt, out, self._range(nt, add.outputs[0], 0.35, 1.1, 1.0 - weave, 1.0 + weave))
        if fleck is not None:
            out = self._mix(nt, out, fleck, self._range(nt, self._noise(nt, P, 1.3 / period, 0.0), 0.60, 0.68, 0.0, fleck_amt))
        if check is not None:
            for d in ("X", "Y", "Z"):
                out = self._mix(nt, out, check, self._range(nt, wave(d, check_period), 0.955, 0.985, 0.0, check_amt))
        if wear > 0:
            out = self._scale(nt, out, self._range(nt, self._noise(nt, P, 5.0, 4.0), 0.3, 0.75, 1.0 - wear, 1.0 + wear * 0.6))
        out = self._layers(nt, out, layers)
        nt.links.new(out, b.inputs["Base Color"])
        self.mats[name] = m
        self.surface(m, surf, bump=bump, weave=max(weave, 0.05), period=period, wear=wear, **surf_kw)
        return m

    # ---- surfaces: relief, roughness and metal
    def surface(self, m, kind="plain", bump=1.0, wear=0.0, grain=0.0, grain_scale=20.0, weave=0.25, period=0.004,
                flow_z=None, strand=160.0, bevel=None, edge=1.0, rough_var=1.0, metal=None, fold=0.0):
        """Gives a material its relief (a height in millimetres through a Bump node, which the
        normal bake turns into the normal map), its roughness variation and its metalness.
        The base roughness is whatever the Principled BSDF already has. Kinds:
          cloth (weave, period; fold = millimetres of soft creasing)  nylon (fold)  canvas  leather  skin  hair (strand)  fur (flow_z = (z0, z1): hair
          hangs down below z0 and lies along x above z1)  horn  wood, paint_wood (grain)  paint
          metal  iron  rubber  plastic  stone  fibre  paper  glass  gloss  plain
        Hard kinds also get their edges rounded by `bevel` metres (default `self.bevel_r`) in the
        normal map, and worn along those edges (`edge` scales it)."""
        nt = m.node_tree
        b = nt.nodes["Principled BSDF"]
        rough = b.inputs["Roughness"].default_value
        m["surf"] = kind
        P = self._pos(nt)
        H, R = [], []          # (socket, millimetres); (socket, amount, "pm" about 0.5 | "add")
        metal_s = None
        if metal is None:
            metal = 1.0 if kind == "metal" else b.inputs["Metallic"].default_value if kind != "iron" else 0.85

        def N(scale, detail=2.0, stretch=None):
            return self._noise(nt, P, scale, detail, stretch)
        H += self._relief.pop(nt.as_pointer(), [])
        R += self._gloss.pop(nt.as_pointer(), [])

        if kind == "cloth":
            w = max(0.25, min(weave / 0.25, 1.6))
            satin = rough < 0.6
            thread = N(2.0 / period, 1.0)
            H += [(self._wave(nt, P, "DIAGONAL", period, 1.5), (0.06 if satin else 0.30) * w), (thread, (0.05 if satin else 0.25) * w),
                  (N(26.0, 3.0), 1.4 if satin else 0.9)]
            R += [(thread, 0.03 if satin else 0.05, "pm"), (N(7.0, 3.0), 0.06, "pm")]
            if fold > 0:
                H.append((N(11.0, 2.0, (0.5, 0.5, 1.0)), fold))
        elif kind == "nylon":
            # shell suits, puffers, waterproofs: no visible weave, crisp crinkles, a sheen that varies
            cr = N(55.0, 2.0)
            H += [(cr, 0.5), (N(16.0, 3.0, (0.5, 0.5, 1.0)), 1.6 + fold)]
            R += [(N(12.0, 3.0), 0.09, "pm"), (cr, 0.04, "pm")]
        elif kind == "canvas":
            for d in ("X", "Y", "Z"):
                H.append((self._wave(nt, P, d, 0.009), 0.4))
            H += [(N(9.0, 3.0, (0.25, 1.0, 1.0)), 3.0), (N(60.0, 2.0), 0.4)]
            R += [(N(5.0, 4.0), 0.06, "pm")]
        elif kind == "leather":
            crack = self._range(nt, self._voronoi(nt, P, 650.0, "DISTANCE_TO_EDGE"), 0.0, 0.25, 0.0, 1.0)
            H += [(crack, 0.05), (N(28.0, 3.0), 0.3)]
            R += [(N(10.0, 3.0), 0.09, "pm"), (crack, -0.03, "add")]
        elif kind == "skin":
            H += [(self._range(nt, self._voronoi(nt, P, 900.0), 0.0, 0.5, 0.0, 1.0), 0.07), (N(140.0, 3.0), 0.14), (N(30.0, 2.0), 0.25)]
            R += [(N(40.0, 3.0), 0.07, "pm")]
        elif kind == "hair":
            st = N(strand, 3.0, (1.0, 1.0, 0.06))
            H += [(st, 0.6), (N(30.0, 2.0, (1.0, 1.0, 0.2)), 0.9)]
            R += [(st, 0.12, "pm")]
        elif kind == "fur":
            fx, cx = N(260.0, 2.0, (0.07, 1.0, 1.0)), N(35.0, 2.0, (0.2, 1.0, 1.0))
            if flow_z is not None:
                sep = nt.nodes.new("ShaderNodeSeparateXYZ")
                nt.links.new(P, sep.inputs[0])
                t = self._range(nt, sep.outputs["Z"], flow_z[0], flow_z[1], 0.0, 1.0)
                fz, cz = N(260.0, 2.0, (1.0, 1.0, 0.07)), N(35.0, 2.0, (1.0, 1.0, 0.2))
                mixv = lambda a, c: self._m(nt, "ADD", self._m(nt, "MULTIPLY", a, t), self._m(nt, "MULTIPLY", c, self._m(nt, "SUBTRACT", 1.0, t)))
                fx, cx = mixv(fx, fz), mixv(cx, cz)
            H += [(fx, 0.45), (cx, 1.0)]
            R += [(fx, 0.10, "pm"), (N(6.0, 3.0), 0.06, "pm")]
        elif kind == "horn":
            st = N(120.0, 2.0, (1.0, 1.0, 0.08))
            H += [(st, 0.18)]
            R += [(st, 0.10, "pm")]
        elif kind in ("wood", "paint_wood"):
            g = self._grain(nt, grain_scale)
            bare = kind == "wood"
            H += [(g, 0.9 if bare else 0.5), (N(40.0, 3.0), 0.12)]
            R += [(g, 0.10 if bare else 0.05, "pm"), (N(9.0, 4.0), 0.05, "pm")]
        elif kind == "paint":
            chips = self._range(nt, N(90.0, 2.0), 0.68, 0.72, 0.0, 1.0)
            H += [(N(55.0, 3.0), 0.07), (chips, -0.08)]
            R += [(N(9.0, 4.0), 0.06, "pm"), (chips, 0.15, "add")]
        elif kind == "metal":
            H += [(N(180.0, 2.0, (0.1, 1.0, 1.0)), 0.035), (N(30.0, 3.0), 0.06)]
            R += [(N(14.0, 4.0), 0.10, "pm"), (N(180.0, 2.0, (0.1, 1.0, 1.0)), 0.04, "pm")]
        elif kind == "iron":
            pits = self._range(nt, N(170.0, 2.0), 0.55, 0.75, 0.0, 1.0)
            rust = self._range(nt, N(7.0, 5.0), 0.50, 0.68, 0.0, 1.0)
            H += [(pits, -0.4), (N(25.0, 4.0), 0.35)]
            R += [(rust, 0.30, "add"), (pits, 0.1, "add"), (N(20.0, 3.0), 0.06, "pm")]
            metal_s = self._m(nt, "MULTIPLY_ADD", rust, -0.6 * metal, metal)
        elif kind == "rubber":
            H += [(N(300.0, 2.0), 0.06), (N(20.0, 3.0), 0.18)]
            R += [(N(10.0, 3.0), 0.06, "pm")]
        elif kind == "plastic":
            H += [(N(400.0, 1.0), 0.03), (N(25.0, 3.0), 0.06)]
            R += [(N(10.0, 3.0), 0.05, "pm")]
        elif kind == "stone":
            H += [(N(14.0, 6.0), 3.5), (N(110.0, 3.0), 0.7)]
            R += [(N(20.0, 3.0), 0.06, "pm")]
        elif kind == "fibre":
            H += [(self._wave(nt, P, "DIAGONAL", 0.012, 2.0), 0.6), (N(200.0, 2.0, (1.0, 1.0, 0.1)), 0.35)]
            R += [(N(30.0, 2.0), 0.05, "pm")]
        elif kind == "paper":
            H += [(N(120.0, 3.0), 0.05), (N(12.0, 3.0), 0.5)]
            R += [(N(15.0, 3.0), 0.04, "pm")]
        elif kind == "glass":
            R += [(N(6.0, 3.0), 0.02, "pm")]
        elif kind == "gloss":
            pass
        else:
            H += [(N(70.0, 3.0), 0.08)]
            R += [(N(9.0, 3.0), 0.04, "pm")]
        if wear > 0 and kind not in ("glass", "gloss"):
            # faded blotches are rougher (and tarnish on metal is duller)
            R.append((self._range(nt, self._wear(nt), 0.35, 0.75, 0.0, 1.0), min(0.6 * wear + 0.04, 0.3), "add"))

        # rounded, worn edges
        normal = None
        r = self.bevel_r if bevel is None else bevel
        if kind in HARD and r > 0:
            bev = nt.nodes.new("ShaderNodeBevel")
            bev.samples = 6
            bev.inputs["Radius"].default_value = r
            normal = bev.outputs[0]
            if edge > 0 and kind in ("paint", "paint_wood", "wood", "metal", "iron"):
                g = nt.nodes["geo"]
                dot = nt.nodes.new("ShaderNodeVectorMath")
                dot.operation = "DOT_PRODUCT"
                nt.links.new(bev.outputs[0], dot.inputs[0])
                nt.links.new(g.outputs["Normal"], dot.inputs[1])
                e = self._range(nt, dot.outputs["Value"], 0.98, 0.80, 0.0, 1.0)
                e = self._m(nt, "MULTIPLY", e, self._range(nt, N(50.0, 2.0), 0.3, 0.6, 0.0, 1.0), clamp=True)
                R.append((e, (-0.15 if kind in ("metal", "iron") else 0.14) * edge, "add"))
                if kind != "metal":
                    src = b.inputs["Base Color"]
                    if src.links:
                        cur = src.links[0].from_socket
                    else:
                        rgb = nt.nodes.new("ShaderNodeRGB")
                        rgb.outputs[0].default_value = src.default_value[:]
                        cur = rgb.outputs[0]
                    pale = (0.34, 0.34, 0.35) if kind == "iron" else (0.50, 0.42, 0.32)
                    nt.links.new(self._mix(nt, cur, pale, self._m(nt, "MULTIPLY", e, 0.4 * edge)), src)

        gain = bump * self.bump_gain
        if H and gain > 0:
            h = None
            for sock, mm in H:
                h = self._m(nt, "MULTIPLY", sock, mm * gain) if h is None else self._m(nt, "MULTIPLY_ADD", sock, mm * gain, h)
            bn = nt.nodes.new("ShaderNodeBump")
            bn.name = "relief"
            bn.inputs["Distance"].default_value = 0.001
            bn.inputs["Strength"].default_value = 1.0
            nt.links.new(h, bn.inputs["Height"])
            if normal is not None:
                nt.links.new(normal, bn.inputs["Normal"])
            normal = bn.outputs[0]
        if normal is not None:
            nt.links.new(normal, b.inputs["Normal"])
        if R and rough_var > 0:
            rr = None
            for sock, amt, mode in R:
                amt *= rough_var
                d = self._range(nt, sock, 0.25, 0.75, -amt, amt) if mode == "pm" else self._m(nt, "MULTIPLY", sock, amt)
                rr = self._m(nt, "ADD", d, rough) if rr is None else self._m(nt, "ADD", d, rr)
            rr = self._m(nt, "MAXIMUM", self._m(nt, "MINIMUM", rr, 1.0), 0.04)
            nt.links.new(rr, b.inputs["Roughness"])
        if metal_s is not None:
            nt.links.new(metal_s, b.inputs["Metallic"])
        else:
            b.inputs["Metallic"].default_value = metal
        return m

    # ---- object plumbing
    def _add(self, name, bm, mat, loc=(0, 0, 0), rot=(0, 0, 0), smooth=True):
        me = bpy.data.meshes.new(name)
        bm.normal_update()
        bm.to_mesh(me)
        bm.free()
        if smooth:
            for p in me.polygons:
                p.use_smooth = True
        self._lp(me)
        ob = bpy.data.objects.new(name, me)
        ob.location = Vector(loc) + self.origin
        ob.rotation_euler = Euler(rot, "XYZ")
        if mat is not None:
            me.materials.append(mat)
        self.scene.collection.objects.link(ob)
        self.objs.append((ob, self.part))
        return ob

    def _lp(self, me):
        """Writes the attribute "lp": each vertex's place in the piece's own frame with the longest
        side first, and a different offset for every piece. Wood grain is drawn in it, so it
        runs along each board and no two boards match."""
        n = len(me.vertices)
        if n == 0 or "lp" in me.attributes:
            return
        co = np.zeros(n * 3, dtype=np.float32)
        me.vertices.foreach_get("co", co)
        co = co.reshape(n, 3)
        a = int(np.argmax(co.max(axis=0) - co.min(axis=0)))
        order = [a] + [i for i in range(3) if i != a]
        self._count += 1
        c = self._count
        lp = co[:, order] + np.array([(c * 0.731) % 7.0, (c * 0.377) % 5.0, (c * 0.573) % 3.0], dtype=np.float32)
        at = me.attributes.new("lp", "FLOAT_VECTOR", "POINT")
        at.data.foreach_set("vector", lp.reshape(-1))

    # ---- primitives
    def box(self, name, size, loc, mat, rot=(0, 0, 0), bevel=0.0, taper=None):
        """Box of `size` centred at `loc`. `taper` = (sx, sy) scales the +z face."""
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1.0)
        for v in bm.verts:
            v.co.x *= size[0]
            v.co.y *= size[1]
            v.co.z *= size[2]
            if taper and v.co.z > 0:
                v.co.x *= taper[0]
                v.co.y *= taper[1]
        if bevel > 0:
            bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=1, affect="EDGES")
        return self._add(name, bm, mat, loc, rot, smooth=False)

    def cyl(self, name, r, depth, loc, mat, rot=(0, 0, 0), segs=16, r2=None, caps=True):
        bm = bmesh.new()
        bmesh.ops.create_cone(bm, cap_ends=caps, cap_tris=False, segments=segs, radius1=r, radius2=r if r2 is None else r2, depth=depth)
        ob = self._add(name, bm, mat, loc, rot)
        self.sharp(ob, 50)
        return ob

    def lathe(self, name, profile, loc, mat, rot=(0, 0, 0), segs=20, closed=False):
        """Turned shape: `profile` is a list of (radius, z) spun round z. `closed` joins the
        profile's end to its start (rings, tyres) instead of capping the ends."""
        bm = bmesh.new()
        rings = []
        if closed:
            profile = list(profile) + [profile[0]]
        for (r, z) in profile:
            rings.append([bm.verts.new((r * math.cos(a), r * math.sin(a), z)) for a in [k / segs * math.tau for k in range(segs)]])
        for i in range(len(rings) - 1):
            for k in range(segs):
                a, b = rings[i][k], rings[i][(k + 1) % segs]
                c, d = rings[i + 1][(k + 1) % segs], rings[i + 1][k]
                bm.faces.new((a, b, c, d))
        for ring, flip in ((rings[0], True), (rings[-1], False)):
            if not closed and profile[0 if flip else -1][0] > 1e-4:
                bm.faces.new(ring[::-1] if flip else ring)
        bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-5)
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        ob = self._add(name, bm, mat, loc, rot)
        self.sharp(ob, 40)
        return ob

    def sweep(self, name, pts, section, mat, side=(1, 0, 0), closed=False, loc=(0, 0, 0), rot=(0, 0, 0), smooth=False, cap=True):
        """Sweeps a 2D `section` [(across, out)...] along the polyline `pts`. `across` runs along
        `side`; `out` is perpendicular to both the path and `side`."""
        bm = bmesh.new()
        side = Vector(side).normalized()
        pts = [Vector(p) for p in pts]
        n = len(pts)
        rings = []
        for i, p in enumerate(pts):
            if closed:
                t = (pts[(i + 1) % n] - pts[i - 1]).normalized()
            else:
                t = (pts[min(i + 1, n - 1)] - pts[max(i - 1, 0)]).normalized()
            out = side.cross(t)
            if out.length < 1e-5:
                out = Vector((0, 0, 1))
            out.normalize()
            rings.append([bm.verts.new(p + side * s[0] + out * s[1]) for s in section])
        m = len(section)
        last = n if closed else n - 1
        for i in range(last):
            for k in range(m):
                a, b = rings[i][k], rings[i][(k + 1) % m]
                c, d = rings[(i + 1) % n][(k + 1) % m], rings[(i + 1) % n][k]
                bm.faces.new((a, d, c, b))
        if cap and not closed:
            bm.faces.new(rings[0])
            bm.faces.new(rings[-1][::-1])
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        ob = self._add(name, bm, mat, loc, rot, smooth=smooth)
        if smooth:
            self.sharp(ob, 45)
        return ob

    def tube(self, name, pts, r, mat, segs=8, **kw):
        sec = [(r * math.cos(k / segs * math.tau), r * math.sin(k / segs * math.tau)) for k in range(segs)]
        return self.sweep(name, pts, sec, mat, smooth=True, **kw)

    def grid(self, name, rows, mat, thickness=0.0, mat_inner=None, loc=(0, 0, 0), rot=(0, 0, 0)):
        """Surface through a grid of points (rows of equal length), optionally given thickness."""
        bm = bmesh.new()
        vs = [[bm.verts.new(p) for p in row] for row in rows]
        for i in range(len(vs) - 1):
            for j in range(len(vs[0]) - 1):
                bm.faces.new((vs[i][j], vs[i + 1][j], vs[i + 1][j + 1], vs[i][j + 1]))
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        ob = self._add(name, bm, mat, loc, rot)
        if thickness > 0:
            if mat_inner is not None:
                ob.data.materials.append(mat_inner)
            md = ob.modifiers.new("solid", "SOLIDIFY")
            md.thickness = thickness
            md.offset = -1.0
            md.material_offset = 1 if mat_inner is not None else 0
            md.material_offset_rim = 0
        self.sharp(ob, 60)
        return ob

    def mesh(self, name, verts, faces, mat, loc=(0, 0, 0), rot=(0, 0, 0), smooth=False):
        bm = bmesh.new()
        vs = [bm.verts.new(v) for v in verts]
        for f in faces:
            bm.faces.new([vs[i] for i in f])
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        return self._add(name, bm, mat, loc, rot, smooth=smooth)

    def skin(self, name, nodes, edges, mat, subdiv=2, loc=(0, 0, 0), rot=(0, 0, 0)):
        """Organic shape from a skeleton: nodes = [(x, y, z, rx, ry)], edges = [(i, j)].
        Uses the Skin and Subdivision modifiers, which give smooth joined limbs."""
        me = bpy.data.meshes.new(name)
        me.from_pydata([n[:3] for n in nodes], edges, [])
        ob = bpy.data.objects.new(name, me)
        ob.location = Vector(loc) + self.origin
        ob.rotation_euler = Euler(rot, "XYZ")
        me.materials.append(mat)
        self.scene.collection.objects.link(ob)
        ob.modifiers.new("skin", "SKIN")
        sv = me.skin_vertices[0].data
        for i, n in enumerate(nodes):
            sv[i].radius = (n[3], n[4])
            sv[i].use_root = i == 0
        sd = ob.modifiers.new("sub", "SUBSURF")
        sd.levels = subdiv
        sd.render_levels = subdiv
        for p in me.polygons:
            p.use_smooth = True
        self.objs.append((ob, self.part))
        return ob

    def sharp(self, ob, angle_deg):
        """Smooth shading with hard edges above an angle."""
        me = ob.data
        for p in me.polygons:
            p.use_smooth = True
        try:
            me.set_sharp_from_angle(angle=math.radians(angle_deg))
        except Exception:
            pass

    # ---- finishing
    def _evaluated(self):
        """Applies modifiers and transforms; returns [(mesh, part)]."""
        dg = bpy.context.evaluated_depsgraph_get()
        out = []
        for ob, part in self.objs:
            ev = ob.evaluated_get(dg)
            me = bpy.data.meshes.new_from_object(ev, preserve_all_data_layers=True, depsgraph=dg)
            self._lp(me)
            me.transform(ob.matrix_world)
            me["hwm_rigid"] = int(ob.get("hwm_rigid", 0))
            me["hwm_face"] = int(ob.get("hwm_face", 0))
            me["hwm_dens"] = float(ob.get("hwm_dens", 1.0))
            out.append((me, part, [s.material for s in ob.material_slots]))
        return out

    def finish(self, name, tex=2048, ao_strength=0.75, margin=0.004, previews=(), explode_ao=False, density=None, sharp=42, res=(1400, 900), ground=(0.13, 0.2, 0.07), sheet=0, bake_margin=6, variants=None, variant_tex=None,
               maps=True, normal_tex=None, orm_tex=None, maps_view=None, maps_res=(900, 700), alpha=None, ids=False, mask=None):
        """`explode_ao` moves the parts apart for the occlusion bake, so a part that moves in the
        game is not shadowed by its neighbours' rest pose. `density` = {part: factor} gives a part
        more (or less) than its share of the atlas. `variants` = {suffix: fn}: after the main bake
        each fn() is called (it should change material colours) and the colour is baked again on
        the same unwrap to `<name>_<suffix>.png` (at `variant_tex` pixels if given), so one mesh
        can wear several textures (they share the normal and roughness maps).
        `maps` also writes `<name>_n.png` (tangent-space normals, `normal_tex` pixels, default
        `tex`) and `<name>_r.png` (occlusion, roughness, metallic in R, G, B; `orm_tex` pixels,
        default `tex` up to 1024), and the comparison render assets/out/<name>_maps.png from
        `maps_view` (label, camera, target, lens), or a list of them (the others go to
        <name>_maps_<label>.png); default the first preview, or automatic; False skips it.
        `alpha` = {material name: opacity} writes the colour atlas with an alpha channel: those
        materials get that opacity (window glass: under a half, so a client that only cuts out
        leaves the pane open and one that blends draws it as glass; see assets/MAPS.md), the
        rest 1. `ids` (with `maps`) also writes `<name>_id.png`, the ID pass (`bake_ids`), at the
        size of `_r.png`.
        `mask` = (fn, material names): bakes where every texel is in model space (x forward, y
        left, z up, metres) and whether it is on one of those materials, and writes
        fn(position (h, w, 3), on (h, w) bools) -> (h, w) floats in 0..1 as the grey
        `<name>_mk.png`, at twice the size of `_r.png` (`tools/maps` puts it in that map's
        unused red: the horse's markings, assets/MAPS.md "Markings")."""
        scene = self.scene
        # 1. one joined mesh, remembering which part every face belongs to
        parts = sorted(set(p for _, p in self.objs), key=lambda p: (p != "body", p))
        joined = bmesh.new()
        layer = joined.faces.layers.int.new("part")
        # pieces marked `ob["hwm_dens"]` < 1 (hair) share a strip of the atlas instead of being unwrapped (step 2)
        dens_l = joined.faces.layers.float.new("dens")
        any_dens = False
        lpl = joined.verts.layers.float_vector.new("lp")
        mats = []
        skin_w, skin_parts = [], []     # per joined vertex: its bone weights (one row per bone) and its part, when skinned
        for me, part, slots in self._evaluated():
            if self.skeleton is not None and len(me.vertices):
                co = np.zeros(len(me.vertices) * 3, dtype=np.float64)
                me.vertices.foreach_get("co", co)
                # (the head's own skin is weighted as "face": see HumanSkeleton)
                wpart = "face" if me.get("hwm_face", 0) else part
                skin_w.append(self.skeleton.weights(co.reshape(-1, 3), wpart, rigid=bool(me.get("hwm_rigid", 0))))
                skin_parts += [wpart] * len(me.vertices)
            tmp = bmesh.new()
            tmp.from_mesh(me)
            bmesh.ops.triangulate(tmp, faces=list(tmp.faces))
            tmp.to_mesh(me)
            tmp.free()
            base = len(joined.verts)
            dens = float(me.get("hwm_dens", 1.0))
            any_dens = any_dens or dens != 1.0
            lp = me.attributes.get("lp")
            for v in me.vertices:
                nv = joined.verts.new(v.co)
                if lp is not None:
                    nv[lpl] = lp.data[v.index].vector
            joined.verts.ensure_lookup_table()
            for p in me.polygons:
                try:
                    f = joined.faces.new([joined.verts[base + i] for i in p.vertices])
                except ValueError:
                    continue
                f[layer] = parts.index(part)
                f[dens_l] = dens
                f.smooth = p.use_smooth
                m = slots[p.material_index] if slots else None
                if m not in mats:
                    mats.append(m)
                f.material_index = mats.index(m)
            bpy.data.meshes.remove(me)
        skin_rows = None
        if self.skeleton is not None:
            skin_rows = self._refine_joints(joined, np.concatenate(skin_w) if skin_w else np.zeros((0, len(self.skeleton.bones))), skin_parts)
        me = bpy.data.meshes.new(name)
        joined.to_mesh(me)
        joined.free()
        for m in mats:
            me.materials.append(m)
        for ob, _ in self.objs:
            bpy.data.objects.remove(ob)
        self.objs = []
        ob = bpy.data.objects.new(name, me)
        scene.collection.objects.link(ob)
        for o in scene.objects:
            o.select_set(False)
        ob.select_set(True)
        bpy.context.view_layer.objects.active = ob
        try:
            me.set_sharp_from_angle(angle=math.radians(sharp))
        except Exception:
            pass

        # 2. unwrap into one atlas
        # Pieces marked `ob["hwm_dens"]` < 1 (hair: hundreds of small locks) are not unwrapped as
        # islands of their own, which would crowd the face out of the atlas: they all share a strip
        # down the right-hand edge, mapped from their position, and bake their (even) colour there
        me.uv_layers.new(name="UVMap")
        STRIP = 0.045
        da = me.attributes["dens"].data
        shared = [da[p.index].value < 1.0 for p in me.polygons] if any_dens else None

        def select_own():
            # (in edit mode, through bmesh, so vertices and edges follow the faces)
            # the shared faces are hidden, so unwrapping and packing leave them out
            bpy.ops.object.mode_set(mode="EDIT")
            bpy.ops.mesh.reveal(select=False)
            bpy.ops.mesh.select_all(action="SELECT")
            ebm = bmesh.from_edit_mesh(me)
            ebm.faces.ensure_lookup_table()
            for f in ebm.faces:
                if shared[f.index]:
                    f.select_set(False)
                    f.hide_set(True)
            bmesh.update_edit_mesh(me)
        bpy.ops.object.mode_set(mode="EDIT")
        if shared:
            select_own()
        else:
            bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=margin)
        bpy.ops.object.mode_set(mode="OBJECT")
        if density or any_dens:
            uvd = me.uv_layers.active.data
            pa = me.attributes["part"].data
            for p in me.polygons:
                if shared and shared[p.index]:
                    continue
                f = (density or {}).get(parts[pa[p.index].value], 1.0)
                if f != 1.0:
                    for li in p.loop_indices:
                        uvd[li].uv = uvd[li].uv * f
            bpy.ops.object.mode_set(mode="EDIT")
            if shared:
                select_own()
            else:
                bpy.ops.mesh.select_all(action="SELECT")
            bpy.ops.uv.select_all(action="SELECT")
            bpy.ops.uv.pack_islands(rotate=True, margin=margin)
            bpy.ops.object.mode_set(mode="OBJECT")
            if shared:
                uvd = me.uv_layers.active.data      # (edit mode replaced the data)
                # one band of the strip per material (the hair, the brows)
                band = sorted(set(p.material_index for p in me.polygons if shared[p.index]))
                nb = len(band)
                for p in me.polygons:
                    b = band.index(p.material_index) if shared[p.index] else 0
                    for li, vi in zip(p.loop_indices, p.vertices):
                        if shared[p.index]:
                            c = me.vertices[vi].co
                            uvd[li].uv = (1.0 - STRIP + 0.004 + (STRIP - 0.008) * ((c.x + c.y) * 7.0 % 1.0), (b + 0.03 + 0.94 * (c.z * 5.0 % 1.0)) / nb)
                        else:
                            uvd[li].uv = (uvd[li].uv[0] * (1.0 - STRIP - 0.004), uvd[li].uv[1])
                for p in me.polygons:
                    p.select, p.hide = True, False
                for v in me.vertices:
                    v.hide = False
                for e in me.edges:
                    e.hide = False

        # 3. bake colour, ambient occlusion, normals, roughness and metal
        times = {}
        def bake(kind, label, size=tex, samples=4, data=False):
            t0 = time.time()
            r = bake_image(scene, me, name + "_" + label, kind, size, samples, max(1, int(round(bake_margin * size / tex))), data)
            times[label] = round(time.time() - t0, 1)
            return r
        emit, sock = lambda fn: emit_swap(me, fn), feed

        def bake_colour(label):
            # emitted, not the diffuse pass: a metal's diffuse colour is black, and its base colour
            # is what the game needs
            restore = emit(lambda nt, bsdf: sock(nt, bsdf.inputs["Base Color"], True))
            r = bake("EMIT", label)
            restore()
            return r

        def save(img, a, path, size=None, keep_alpha=False):
            if not keep_alpha:
                a[:, :, 3] = 1.0
            img.pixels = a.reshape(-1)
            if size and size != a.shape[0]:
                img.scale(size, size)
                a = np.array(img.pixels[:], dtype=np.float32).reshape(size, size, 4)
            img.filepath_raw = path
            img.file_format = "PNG"
            write_png(path, a, alpha=keep_alpha)
            return path

        col_img, col = bake_colour("col")
        opacity = None
        if alpha:
            def op(nt, bsdf):
                v = nt.nodes.new("ShaderNodeValue")
                m = next((m for m in me.materials if m.node_tree == nt), None)
                v.outputs[0].default_value = next((a for nm, a in alpha.items() if m is not None and m.name.split(".")[0] == nm), 1.0)
                return v.outputs[0]
            restore = emit(op)
            _, opacity = bake("EMIT", "alpha", samples=1, data=True)
            restore()
        variant_cols = []
        for suffix, fn in (variants or {}).items():
            fn()
            variant_cols.append((suffix,) + bake_colour(suffix))
        mask_png = None
        if mask:
            mfn, mnames = mask
            msize = 2 * (orm_tex or min(tex, 1024))
            mmargin = max(1, int(round(bake_margin * msize / tex)))

            def pos_emit(nt, bsdf):
                # (p + 2) / 5: positive, as an emitted colour must be
                v = nt.nodes.new("ShaderNodeVectorMath")
                v.operation = "MULTIPLY_ADD"
                nt.links.new(self._pos(nt), v.inputs[0])
                v.inputs[1].default_value = (0.2, 0.2, 0.2)
                v.inputs[2].default_value = (0.4, 0.4, 0.4)
                return v.outputs[0]

            def on_emit(nt, bsdf):
                v = nt.nodes.new("ShaderNodeValue")
                m = next((m for m in me.materials if m.node_tree == nt), None)
                v.outputs[0].default_value = 1.0 if m is not None and m.name.split(".")[0] in mnames else 0.0
                return v.outputs[0]
            t0 = time.time()
            restore = emit(pos_emit)
            _, mpos = bake_image(scene, me, name + "_mpos", "EMIT", msize, 1, mmargin, True, float_buffer=True)
            restore()
            restore = emit(on_emit)
            _, mon = bake_image(scene, me, name + "_mon", "EMIT", msize, 1, mmargin, True)
            restore()
            times["mask"] = round(time.time() - t0, 1)
            pos = mpos[:, :, :3] * 5.0 - 2.0
            on = (mon[:, :, 0] > 0.5) & (mon[:, :, 3] > 0.5)
            mk = np.clip(np.asarray(mfn(pos, on), dtype=np.float32), 0.0, 1.0)
            mask_png = write_png(os.path.join(GAME, name + "_mk.png"), np.repeat(mk[:, :, None], 3, axis=2))
        shift = {}
        if explode_ao:
            pa = me.attributes["part"].data
            for p in me.polygons:
                for vi in p.vertices:
                    shift[vi] = pa[p.index].value
            sh = me.attributes.new("hwm_shift", "FLOAT_VECTOR", "POINT")
            for vi, n in shift.items():
                me.vertices[vi].co.x += 4.0 * n
                sh.data[vi].vector = (4.0 * n, 0.0, 0.0)
            me.update()
        _, ao = bake("AO", "ao", samples=24)
        # half the samples it used to take, and a light blur instead: less grain for half the time
        for ax in (0, 1):
            ao = (np.roll(ao, 1, axis=ax) + 2.0 * ao + np.roll(ao, -1, axis=ax)) / 4.0
        # a material may take less of the occlusion than the rest (`m["hwm_ao"]`: its own
        # strength): the inside of a mouth, which the sun never reaches and the bake would make black
        ao_str = None
        if any(m is not None and "hwm_ao" in m for m in me.materials):
            def ao_of(nt, bsdf):
                v = nt.nodes.new("ShaderNodeValue")
                m = next((m for m in me.materials if m.node_tree == nt), None)
                v.outputs[0].default_value = float(m.get("hwm_ao", ao_strength)) if m is not None else ao_strength
                return v.outputs[0]
            restore = emit(ao_of)
            _, ao_str = bake("EMIT", "aostr", samples=1, data=True)
            restore()
            ao_str = np.where(ao_str[:, :, 3:4] > 0.5, ao_str[:, :, :1], ao_strength)
        nrm_img = orm = None
        if maps:
            nsize = normal_tex or tex
            osize = orm_tex or min(tex, 1024)
            t0 = time.time()
            nrm, orm = self.bake_maps(me, name, nsize, osize, max(1, int(round(bake_margin * nsize / tex))))
            times["maps"] = round(time.time() - t0, 1)
        debug = {}
        if maps and getattr(self, "debug", False):
            # mean tilt of the baked normals per material, to find a surface that bakes wrongly
            ids = {}
            def mat_id(nt, bsdf):
                n = nt.nodes.new("ShaderNodeValue")
                n.outputs[0].default_value = (len(ids) + 1) / 255.0
                ids[len(ids) + 1] = nt
                return n.outputs[0]
            restore = emit(mat_id)
            _, idm = bake("EMIT", "id", size=nsize, samples=1, data=True)
            restore()
            names = {i + 1: m.name for i, m in enumerate(me.materials)}
            idx = np.rint(idm[:, :, 0] * 255).astype(int)
            tilt = np.hypot(nrm[:, :, 0] - 0.5, nrm[:, :, 1] - 0.5) * 2
            for i, nm in names.items():
                sel = (idx == i) & (idm[:, :, 3] > 0.5)
                if sel.any():
                    debug[nm] = [int(sel.sum()), round(float(tilt[sel].mean()), 3), round(float((tilt[sel] > 0.6).mean()), 3)]
        if explode_ao:
            for vi, n in shift.items():
                me.vertices[vi].co.x -= 4.0 * n
            me.attributes.remove(me.attributes["hwm_shift"])
            me.update()
        idm = None
        if maps and ids:
            t0 = time.time()
            idm = self.bake_ids(me, name, osize, max(1, int(round(bake_margin * osize / tex))))
            times["ids"] = round(time.time() - t0, 1)
        if shared:
            # the shared hair strip is baked from overlapping pieces: its occlusion is noise, and
            # the clients shade the locks' real relief anyway
            ao[:, int(ao.shape[1] * (1.0 - STRIP)) - 2:, :] = 1.0
        shade = 1.0 - (ao_strength if ao_str is None else ao_str) * (1.0 - ao[:, :, :1])
        col[:, :, :3] *= shade
        if opacity is not None:
            col[:, :, 3] = np.where(opacity[:, :, 3] > 0.5, opacity[:, :, 0], 1.0)
        save(col_img, col, os.path.join(GAME, name + ".png"), keep_alpha=opacity is not None)
        variant_pngs = []
        for suffix, v_img, v_col in variant_cols:
            v_col[:, :, :3] *= shade
            variant_pngs.append(save(v_img, v_col, os.path.join(GAME, name + "_" + suffix + ".png"), variant_tex))
        out_maps = {}
        if maps:
            f = tex // osize
            if f >= 1 and f * osize == tex:
                occ = ao[:, :, 0].reshape(osize, f, osize, f).mean(axis=(1, 3))
            else:
                ix = (np.arange(osize) * tex // osize)
                occ = ao[ix][:, ix, 0]
            orm[:, :, 0] = occ
            flat = bpy.data.images.new(name + "_nrm", nsize, nsize, alpha=False)
            flat.colorspace_settings.name = "Non-Color"
            packed = bpy.data.images.new(name + "_orm", osize, osize, alpha=False)
            packed.colorspace_settings.name = "Non-Color"
            out_maps["normal"] = save(flat, nrm, os.path.join(GAME, name + "_n.png"))
            out_maps["orm"] = save(packed, orm, os.path.join(GAME, name + "_r.png"))
            nrm_img, orm_img = flat, packed
            if idm is not None:
                write_png(os.path.join(GAME, name + "_id.png"), idm)
                out_maps["ids"] = os.path.join(GAME, name + "_id.png")

        # 4. export the parts
        me.calc_loop_triangles()
        uv = me.uv_layers.active.data
        normals = me.corner_normals
        part_of = me.attributes["part"].data
        buckets = {p: ({}, [], []) for p in parts}
        for tri in me.loop_triangles:
            p = parts[part_of[tri.polygon_index].value]
            lookup, verts, tris = buckets[p]
            pivot = self.pivots.get(p, Vector((0, 0, 0)))
            idx = []
            for li in tri.loops:
                co = me.vertices[me.loops[li].vertex_index].co - pivot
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
        skin_stats = None
        if self.skeleton is not None:
            wid = np.zeros(len(me.vertices), dtype=np.int32)
            me.attributes["wid"].data.foreach_get("value", wid)
            skin_stats = self._export_skin(name, me, skin_rows[wid])
            skin_stats["joint_cuts"] = self._joint_cuts
        else:
            with open(os.path.join(GAME, name + ".hwm"), "wb") as f:
                # "HWM2" adds each part's pivot (game space) after its counts
                f.write(b"HWM2")
                f.write(struct.pack("<I", len(parts)))
                for p in parts:
                    _, verts, tris = buckets[p]
                    pv = self.pivots.get(p, Vector((0, 0, 0)))
                    f.write(p.encode("ascii")[:16].ljust(16, b"\0"))
                    f.write(struct.pack("<II", len(verts), len(tris)))
                    f.write(struct.pack("<3f", pv.x, pv.z, -pv.y))
                    for v in verts:
                        f.write(struct.pack("<8f", *v))
                    for t in tris:
                        f.write(struct.pack("<3I", *t))
        pivots = {p: [self.pivots.get(p, Vector((0, 0, 0))).x, self.pivots.get(p, Vector((0, 0, 0))).z, -self.pivots.get(p, Vector((0, 0, 0))).y] for p in parts}
        with open(os.path.join(GAME, name + ".json"), "w") as f:
            js = {"parts": parts, "pivots": pivots}
            if self.skeleton is not None:
                js["bones"] = [{"name": b["name"], "parent": b["parent"], "pivot": [b["pivot"][0], b["pivot"][2], -b["pivot"][1]], "kind": b["kind"], "a": b["a"], "b": b["b"]} for b in self.skeleton.bones]
                js["skin"] = skin_stats
            json.dump(js, f, indent=1)

        # 5. previews with the baked textures, as the game will see it
        baked = baked_material(name + "_baked", col_img, nrm_img if maps else None, orm_img if maps else None)
        me.materials.clear()
        me.materials.append(baked)
        for p in me.polygons:
            p.material_index = 0
        shots = self.previews(name, ob, previews, res=res, ground=ground, sheet=sheet)
        stats = {p: {"verts": len(buckets[p][1]), "tris": len(buckets[p][2])} for p in parts}
        if skin_stats:
            stats["skin"] = skin_stats
        result = {"png": col_img.filepath_raw, "variants": variant_pngs, "mask": mask_png, "hwm": os.path.join(GAME, name + ".hwm"), "previews": shots, "parts": stats, "total_tris": sum(len(buckets[p][2]) for p in parts), "bake_seconds": times}
        if debug:
            result["tilt_by_material"] = debug
        if maps:
            result.update(out_maps)
            if maps_view is False:      # the caller will render it (after resizing the maps, say)
                return result
            views = maps_view or (previews[0] if previews else None)
            views = list(views) if views and isinstance(views[0], (tuple, list)) else [views]
            result["maps_preview"] = [maps_preview(name, v, res=maps_res, ground=ground, label=None if i == 0 else v[0]) for i, v in enumerate(views)]
        return result

    def _refine_joints(self, bm, W, parts, limit=0.6, min_len=0.008, passes=3):
        """Cuts every edge whose two ends are weighted very differently (it spans more than about
        a third of a joint's band: the weights run body -> helper -> limb, so they change twice
        as fast as the place in the band), so that no single triangle has to take a whole bend or twist: a
        decimated neck or a long quad down a hem would otherwise fold into shards. New vertices
        are weighted by the same rule as the piece they are on. Returns the weight rows; the
        vertex layer "wid" says which row is each vertex's."""
        wid = bm.verts.layers.int.new("wid")
        bm.verts.ensure_lookup_table()
        rows = [w for w in W]
        parts = list(parts)
        for i, v in enumerate(bm.verts):
            v[wid] = i
        self._joint_cuts = 0
        for _ in range(passes):
            cut = [e for e in bm.edges if e.calc_length() > min_len and 0.5 * float(np.abs(rows[e.verts[0][wid]] - rows[e.verts[1][wid]]).sum()) > limit]
            if not cut:
                break
            self._joint_cuts += len(cut)
            n0 = len(bm.verts)
            bmesh.ops.subdivide_edges(bm, edges=cut, cuts=1)
            bm.verts.index_update()
            bm.verts.ensure_lookup_table()
            for v in bm.verts[n0:]:      # the new ones: each lies between two old vertices of one piece
                part = "body"
                for e in v.link_edges:
                    o = e.other_vert(v)
                    if o.index < n0:
                        part = parts[o[wid]]
                        break
                v[wid] = len(rows)
                rows.append(self.skeleton.weights(np.array([v.co[:]], dtype=np.float64), part, each=True)[0])
                parts.append(part)
            bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
        return np.array(rows)

    def _export_skin(self, name, me, W):
        """Writes the whole unwrapped mesh as one skinned mesh ("HWM3", see the top of this file)."""
        sk = self.skeleton
        nb = len(sk.bones)
        # the four strongest bones of every vertex, as bytes that sum to 255
        order = np.argsort(-W, axis=1)[:, :4]
        w4 = np.take_along_axis(W, order, axis=1)
        w4 = w4 / np.maximum(w4.sum(axis=1, keepdims=True), 1e-9)
        q = np.floor(w4 * 255.0 + 0.5).astype(np.int64)
        q[:, 0] += 255 - q.sum(axis=1)
        order = np.where(q > 0, order, 0)
        uv = me.uv_layers.active.data
        normals = me.corner_normals
        lookup, verts, tris = {}, [], []
        for tri in me.loop_triangles:
            idx = []
            for li in tri.loops:
                vi = me.loops[li].vertex_index
                co = me.vertices[vi].co
                n = normals[li].vector
                u = uv[li].uv
                key = (vi, round(n.x, 2), round(n.y, 2), round(n.z, 2), round(u.x, 4), round(u.y, 4))
                i = lookup.get(key)
                if i is None:
                    i = len(verts)
                    lookup[key] = i
                    verts.append(struct.pack("<8f4B4B", co.x, co.z, -co.y, n.x, n.z, -n.y, u.x, 1.0 - u.y, *[int(b) for b in order[vi]], *[int(b) for b in q[vi]]))
                idx.append(i)
            tris.append(idx)
        with open(os.path.join(GAME, name + ".hwm"), "wb") as f:
            f.write(b"HWM3")
            f.write(struct.pack("<II", 1, nb))
            for b in sk.bones:
                pv, bl = b["pivot"], b["bulge"]
                f.write(b["name"].encode("ascii")[:16].ljust(16, b"\0"))
                f.write(struct.pack("<i3fIii3f", b["parent"], pv[0], pv[2], -pv[1], b["kind"], b["a"], b["b"], bl[0], bl[2], -bl[1]))
            f.write(b"skin".ljust(16, b"\0"))
            f.write(struct.pack("<II3fI", len(verts), len(tris), 0.0, 0.0, 0.0, 1))
            f.write(b"".join(verts))
            for t in tris:
                f.write(struct.pack("<3I", *t))
        used = (q > 0).sum(axis=1)
        return {"verts": len(verts), "tris": len(tris), "bones": nb, "influences": [int((used == i).sum()) for i in range(1, 5)]}

    def bake_maps(self, me, name, normal_tex, orm_tex=None, margin=6):
        """Bakes the materials on the unwrapped mesh `me` (which must be the active, selected
        object's mesh, still wearing the kit's materials) to a tangent-space normal map and to
        roughness (G) and metallic (B). Returns the two pixel arrays (h, w, 4), rows from the
        bottom; red of the second is 1.0 for the caller to fill with ambient occlusion. Any
        finish() that does its own unwrap and colour bake (carkit.CarKit.finish) can call this
        after the unwrap and write the arrays with write_png() to <name>_n.png and <name>_r.png."""
        scene = self.scene
        orm_tex = orm_tex or min(normal_tex, 1024)
        # relief from the materials' Bump (and Bevel) nodes, in the tangent space of this unwrap
        _, nrm = bake_image(scene, me, name + "_n", "NORMAL", normal_tex, 12, margin, True)

        def rough_metal(nt, bsdf):
            c = nt.nodes.new("ShaderNodeCombineXYZ")
            c.inputs[0].default_value = 1.0
            nt.links.new(feed(nt, bsdf.inputs["Roughness"]), c.inputs[1])
            nt.links.new(feed(nt, bsdf.inputs["Metallic"]), c.inputs[2])
            return c.outputs[0]
        restore = emit_swap(me, rough_metal)
        _, orm = bake_image(scene, me, name + "_r", "EMIT", orm_tex, 6, max(1, margin * orm_tex // normal_tex), True)
        restore()
        # unbaked texels: flat normal, and the average roughness (so mip-maps do not bleed black)
        covered = orm[:, :, 3] > 0.5
        if covered.any() and not covered.all():
            orm[~covered, :3] = orm[covered, :3].mean(axis=0)
        orm[:, :, 0] = 1.0
        # normals: unit length, never pointing into the surface
        v = nrm[:, :, :3] * 2.0 - 1.0
        v[:, :, 2] = np.maximum(v[:, :, 2], 0.05)
        v /= np.linalg.norm(v, axis=2, keepdims=True)
        nrm[:, :, :3] = v * 0.5 + 0.5
        nrm[:, :, 3] = orm[:, :, 3] = 1.0
        return nrm, orm

    # what a skin texel lets through from behind (0..1) as a function of the rest-pose positions
    # (n, 3) of its vertices: thin ears and fingers (`bake_ids`); None = nothing
    translucency = None

    def bake_ids(self, me, name, size, margin=6):
        """Bakes the ID pass (assets/MAPS.md, "The ID pass") of the unwrapped mesh `me` (active,
        selected, still wearing the kit's materials). Returns the pixels (h, w, 4), rows from the
        bottom: R = class (`class_of`) x 32; G = the direction, in the game's uv (v down), in
        which the island runs up the model (Blender +z), as a turn 0..255; B = for a material
        with a woven detail (`m["hwm_detail"]`: its repeat in metres) how many repeats one unit
        of uv spans / 4, for skin how much light it lets through (`translucency`) x 255."""
        import bpy_extras.mesh_utils as mu
        me.calc_loop_triangles()
        nv, nl, nt = len(me.vertices), len(me.loops), len(me.loop_triangles)
        co = np.zeros(nv * 3, np.float64)
        me.vertices.foreach_get("co", co)
        co = co.reshape(nv, 3)
        lv = np.zeros(nl, np.int64)
        me.loops.foreach_get("vertex_index", lv)
        uv = np.zeros(nl * 2, np.float64)
        me.uv_layers.active.data.foreach_get("uv", uv)
        uv = uv.reshape(nl, 2)
        tl = np.zeros(nt * 3, np.int64)
        me.loop_triangles.foreach_get("loops", tl)
        tl = tl.reshape(nt, 3)
        tp = np.zeros(nt, np.int64)
        me.loop_triangles.foreach_get("polygon_index", tp)
        P, U = co[lv[tl]], uv[tl]
        e1, e2, d1, d2 = P[:, 1] - P[:, 0], P[:, 2] - P[:, 0], U[:, 1] - U[:, 0], U[:, 2] - U[:, 0]
        det = d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0]
        ok = np.abs(det) > 1e-12
        sd = np.where(ok, det, 1.0)
        Pu = (e1 * d2[:, 1:2] - e2 * d1[:, 1:2]) / sd[:, None]
        Pv = (e2 * d1[:, 0:1] - e1 * d2[:, 0:1]) / sd[:, None]
        a3 = 0.5 * np.linalg.norm(np.cross(e1, e2), axis=1) * ok
        au = 0.5 * np.abs(det) * ok
        # up the model, in the game's uv (whose v runs down the image)
        grad = np.stack([Pu[:, 2], -Pv[:, 2]], axis=1) * a3[:, None]
        npoly = len(me.polygons)
        mi = np.zeros(npoly, np.int64)
        me.polygons.foreach_get("material_index", mi)
        cls_m = np.array([class_of(m) for m in me.materials] or [0], np.int64)
        per_m = np.array([float(m.get("hwm_detail", 0.0)) if m is not None else 0.0 for m in me.materials] or [0.0])
        island = np.zeros(npoly, np.int64)
        for i, polys in enumerate(mu.mesh_linked_uv_islands(me)):
            island[polys] = i
        ti = island[tp]
        ni = int(island.max()) + 1
        A3 = np.bincount(ti, a3, ni)
        AU = np.bincount(ti, au, ni)
        G = np.stack([np.bincount(ti, grad[:, 0], ni), np.bincount(ti, grad[:, 1], ni)], axis=1)
        turn = (np.rint(np.arctan2(G[:, 1], G[:, 0]) / (2 * math.pi) * 256.0) % 256)
        mpu = np.sqrt(A3 / np.maximum(AU, 1e-12))       # metres per unit of uv, per island
        pc = island                                        # per polygon
        cls_p, per_p = cls_m[mi], per_m[mi]
        dens = np.where(per_p > 0, np.clip(np.rint(mpu[pc] / np.maximum(per_p, 1e-6) / 4.0), 0, 255), 0)
        # per corner (the translucency follows the vertices)
        lp = np.zeros(nl, np.int64)
        for p in me.polygons:
            lp[p.loop_start:p.loop_start + p.loop_total] = p.index
        b = dens[lp].astype(np.float64)
        if self.translucency is not None:
            t = np.clip(self.translucency(co), 0.0, 1.0)
            b = np.where(cls_p[lp] == CLASSES.index("skin"), np.rint(t[lv] * 255.0), b)
        col = np.stack([cls_p[lp] * 32.0, turn[pc][lp], b, np.full(nl, 255.0)], axis=1) / 255.0
        attr = me.color_attributes.get("hwm_id") or me.color_attributes.new("hwm_id", "FLOAT_COLOR", "CORNER")
        attr.data.foreach_set("color", col.astype(np.float32).reshape(-1))
        me.update()

        def emit_id(nt, bsdf):
            at = nt.nodes.new("ShaderNodeAttribute")
            at.attribute_name = "hwm_id"
            return at.outputs["Color"]
        restore = emit_swap(me, emit_id)
        _, idm = bake_image(self.scene, me, name + "_id", "EMIT", size, 1, margin, True)
        restore()
        me.color_attributes.remove(me.color_attributes["hwm_id"])
        uncovered = idm[:, :, 3] < 0.5
        idm[uncovered, :3] = 0.0
        idm[:, :, 3] = 1.0
        return idm

    def previews(self, name, ob, views, res=(1400, 900), ground=(0.13, 0.2, 0.07), samples=48, sheet=0):
        scene = self.scene
        scene.render.film_transparent = False
        gm = bpy.data.materials.new("ground")
        gm.use_nodes = True
        gm.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (ground[0], ground[1], ground[2], 1)
        g = bpy.data.meshes.new("ground")
        g.from_pydata([(-60, -60, 0), (60, -60, 0), (60, 60, 0), (-60, 60, 0)], [], [(0, 1, 2, 3)])
        go = bpy.data.objects.new("ground", g)
        g.materials.append(gm)
        scene.collection.objects.link(go)
        sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
        sun.data.energy = 4.0
        sun.data.angle = 0.05
        sun.rotation_euler = (math.radians(55), 0, math.radians(35))
        scene.collection.objects.link(sun)
        w = bpy.data.worlds.new("w")
        w.use_nodes = True
        w.node_tree.nodes["Background"].inputs["Color"].default_value = (0.6, 0.72, 0.95, 1)
        w.node_tree.nodes["Background"].inputs["Strength"].default_value = 1.1
        scene.world = w
        cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
        scene.collection.objects.link(cam)
        scene.camera = cam
        scene.cycles.samples = samples
        scene.render.resolution_x, scene.render.resolution_y, scene.render.resolution_percentage = res[0], res[1], 100
        scene.render.image_settings.file_format = "PNG"
        out = []
        for label, pos, target, lens in views:
            cam.location = pos
            d = Vector(target) - Vector(pos)
            cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
            cam.data.lens = lens
            path = os.path.join(OUT, "%s_%s.png" % (name, label))
            scene.render.filepath = path
            bpy.ops.render.render(write_still=True)
            out.append(path)
        if sheet and out:
            # every view on one sheet (rows of `sheet`), for a quick look
            tiles = []
            for path in out:
                img = bpy.data.images.load(path)
                w, h = img.size
                tiles.append(np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4))
                bpy.data.images.remove(img)
            h, w = tiles[0].shape[:2]
            rows = []
            for i in range(0, len(tiles), sheet):
                row = tiles[i:i + sheet]
                row += [np.zeros_like(tiles[0])] * (sheet - len(row))
                rows.append(np.concatenate(row, axis=1))
            big = np.concatenate(rows[::-1], axis=0)
            big[:, :, 3] = 1.0
            img = bpy.data.images.new(name + "_sheet", big.shape[1], big.shape[0], alpha=False)
            img.pixels = big.reshape(-1)
            img.filepath_raw = os.path.join(OUT, "%s_sheet.png" % name)
            img.file_format = "PNG"
            img.save()
            out.append(img.filepath_raw)
        return out


def bake_image(scene, me, label, kind, size, samples=4, margin=6, data=False, float_buffer=False):
    """One Cycles bake of the active object into a new image; returns (image, pixels (h, w, 4))."""
    img = bpy.data.images.new(label, size, size, alpha=data, float_buffer=float_buffer)
    if data:
        img.colorspace_settings.name = "Non-Color"
    for m in me.materials:
        nt = m.node_tree
        node = nt.nodes.get("bake_target") or nt.nodes.new("ShaderNodeTexImage")
        node.name = "bake_target"
        node.image = img
        nt.nodes.active = node
    scene.cycles.samples = samples
    scene.render.bake.margin = margin
    if kind == "NORMAL":
        scene.render.bake.normal_space = "TANGENT"
        scene.render.bake.normal_r, scene.render.bake.normal_g, scene.render.bake.normal_b = "POS_X", "POS_Y", "POS_Z"
    bpy.ops.object.bake(type=kind)
    return img, np.array(img.pixels[:], dtype=np.float32).reshape(size, size, 4)


def emit_swap(me, fn):
    """Temporarily makes every material of `me` emit fn(node tree, bsdf) -> socket; returns the
    function that puts the surfaces back."""
    saved = []
    for m in me.materials:
        nt = m.node_tree
        out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
        old = out.inputs["Surface"].links[0].from_socket
        before = set(nt.nodes)
        e = nt.nodes.new("ShaderNodeEmission")
        nt.links.new(fn(nt, nt.nodes.get("Principled BSDF")), e.inputs["Color"])
        nt.links.new(e.outputs[0], out.inputs["Surface"])
        saved.append((nt, out, old, before))

    def restore():
        for nt, out, old, before in saved:
            nt.links.new(old, out.inputs["Surface"])
            for n in list(nt.nodes):
                if n not in before and n.name != "bake_target":
                    nt.nodes.remove(n)
    return restore


def feed(nt, inp, vec=False):
    """What feeds a BSDF input, as a socket."""
    if inp.links:
        return inp.links[0].from_socket
    if vec:
        n = nt.nodes.new("ShaderNodeRGB")
        n.outputs[0].default_value = inp.default_value[:]
    else:
        n = nt.nodes.new("ShaderNodeValue")
        n.outputs[0].default_value = inp.default_value
    return n.outputs[0]


def write_png(path, a, alpha=False):
    """Writes (h, w, 3+) floats in 0..1, rows from the bottom as Blender keeps them, as an 8-bit RGB
    PNG (RGBA with `alpha`), exactly as given (no colour management), with adaptive row filters
    and full deflate: a good deal smaller than Blender's own PNG writer makes them."""
    px = np.clip(np.rint(a[::-1, :, :4 if alpha else 3] * 255.0), 0, 255).astype(np.uint8)
    h, w, c = px.shape
    raw = px.reshape(h, w * c).astype(np.int16)
    left = np.zeros_like(raw)
    left[:, c:] = raw[:, :-c]
    up = np.zeros_like(raw)
    up[1:] = raw[:-1]
    ul = np.zeros_like(raw)
    ul[1:, c:] = raw[:-1, :-c]
    pa, pb, pc = np.abs(up - ul), np.abs(left - ul), np.abs(left + up - 2 * ul)
    paeth = np.where((pa <= pb) & (pa <= pc), left, np.where(pb <= pc, up, ul))
    cands = [((x) & 255).astype(np.uint8) for x in (raw, raw - left, raw - up, raw - (left + up) // 2, raw - paeth)]
    cost = np.stack([np.abs(x.astype(np.int8).astype(np.int32)).sum(axis=1) for x in cands])
    best = cost.argmin(axis=0)
    out = np.empty((h, 1 + w * c), np.uint8)
    out[:, 0] = best
    for f in range(5):
        rows = best == f
        out[rows, 1:] = cands[f][rows]

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6 if c == 4 else 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(out.tobytes(), 9)) + chunk(b"IEND", b""))
    return path


# ---- the baked look: what the game gets
def baked_material(name, col_img, nrm_img=None, orm_img=None, rough=0.8, cull=False):
    """Principled material from the shipped maps. Without the normal and roughness maps it is the
    old look: colour only, one roughness everywhere, no metal. `cull` leaves the back of every
    face out, as the game draws people (only vehicles are drawn from both sides): a gap in the
    clothes then shows what is behind the figure, as it will in the game, instead of the inside
    of the cloth."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    if cull:
        m.use_backface_culling = True
        out = nt.nodes["Material Output"]
        geo = nt.nodes.new("ShaderNodeNewGeometry")
        clear = nt.nodes.new("ShaderNodeBsdfTransparent")
        mix = nt.nodes.new("ShaderNodeMixShader")
        nt.links.new(geo.outputs["Backfacing"], mix.inputs[0])
        nt.links.new(bsdf.outputs[0], mix.inputs[1])
        nt.links.new(clear.outputs[0], mix.inputs[2])
        nt.links.new(mix.outputs[0], out.inputs["Surface"])
    t = nt.nodes.new("ShaderNodeTexImage")
    t.image = col_img
    nt.links.new(t.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = rough
    if orm_img is not None:
        r = nt.nodes.new("ShaderNodeTexImage")
        r.image = orm_img
        sep = nt.nodes.new("ShaderNodeSeparateColor")
        nt.links.new(r.outputs["Color"], sep.inputs[0])
        nt.links.new(sep.outputs[1], bsdf.inputs["Roughness"])
        nt.links.new(sep.outputs[2], bsdf.inputs["Metallic"])
    if nrm_img is not None:
        n = nt.nodes.new("ShaderNodeTexImage")
        n.image = nrm_img
        nm = nt.nodes.new("ShaderNodeNormalMap")
        nm.space = "TANGENT"
        nm.uv_map = "UVMap"
        nt.links.new(n.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs[0], bsdf.inputs["Normal"])
    return m


def read_hwm(path, skin=False):
    """[(part, pivot, verts (n, 8) in game space, tris)] from an HWM2 or HWM3 file. With `skin`,
    returns (that list, bones, [(bone indices (n, 4), weights (n, 4) as 0..1) or None per mesh])."""
    out, bones, skins = [], [], []
    with open(path, "rb") as f:
        d = f.read()
    assert d[:4] in (b"HWM2", b"HWM3"), path
    v3 = d[:4] == b"HWM3"
    n = struct.unpack_from("<I", d, 4)[0]
    o = 8
    if v3:
        nb = struct.unpack_from("<I", d, 8)[0]
        o = 12
        for _ in range(nb):
            parent, px, py, pz, kind, a, b, bx, by, bz = struct.unpack_from("<i3fIii3f", d, o + 16)
            bones.append({"name": d[o:o + 16].split(b"\0")[0].decode(), "parent": parent, "pivot": (px, py, pz), "kind": kind, "a": a, "b": b, "bulge": (bx, by, bz)})
            o += 56
    for _ in range(n):
        part = d[o:o + 16].split(b"\0")[0].decode()
        nv, ntri = struct.unpack_from("<II", d, o + 16)
        pv = struct.unpack_from("<3f", d, o + 24)
        o += 36
        flags = 0
        if v3:
            flags = struct.unpack_from("<I", d, o)[0]
            o += 4
        if flags & 1:
            raw = np.frombuffer(d, dtype=np.dtype([("v", "<f4", 8), ("j", "u1", 4), ("w", "u1", 4)]), count=nv, offset=o)
            v = raw["v"].copy()
            skins.append((raw["j"].astype(np.int64), raw["w"].astype(np.float64) / 255.0))
            o += nv * 40
        else:
            v = np.frombuffer(d, dtype="<f4", count=nv * 8, offset=o).reshape(nv, 8)
            skins.append(None)
            o += nv * 32
        t = np.frombuffer(d, dtype="<u4", count=ntri * 3, offset=o).reshape(ntri, 3)
        o += ntri * 12
        out.append((part, pv, v, t))
    return (out, bones, skins) if skin else out


def load_shipped(scene, name, mat, at=(0, 0, 0)):
    """The exported model as one object: positions, normals and UVs exactly as in the .hwm."""
    co, no, uv, tri = [], [], [], []
    base = 0
    for part, pv, v, t in read_hwm(os.path.join(GAME, name + ".hwm")):
        p = v[:, 0:3] + np.array(pv, dtype=np.float32)
        co.append(np.stack([p[:, 0], -p[:, 2], p[:, 1]], axis=1))
        no.append(np.stack([v[:, 3], -v[:, 5], v[:, 4]], axis=1))
        uv.append(np.stack([v[:, 6], 1.0 - v[:, 7]], axis=1))
        tri.append(t.astype(np.int64) + base)
        base += len(v)
    co, no, uv, tri = np.concatenate(co), np.concatenate(no), np.concatenate(uv), np.concatenate(tri)
    me = bpy.data.meshes.new(name + "_shipped")
    me.from_pydata(co.tolist(), [], tri.tolist())
    li = np.zeros(len(me.loops), dtype=np.int32)
    me.loops.foreach_get("vertex_index", li)
    me.uv_layers.new(name="UVMap").data.foreach_set("uv", uv[li].astype(np.float32).reshape(-1))
    for p in me.polygons:
        p.use_smooth = True
    try:
        cn = me.attributes.new("custom_normal", "FLOAT_VECTOR", "CORNER")
        cn.data.foreach_set("vector", no[li].astype(np.float32).reshape(-1))
    except Exception:
        me.set_sharp_from_angle(angle=math.radians(50))
    me.materials.append(mat)
    ob = bpy.data.objects.new(name + "_shipped", me)
    ob.location = at
    scene.collection.objects.link(ob)
    return ob, co


def maps_preview(name, view=None, res=(900, 700), ground=(0.13, 0.2, 0.07), samples=40, sun_elevation=20.0, sun_turn=None, label=None, colour=None):
    """Renders the exported model (game/assets/<name>.hwm and its PNGs, read back from disk) under
    a low sun and a sky, twice: left with the colour texture only (the look before the maps),
    right with colour + normal + roughness / metallic. Writes assets/out/<name>_maps.png (or
    <name>_maps_<label>.png). `view` = (label, camera, target, lens) or None for a three-quarter
    view fitted to the model. `colour` picks another colour texture (a coat variant's file name)."""
    scene = bpy.data.scenes.new(name + "_maps")
    scene.render.engine = "CYCLES"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = False
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y, scene.render.resolution_percentage = res[0], res[1], 100
    scene.render.image_settings.file_format = "PNG"

    def load(suffix, data):
        path = os.path.join(GAME, name + suffix + ".png")
        if not os.path.exists(path):
            return None
        img = bpy.data.images.load(path, check_existing=False)
        if data:
            img.colorspace_settings.name = "Non-Color"
        return img
    col = bpy.data.images.load(os.path.join(GAME, colour), check_existing=False) if colour else load("", False)
    old = baked_material(name + "_old", col)
    new = baked_material(name + "_new", col, load("_n", True), load("_r", True))
    ob, co = load_shipped(scene, name, old)
    lo, hi = co.min(axis=0), co.max(axis=0)
    c, r = (lo + hi) / 2, float(np.linalg.norm(hi - lo)) / 2
    if view is None:
        view = ("maps", tuple(c + np.array([0.62, -0.72, 0.30]) * r * 3.3), tuple(c), 50)
    gm = bpy.data.materials.new("ground")
    gm.use_nodes = True
    gm.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (ground[0], ground[1], ground[2], 1)
    gm.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.9
    g = bpy.data.meshes.new("ground")
    g.from_pydata([(-60, -60, 0), (60, -60, 0), (60, 60, 0), (-60, 60, 0)], [], [(0, 1, 2, 3)])
    g.materials.append(gm)
    scene.collection.objects.link(bpy.data.objects.new("ground", g))
    # the sun low, on the camera's side and off to one side, so relief and gloss both show
    d = Vector(view[2]) - Vector(view[1])
    turn = math.atan2(d.y, d.x) + math.radians(180.0 - 55.0) if sun_turn is None else math.radians(sun_turn)
    el = math.radians(sun_elevation)
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 4.5
    sun.data.color = (1.0, 0.86, 0.68)
    sun.data.angle = 0.03
    to_sun = Vector((math.cos(turn) * math.cos(el), math.sin(turn) * math.cos(el), math.sin(el)))
    sun.rotation_euler = to_sun.to_track_quat("Z", "Y").to_euler()
    scene.collection.objects.link(sun)
    w = bpy.data.worlds.new("sky")
    w.use_nodes = True
    bg = w.node_tree.nodes["Background"]
    try:
        sky = w.node_tree.nodes.new("ShaderNodeTexSky")
        sky.sky_type = "HOSEK_WILKIE"
        sky.sun_direction = to_sun
        sky.turbidity = 3.0
        w.node_tree.links.new(sky.outputs[0], bg.inputs["Color"])
        bg.inputs["Strength"].default_value = 1.3
    except Exception:
        bg.inputs["Color"].default_value = (0.6, 0.72, 0.95, 1)
        bg.inputs["Strength"].default_value = 1.0
    scene.world = w
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    scene.collection.objects.link(cam)
    scene.camera = cam
    cam.location = view[1]
    cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
    cam.data.lens = view[3]
    tiles = []
    for tag, mat in (("old", old), ("new", new)):
        ob.data.materials.clear()
        ob.data.materials.append(mat)
        path = os.path.join(OUT, "%s_maps_%s.png" % (name, tag))
        scene.render.filepath = path
        bpy.ops.render.render(write_still=True, scene=scene.name)
        img = bpy.data.images.load(path, check_existing=False)
        tiles.append(np.array(img.pixels[:], dtype=np.float32).reshape(res[1], res[0], 4))
        bpy.data.images.remove(img)
        os.remove(path)
    gap = np.ones((res[1], 6, 4), dtype=np.float32)
    big = np.concatenate([tiles[0], gap, tiles[1]], axis=1)
    big[:, :, 3] = 1.0
    out = bpy.data.images.new(name + "_maps", big.shape[1], big.shape[0], alpha=False)
    out.pixels = big.reshape(-1)
    out.filepath_raw = os.path.join(OUT, "%s_maps%s.png" % (name, "_" + label if label else ""))
    out.file_format = "PNG"
    out.save()
    path = out.filepath_raw
    bpy.data.images.remove(out)
    bpy.data.scenes.remove(scene)
    return path


# ---- skinned characters: the skeleton, the weights, and a posed preview of the exported file
def _ss(t):
    t = np.clip(t, 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def _chain(s):
    """`s` runs 0..1 through the band round a joint: weights for the bone before it, the helper
    turned halfway, and the bone after it (piecewise linear through the helper)."""
    return np.clip(1.0 - 2.0 * s, 0.0, 1.0), 1.0 - np.abs(2.0 * s - 1.0), np.clip(2.0 * s - 1.0, 0.0, 1.0)


class HumanSkeleton:
    """The joints every character shares (map/src/models.rs) as bones, the derived half-turn
    helpers at hips, knees, shoulders, elbows, neck and wrists, the bones of the face and the
    fingers, and the rule that weights a vertex from where it is in the rest pose and which limb
    its piece was built for (the piece's part name):

      thigh_*/shin_*  one leg: body -> hip -> thigh -> knee -> shin, by height
      upper_*/fore_*  one arm: body -> shoulder -> upper -> elbow -> fore -> wrist, by height
      head            rigid (hats, hair), except the neck column below the jaw, which blends into
                      the body
      face            (a piece of the head marked `k.face(ob)`: the head's own skin) as `head`,
                      and then: below the line of the mouth it follows `jaw` (a step across the
                      mouth itself, a widening blend out over the cheeks), round each corner of
                      the mouth `lip_l` / `lip_r`, the middle of the upper lip `lip_u` and of the
                      lower `lip_d` (a child of the jaw), over each eye `brow_l` / `brow_r`
      eye_*, jaw      rigid on that bone (eyeballs; the lower teeth)
      tongue          rigid on the tongue (a child of the jaw)
      lidu_*, lidd_*  an upper or lower eyelid: its edge follows the lid bone (which turns about
                      the middle of the eye), its root stays with the head
      hand_*          the palm: wrist helper at the top, the hand below
      idx_*, fng_*    the index finger, and the other three: hand -> first joint -> second joint
      thumb_*         hand -> thumb
      body (others)   the trunk, except that it follows the thighs below the hip line (seat, hems,
                      skirts) and the upper arm close round the shoulder joint
      the trunk       (whatever any piece gives the trunk, `_trunk`) by height: the pelvis
                      `body`, through `waist` to `spine` (lower back), through `back` to
                      `chest`, and over the top of each shoulder to `clav_*`; a rigid trunk
                      piece goes wholly to the one of these at its middle
      the foot        (the shin's share of a leg, `_foot`): shin, through `ankle_*` to `foot_*`
                      below the ankle and over the instep, through `ball_*` to `toe_*`

    The same rule serves a leg and the seat it runs into, so surfaces that pass through each other
    there move together. A piece smaller than `small` metres across (a button, a pouch, a stud) is
    weighted as one, from its middle, so it rides the cloth without being bent. Blender space: z
    up, facing -y, +x his left.

    The head is modelled at life size and enlarged about the neck, and hands are scaled about the
    wrist, by amounts that differ between characters: `fit(head=, hand=)` moves the face and
    finger bones to suit, and must be called before anything is weighted."""
    HIP_X, HIP_Z, KNEE_Z = 0.1, 0.82, 0.40
    SH_X, SH_Z, ELBOW_Z, PALM_Z, WRIST_Z = 0.196, 1.385, 1.075, 0.74, 0.81
    NECK = (0.0, 0.012, 1.545)
    # the face at life size (person_kit.Head)
    EYE = (0.032, -0.063, 1.655)
    BROW = (0.031, -0.086, 1.678)
    JAW = (0.0, 0.010, 1.630)
    MOUTH_Z, CORNER = 1.5846, (0.0245, -0.088, 1.5846)
    # the middle of the upper and the lower lip, and the root of the tongue (skeleton v3)
    LIP_U, LIP_D, TONGUE = (0.0, -0.096, 1.5905), (0.0, -0.094, 1.5785), (0.0, -0.056, 1.5766)
    # the hand, from the wrist (person_kit.hand): knuckle line, second joints, the root of the thumb
    KNUCKLE, JOINT2, THUMB, THUMB_DIR = -0.086, -0.120, (-0.006, -0.031, -0.024), (-0.30, -0.42, -0.86)
    IDX_Y, FNG_Y = -0.029, 0.009
    # the trunk and the feet (skeleton v2, after every bone above): the back in four above the
    # pelvis (lower back, middle of the back, chest, upper back), each collarbone from the top of
    # the breastbone, the ankle and the ball of the foot. Each piece of the back is (name, its
    # helper's name, (y, z) of its pivot, band): `band` is half the height over which a vertex
    # goes from the piece below to this one. The pivots run back as they go up, like a spine.
    # The feet sit under the hips at x = +-HIP_X.
    SPINE = (("spine", "waist", (0.025, 0.98), 0.05), ("spine2", "mid", (0.03, 1.08), 0.04),
             ("chest", "back", (0.035, 1.18), 0.04), ("chest2", "upback", (0.04, 1.29), 0.045))
    CLAV = (0.03, -0.04, 1.40)
    ANKLE, ANKLE_BAND = (0.015, 0.085), 0.045
    BALL, BALL_BAND = (-0.115, 0.025), 0.02
    RIGID = ("eye_l", "eye_r", "jaw", "tongue")
    FLEX = ("head", "face", "lidu", "lidd", "hand", "idx", "fng", "thumb")

    def __init__(self, neck_r=0.060, knee=0.065, elbow=0.050, hip=(0.07, 0.13), shoulder=(0.05, 0.11), small=0.13, bulge=None, head=1.0, hand=1.0):
        self.neck_r, self.knee, self.elbow, self.hip, self.shoulder, self.small = neck_r, knee, elbow, hip, shoulder, small
        self._bulge = bulge or {}
        self.fit(head, hand)

    def hs(self, p):
        """A life-size point of the head, as enlarged."""
        return tuple(self.NECK[i] + (p[i] - self.NECK[i]) * self.head_s for i in range(3))

    def hw(self, s, c):
        """A point of the hand on side `s` (1 his left), given from the wrist at life size."""
        return (s * (self.SH_X + c[0] * self.hand_s), c[1] * self.hand_s, self.WRIST_Z + c[2] * self.hand_s)

    def fit(self, head=None, hand=None):
        if head is not None:
            self.head_s = float(head)
        if hand is not None:
            self.hand_s = float(hand)
        B = []
        bulge = self._bulge

        def bone(name, parent, pivot, kind=0, a=-1, b=-1):
            B.append({"name": name, "parent": parent, "pivot": tuple(float(c) for c in pivot), "kind": kind, "a": a, "b": b, "bulge": tuple(bulge.get(name, (0.0, 0.0, 0.0)))})
            return len(B) - 1
        bone("body", -1, (0, 0, 0))
        bone("head", 0, self.NECK)
        for s in (1, -1):
            bone("thigh_" + "lr"[s < 0], 0, (s * self.HIP_X, 0, self.HIP_Z))
        for s in (1, -1):
            bone("shin_" + "lr"[s < 0], 2 + (s < 0), (s * self.HIP_X, 0, self.KNEE_Z))
        for s in (1, -1):
            bone("upper_" + "lr"[s < 0], 0, (s * self.SH_X, 0, self.SH_Z))
        for s in (1, -1):
            bone("fore_" + "lr"[s < 0], 6 + (s < 0), (s * self.SH_X, 0, self.ELBOW_Z))
        bone("hand_r", 9, (-self.SH_X, 0, self.PALM_Z))
        ix = {b["name"]: i for i, b in enumerate(B)}
        for name, a, b in (("hip", "body", "thigh"), ("knee", "thigh", "shin"), ("shoulder", "body", "upper"), ("elbow", "upper", "fore")):
            for t in "lr":
                ia, ib = ix[a if a == "body" else a + "_" + t], ix[b + "_" + t]
                bone(name + "_" + t, ia, B[ib]["pivot"], 1, ia, ib)
        bone("neck", 0, self.NECK, 1, 0, 1)
        # (everything above is the skeleton of the first skinned files, in their order)
        hl = bone("hand_l", 8, (self.SH_X, 0, self.PALM_Z))
        hands = {"l": hl, "r": 10}
        for s in (1, -1):
            t = "lr"[s < 0]
            bone("eye_" + t, 1, self.hs((s * self.EYE[0], self.EYE[1], self.EYE[2])))
        for nm in ("lidu_", "lidd_"):
            for s in (1, -1):
                bone(nm + "lr"[s < 0], 1, self.hs((s * self.EYE[0], self.EYE[1], self.EYE[2])))
        for s in (1, -1):
            bone("brow_" + "lr"[s < 0], 1, self.hs((s * self.BROW[0], self.BROW[1], self.BROW[2])))
        bone("jaw", 1, self.hs(self.JAW))
        for s in (1, -1):
            bone("lip_" + "lr"[s < 0], 1, self.hs((s * self.CORNER[0], self.CORNER[1], self.CORNER[2])))
        for s in (1, -1):
            t = "lr"[s < 0]
            for nm, y in (("idx", self.IDX_Y), ("fng", self.FNG_Y)):
                a = bone(nm + "1_" + t, hands[t], self.hw(s, (0.002, y, self.KNUCKLE)))
                bone(nm + "2_" + t, a, self.hw(s, (0.0, y, self.JOINT2)))
            bone("thumb_" + t, hands[t], self.hw(s, self.THUMB))
        for s in (1, -1):
            t = "lr"[s < 0]
            ia = ix["fore_" + t]
            bone("wrist_" + t, ia, B[hands[t]]["pivot"], 1, ia, hands[t])
        # skeleton v2: the back in four above the pelvis (body), the collarbones, the feet. A game
        # that does not drive these hangs each from its parent, so a file with them moves exactly
        # as one without
        back = [0]
        for name, _, (y, z), _ in self.SPINE:
            back.append(bone(name, back[-1], (0, y, z)))
        ch = back[-1]
        clav = {}
        for s in (1, -1):
            clav["lr"[s < 0]] = bone("clav_" + "lr"[s < 0], ch, (s * self.CLAV[0], self.CLAV[1], self.CLAV[2]))
        foot, toe = {}, {}
        for s in (1, -1):
            t = "lr"[s < 0]
            foot[t] = bone("foot_" + t, ix["shin_" + t], (s * self.HIP_X, self.ANKLE[0], self.ANKLE[1]))
        for s in (1, -1):
            t = "lr"[s < 0]
            toe[t] = bone("toe_" + t, foot[t], (s * self.HIP_X, self.BALL[0], self.BALL[1]))
        for k, (_, helper, _, _) in enumerate(self.SPINE):
            bone(helper, back[k], B[back[k + 1]]["pivot"], 1, back[k], back[k + 1])
        for t in "lr":
            bone("ankle_" + t, ix["shin_" + t], B[foot[t]]["pivot"], 1, ix["shin_" + t], foot[t])
        for t in "lr":
            bone("ball_" + t, foot[t], B[toe[t]]["pivot"], 1, foot[t], toe[t])
        # the neck now turns halfway from the top of the back, a shoulder from its collarbone
        at = {b["name"]: i for i, b in enumerate(B)}
        # skeleton v3: the middle of each lip, the upper on the head and the lower riding the jaw,
        # and the tongue on the jaw (core/src/face.rs: they close, press, round and tuck the lips)
        bone("lip_u", 1, self.hs(self.LIP_U))
        bone("lip_d", at["jaw"], self.hs(self.LIP_D))
        bone("tongue", at["jaw"], self.hs(self.TONGUE))
        B[at["neck"]]["a"] = ch
        for t in "lr":
            B[at["shoulder_" + t]]["a"] = clav[t]
        self.bones = B
        self.ix = {b["name"]: i for i, b in enumerate(B)}
        return self

    def _trunk(self, W, co, w):
        """Adds the trunk's share `w` (n,) of each vertex, shared out by where the vertex is: up
        the back from the pelvis (`body`) through each piece of `SPINE` in turn (through its
        helper: `waist`, `mid`, `back`, `upback`), and over the top of each shoulder to its
        collarbone. Every piece that touches the trunk goes through here, so cloth worn in layers
        moves as one."""
        I = self.ix
        x, z = co[:, 0], co[:, 2]
        below, rest = "body", w
        for name, helper, (_, pz), band in self.SPINE:
            a, h, b = _chain(_ss((z - (pz - band)) / (2.0 * band)))
            W[:, I[below]] += rest * a
            W[:, I[helper]] += rest * h
            below, rest = name, rest * b
        top = _ss((z - (self.CLAV[2] - 0.10)) / 0.08)
        cl, cr = _ss((x - 0.06) / 0.08) * top, _ss((-x - 0.06) / 0.08) * top
        W[:, I[below]] += rest * (1.0 - cl - cr)
        W[:, I["clav_l"]] += rest * cl
        W[:, I["clav_r"]] += rest * cr

    def _foot(self, W, co, t, w):
        """Adds the shin's share `w` of a leg's vertices on side `t`, shared out down the leg:
        the shin, through `ankle_` to the foot (everything below the ankle, and the instep in
        front of it), through `ball_` to the toe (in front of the ball of the foot)."""
        I = self.ix
        y, z = co[:, 1], co[:, 2]
        below = _ss((self.ANKLE[1] + self.ANKLE_BAND - z) / (2.0 * self.ANKLE_BAND))
        instep = _ss((self.ANKLE[0] - 0.02 - y) / 0.05) * (1.0 - _ss((z - 0.15) / 0.04))
        sh, ha, f = _chain(np.maximum(below, instep))
        fo, hb, to = _chain(_ss((self.BALL[0] + self.BALL_BAND - y) / (2.0 * self.BALL_BAND)))
        W[:, I["shin_" + t]] += w * sh
        W[:, I["ankle_" + t]] += w * ha
        W[:, I["foot_" + t]] += w * f * fo
        W[:, I["ball_" + t]] += w * f * hb
        W[:, I["toe_" + t]] += w * f * to

    def weights(self, co, part, rigid=False, each=False):
        """(n, bones) weights for the vertices `co` (n, 3) of a piece built for `part`."""
        I = self.ix
        n = len(co)
        W = np.zeros((n, len(self.bones)))
        limb = part.split("_")[0]
        if rigid or part in self.RIGID:
            if part == "body" and n:
                # on the trunk: all on whichever of its bones (not a helper) has most of the
                # piece's middle
                c = np.zeros((1, len(self.bones)))
                self._trunk(c, ((co.max(axis=0) + co.min(axis=0)) / 2.0)[None, :], np.ones(1))
                c[0, [i for i, b in enumerate(self.bones) if b["kind"] != 0]] = 0.0
                W[:, int(np.argmax(c[0]))] = 1.0
                return W
            # (a finger's part names the finger, not a bone: a ring goes on its first joint. It
            # fell through to bone 0, the trunk, and stayed by the hip while the hand swung)
            bone = limb + "1_" + part[-1] if limb in ("idx", "fng") else "head" if part == "face" else part
            W[:, I.get(bone, 0)] = 1.0
            return W
        if not each and limb not in self.FLEX and n and float(np.linalg.norm(co.max(axis=0) - co.min(axis=0))) < self.small:
            return np.repeat(self.weights(((co.max(axis=0) + co.min(axis=0)) / 2.0)[None, :], part, each=True), n, axis=0)
        x, y, z = co[:, 0], co[:, 1], co[:, 2]
        if part in ("head", "face"):
            rho = np.hypot(x, y - 0.013)
            s = np.maximum(_ss((z - 1.47) / 0.10), _ss((z - 1.530) / 0.012) * _ss((rho - self.neck_r) / 0.02))
            a, W[:, I["neck"]], W[:, I["head"]] = _chain(s)
            self._trunk(W, co, a)
            if part == "face":
                # in life-size head coordinates
                S = self.head_s
                fx, fy, fz = x / S, self.NECK[1] + (y - self.NECK[1]) / S, self.NECK[2] + (z - self.NECK[2]) / S
                head = W[:, I["head"]].copy()
                # the jaw: everything in front of the ears below the line of the mouth. Across the
                # mouth itself the change is a step (the lips part there); beyond its corners it
                # widens into a blend over the cheek
                front = _ss((-0.012 - fy) / 0.035)
                d = np.maximum(np.abs(fx) - (self.CORNER[0] - 0.002), 0.0)
                band = 0.0006 + 0.9 * d
                jw = _ss(0.5 + (self.MOUTH_Z - fz) / (2.0 * band)) * front
                lips = [0.85 * np.exp(-((fx - sd * self.CORNER[0]) ** 2 + 0.5 * (fy - self.CORNER[1]) ** 2 + (fz - self.CORNER[2]) ** 2) / 0.010 ** 2) for sd in (1, -1)]
                brows = [0.9 * np.exp(-((fx - sd * self.BROW[0]) / 0.024) ** 2 - ((fz - self.BROW[2]) / 0.0105) ** 2) * _ss((-0.045 - fy) / 0.02) for sd in (1, -1)]
                # the middle of each lip (flat across, giving way to the corners), from the parting
                # to the nose above and to the dip over the chin below, and from the front back to
                # the start of the mouth's inside
                mid = np.exp(-(fx / 0.019) ** 4) * _ss((-0.078 - fy) / 0.010)
                up = mid * (1.0 - _ss((fz - self.MOUTH_Z - 0.003) / 0.009))
                dn = mid * (1.0 - _ss((self.MOUTH_Z - 0.003 - fz) / 0.010))
                rest = head * (1.0 - lips[0] - lips[1])
                W[:, I["lip_l"]], W[:, I["lip_r"]] = head * lips[0], head * lips[1]
                W[:, I["jaw"]] = rest * jw * (1.0 - dn)
                W[:, I["lip_d"]] = rest * jw * dn
                rest = rest * (1.0 - jw)
                W[:, I["lip_u"]] = rest * up
                rest = rest * (1.0 - up)
                W[:, I["brow_l"]], W[:, I["brow_r"]] = rest * brows[0], rest * brows[1]
                W[:, I["head"]] = rest * (1.0 - brows[0] - brows[1])
        elif limb in ("lidu", "lidd"):
            # an eyelid: by how far round the eye from its edge
            c = np.array(self.bones[I[part]]["pivot"])
            v = co - c
            lat = np.arctan2(v[:, 2], np.hypot(v[:, 0], v[:, 1]))
            w = 1.0 - _ss((lat - 0.30) / 0.85) if limb == "lidu" else 1.0 - _ss((-0.38 - lat) / 0.65)
            W[:, I[part]], W[:, I["head"]] = w, 1.0 - w
        elif limb in ("thigh", "shin"):
            t = part[-1]
            a, h, b = _chain(_ss((self.HIP_Z + self.hip[0] - z) / self.hip[1]))
            # the band is wide over the kneecap (a round knee) and narrow behind it (a crease)
            hk = self.knee - 0.025 * np.clip(y / 0.05, -1.0, 1.0)
            a2, h2, b2 = _chain(_ss((self.KNEE_Z + hk - z) / (2.0 * hk)))
            W[:, I["hip_" + t]], W[:, I["thigh_" + t]], W[:, I["knee_" + t]] = h, b * a2, b * h2
            self._trunk(W, co, a)
            self._foot(W, co, t, b * b2)
        elif limb in ("upper", "fore"):
            t = part[-1]
            a, h, b = _chain(_ss((self.SH_Z + self.shoulder[0] - z) / self.shoulder[1]))
            # the elbow folds forwards: wide behind (the point of the elbow), narrow in front
            he = self.elbow + 0.02 * np.clip(y / 0.04, -1.0, 1.0)
            a2, h2, b2 = _chain(_ss((self.ELBOW_Z + he - z) / (2.0 * he)))
            # towards the cuff the forearm follows the wrist helper (half the hand's turn)
            sw = _ss((self.WRIST_Z + 0.10 - z) / 0.10)
            W[:, I["shoulder_" + t]], W[:, I["upper_" + t]], W[:, I["elbow_" + t]], W[:, I["fore_" + t]], W[:, I["wrist_" + t]] = h, b * a2, b * h2, b * b2 * (1.0 - sw), b * b2 * sw
            self._trunk(W, co, a)
        elif limb == "hand":
            t = part[-1]
            hnd = _ss((self.WRIST_Z + 0.005 - z) / 0.045)
            W[:, I["wrist_" + t]], W[:, I["hand_" + t]] = 1.0 - hnd, hnd
        elif limb in ("idx", "fng"):
            t = part[-1]
            H = self.hand_s
            zk, z2 = self.WRIST_Z + self.KNUCKLE * H, self.WRIST_Z + self.JOINT2 * H
            a, b = _ss((zk + 0.007 - z) / 0.014), _ss((z2 + 0.006 - z) / 0.012)
            W[:, I["hand_" + t]], W[:, I[limb + "1_" + t]], W[:, I[limb + "2_" + t]] = 1.0 - a, a * (1.0 - b), a * b
        elif limb == "thumb":
            t = part[-1]
            c = np.array(self.bones[I[part]]["pivot"])
            dn = np.array(self.THUMB_DIR) * np.array([1.0 if t == "l" else -1.0, 1.0, 1.0])
            dn = dn / np.linalg.norm(dn)
            a = _ss(((co - c) @ dn + 0.008) / 0.016)
            W[:, I["hand_" + t]], W[:, I[part]] = 1.0 - a, a
        else:
            a, h, b = _chain(_ss((self.HIP_Z + self.hip[0] - z) / self.hip[1]))
            wl = _ss((x + 0.03) / 0.06)
            trunk = a
            W[:, I["hip_l"]], W[:, I["hip_r"]], W[:, I["thigh_l"]], W[:, I["thigh_r"]] = h * wl, h * (1 - wl), b * wl, b * (1 - wl)
            for s, t in ((1, "l"), (-1, "r")):
                d = np.sqrt((x - s * self.SH_X) ** 2 + y ** 2 + (z - self.SH_Z) ** 2)
                st = _ss((self.SH_Z + self.shoulder[0] - z) / self.shoulder[1]) * (1.0 - _ss((d - 0.05) / 0.06))
                a, h, b = _chain(st)
                W[:, I["shoulder_" + t]] += h * trunk
                W[:, I["upper_" + t]] += b * trunk
                trunk = trunk * a
            self._trunk(W, co, trunk)
        return W


def _rx(a):
    c, s = math.cos(a), math.sin(a)
    return np.array([[1, 0, 0], [0, c, -s], [0, s, c]], dtype=np.float64)


def _ry(a):
    c, s = math.cos(a), math.sin(a)
    return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]], dtype=np.float64)


def _rz(a):
    c, s = math.cos(a), math.sin(a)
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]], dtype=np.float64)


# Poses for the preview, as the game turns the parts (game space: y up, +z ahead, +x his left; a
# part's rotation is relative to the part it hangs from): {bone: 3x3 rotation}.
SKIN_POSES = {
    "rest": {},
    "walk": {"thigh_l": _rx(-0.45), "shin_l": _rx(0.25), "thigh_r": _rx(0.40), "shin_r": _rx(0.85), "upper_l": _rx(0.45), "fore_l": _rx(-0.35), "upper_r": _rx(-0.40), "fore_r": _rx(-0.6), "head": _ry(0.5)},
    "run": {"body": _rx(0.2), "thigh_l": _rx(-1.0), "shin_l": _rx(1.3), "thigh_r": _rx(0.5), "shin_r": _rx(0.5), "upper_l": _rx(0.7), "fore_l": _rx(-1.4), "upper_r": _rx(-0.7), "fore_r": _rx(-1.2), "head": _rx(-0.2)},
    "sit": {"thigh_l": _rx(-1.36), "shin_l": _rx(1.28), "thigh_r": _rx(-1.36), "shin_r": _rx(1.28), "upper_l": _rx(-0.7), "fore_l": _rx(-0.9), "upper_r": _rx(-0.7), "fore_r": _rx(-0.9), "head": _ry(-0.8)},
    "aim": {"upper_l": _ry(-0.5) @ _rx(-1.45), "fore_l": _rx(-0.25), "upper_r": _ry(0.15) @ _rx(-1.5), "fore_r": _rx(-0.1), "head": _ry(-0.2) @ _rz(-0.1), "thigh_l": _rx(-0.15), "thigh_r": _rx(0.15)},
    # skeleton v2 at work (a file without those bones shows it at rest): the back curled forward
    # and turned along its four pieces (the head kept up), the left shoulder shrugged, the left
    # foot pushing off on its toes, the right heel down
    "flex": {"spine": _ry(0.1) @ _rx(0.12), "spine2": _ry(0.12) @ _rx(0.12), "chest": _ry(0.12) @ _rx(0.12), "chest2": _ry(0.1) @ _rx(0.2), "head": _rx(-0.35), "clav_l": _rz(0.3), "thigh_l": _rx(0.35), "shin_l": _rx(0.5), "foot_l": _rx(0.6), "toe_l": _rx(-0.7),
             "thigh_r": _rx(-0.45), "shin_r": _rx(0.1), "foot_r": _rx(-0.35)},
    "crouch": {"body": _rx(0.5), "thigh_l": _rx(-1.9), "shin_l": _rx(2.1), "thigh_r": _rx(-1.2), "shin_r": _rx(1.9), "upper_l": _rz(0.5) @ _rx(-0.4), "fore_l": _rx(-1.9), "upper_r": _rz(-0.9), "fore_r": _rx(-0.5), "head": _rx(-0.45)},
}
# The face and the hands (bones the first skinned files do not have: a pose that names one is
# simply not applied to such a file). A value may be (rotation, move in metres) for the bones
# that slide: brows and the corners of the mouth.
def _hand(side, idx, fng, thumb=0.0, wrist=None):
    """Finger curls (radians at each joint) for one hand: side 1 his left."""
    t = "lr"[side < 0]
    out = {"idx1_" + t: _rz(-side * idx), "idx2_" + t: _rz(-side * idx * 1.1), "fng1_" + t: _rz(-side * fng), "fng2_" + t: _rz(-side * fng * 1.1), "thumb_" + t: _ry(-side * thumb) @ _rz(-side * thumb * 0.6)}
    if wrist is not None:
        out["hand_" + t] = wrist
    return out


FACE_POSES = {
    "rest": {},
    "blink": {"lidu_l": _rx(0.52), "lidu_r": _rx(0.52), "lidd_l": _rx(-0.10), "lidd_r": _rx(-0.10)},
    "left": {"eye_l": _ry(0.45), "eye_r": _ry(0.45), "head": _ry(0.3)},
    "down": {"eye_l": _rx(0.35), "eye_r": _rx(0.35), "lidu_l": _rx(0.28), "lidu_r": _rx(0.28)},
    "open": {"jaw": _rx(0.30), "lip_l": (_rx(0.15), (0.002, -0.006, -0.001)), "lip_r": (_rx(0.15), (-0.002, -0.006, -0.001))},
    "smile": {"lip_l": (_rz(0.25), (0.006, 0.005, -0.003)), "lip_r": (_rz(-0.25), (-0.006, 0.005, -0.003)), "lidd_l": _rx(-0.08), "lidd_r": _rx(-0.08), "jaw": _rx(0.04)},
    "frown": {"brow_l": (_rz(-0.22), (-0.002, -0.004, 0.0)), "brow_r": (_rz(0.22), (0.002, -0.004, 0.0)), "lip_l": (np.eye(3), (-0.002, -0.003, 0.0)), "lip_r": (np.eye(3), (0.002, -0.003, 0.0)), "lidu_l": _rx(0.12), "lidu_r": _rx(0.12)},
    "raise": {"brow_l": (np.eye(3), (0.0, 0.007, 0.0)), "brow_r": (np.eye(3), (0.0, 0.007, 0.0)), "lidu_l": _rx(-0.12), "lidu_r": _rx(-0.12), "jaw": _rx(0.12)},
}
HAND_POSES = {
    "rest": {"upper_l": _rx(-0.9), "fore_l": _rx(-0.9), "upper_r": _rx(-0.9), "fore_r": _rx(-0.9)},
    "fist": {"upper_l": _rx(-0.9), "fore_l": _rx(-0.9), "upper_r": _rx(-0.9), "fore_r": _rx(-0.9), **_hand(1, 1.35, 1.35, 0.7), **_hand(-1, 1.35, 1.35, 0.7)},
    "point": {"upper_l": _rx(-0.9), "fore_l": _rx(-0.9), "upper_r": _rx(-0.9), "fore_r": _rx(-0.9), **_hand(1, -0.15, 1.35, 0.7), **_hand(-1, -0.15, 1.35, 0.7)},
    "open": {"upper_l": _rx(-0.9), "fore_l": _rx(-0.9), "upper_r": _rx(-0.9), "fore_r": _rx(-0.9), **_hand(1, -0.15, -0.12, -0.3, _ry(1.3)), **_hand(-1, -0.15, -0.12, -0.3, _ry(-1.3))},
    "turn": {"upper_l": _rx(-0.9), "fore_l": _rx(-0.9), "upper_r": _rx(-0.9), "fore_r": _rx(-0.9), **_hand(1, 0.5, 0.6, 0.3, _rx(0.6)), **_hand(-1, 0.5, 0.6, 0.3, _rx(-0.6))},
}
_FK_PARENT = {"head": "body", "thigh_l": "body", "thigh_r": "body", "upper_l": "body", "upper_r": "body", "shin_l": "thigh_l", "shin_r": "thigh_r", "fore_l": "upper_l", "fore_r": "upper_r", "hand_r": "fore_r"}
# With skeleton v2 the head rides the top of the back and each arm its collarbone (the poses that do not turn
# those bones come out exactly as with `_FK_PARENT`)
_FK_PARENT_V2 = {**_FK_PARENT, "head": "chest2", "upper_l": "clav_l", "upper_r": "clav_r"}


def skin_pose(bones, pose):
    """World rotation and position (game space) of every bone's joint for a pose, helpers derived
    exactly as the game derives them: [(R 3x3, p 3)]."""
    ix = {b["name"]: i for i, b in enumerate(bones)}
    fk = _FK_PARENT_V2 if "chest2" in ix and "clav_l" in ix else _FK_PARENT
    out = [None] * len(bones)

    def solve(i):
        if out[i] is None:
            b = bones[i]
            piv = np.array(b["pivot"], dtype=np.float64)
            R = pose.get(b["name"], np.eye(3))
            R, move = (R[0], np.array(R[1], dtype=np.float64)) if isinstance(R, tuple) else (R, np.zeros(3))
            R = np.array(R, dtype=np.float64)
            # (a bone the game has no part for hangs from the parent its file names)
            par = fk.get(b["name"]) or (bones[b["parent"]]["name"] if b["name"] != "body" and b["parent"] >= 0 else None)
            if par is None:
                out[i] = (R, piv + move)
            else:
                Rp, pp = solve(ix[par])
                out[i] = (Rp @ R, pp + Rp @ (piv - np.array(bones[ix[par]]["pivot"], dtype=np.float64) + move))
        return out[i]
    for i, b in enumerate(bones):
        if b["kind"] == 0:
            solve(i)
    for i, b in enumerate(bones):
        if b["kind"] == 1:
            (Ra, _), (Rb, pb) = out[b["a"]], out[b["b"]]
            qa, qb = Matrix(Ra.tolist()).to_quaternion(), Matrix(Rb.tolist()).to_quaternion()
            if qa.dot(qb) < 0:
                qb.negate()
            qh = qa.slerp(qb, 0.5)
            Rh = np.array(qh.to_matrix(), dtype=np.float64)
            theta = 2.0 * math.acos(min(1.0, abs(qa.dot(qb))))
            out[i] = (Rh, pb + Rh @ np.array(b["bulge"], dtype=np.float64) * math.sin(theta / 2.0))
    return out


def skinned(v, bones, skin, pose):
    """Positions and normals (game space) of the exported vertices `v` (n, 8) in a pose: linear
    blend skinning, as the clients do it."""
    J, Wt = skin
    tf = skin_pose(bones, pose)
    P, N = np.zeros((len(v), 3)), np.zeros((len(v), 3))
    p0, n0 = v[:, 0:3].astype(np.float64), v[:, 3:6].astype(np.float64)
    for k in range(4):
        for i, b in enumerate(bones):
            sel = (J[:, k] == i) & (Wt[:, k] > 0)
            if not sel.any():
                continue
            R, p = tf[i]
            w = Wt[sel, k][:, None]
            P[sel] += w * ((p0[sel] - np.array(b["pivot"])) @ R.T + p)
            N[sel] += w * (n0[sel] @ R.T)
    N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)
    return P, N


def face_preview(name, res=(2400, 520), hands=True):
    """The exported model's face in each pose of FACE_POSES, close up from the front and three
    quarters (assets/out/<name>_face_{front,3q}.png), and its hands in each of HAND_POSES
    (<name>_hands_{l,r}.png), deformed as the game will deform them."""
    names = list(FACE_POSES)
    n = len(names)
    sp = 0.34
    half = (n - 1) / 2 * sp
    out = skin_preview(name, poses=[FACE_POSES[p] for p in names], spacing=sp, res=res, tag="face", lift=False, samples=24,
                       views=[("front", (0.0, -(half + 0.2) / (18.0 / 85.0), 1.66), (0, 0, 1.655), 85), ("3q", (4.2, -(half + 0.2) / (18.0 / 85.0), 1.70), (0, 0, 1.655), 85)])
    if hands:
        names = list(HAND_POSES)
        half = (len(names) - 1) / 2 * 0.8
        d = (half + 0.45) / (18.0 / 85.0)
        out += skin_preview(name, poses=[HAND_POSES[p] for p in names], spacing=0.8, res=(2400, 520), tag="hands", lift=False, samples=24,
                            views=[("l", (2.2, -d, 1.5), (0.2, -0.3, 1.02), 85), ("r", (-2.2, -d, 1.5), (-0.2, -0.3, 1.02), 85)])
    return out


def skin_preview(name, poses=("rest", "walk", "run", "sit", "aim", "crouch", "flex"), views=None, res=(2200, 900), spacing=1.05, ground=(0.22, 0.22, 0.23), samples=32, tag="skin", lift=True):
    """Renders the exported, skinned model (game/assets/<name>.hwm and its maps, read back from
    disk) in several poses side by side, deformed exactly as the game will deform it:
    assets/out/<name>_<tag>_<view>.png. `views` = [(label, camera, target, lens)]; the figures stand
    along x, `spacing` apart, in the order of `poses` (names in SKIN_POSES or pose dicts)."""
    parts, bones, skins = read_hwm(os.path.join(GAME, name + ".hwm"), skin=True)
    scene = bpy.data.scenes.new(name + "_skin")
    scene.render.engine = "CYCLES"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = False
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y, scene.render.resolution_percentage = res[0], res[1], 100
    scene.render.image_settings.file_format = "PNG"

    def load(suffix, data):
        path = os.path.join(GAME, name + suffix + ".png")
        if not os.path.exists(path):
            return None
        img = bpy.data.images.load(path, check_existing=False)
        if data:
            img.colorspace_settings.name = "Non-Color"
        return img
    mat = baked_material(name + "_skinmat", load("", False), load("_n", True), load("_r", True), cull=True)
    n = len(poses)
    for k, pose in enumerate(poses):
        pose = SKIN_POSES[pose] if isinstance(pose, str) else pose
        for (part, pv, v, t), skin in zip(parts, skins):
            if skin is None:
                continue
            P, N = skinned(v, bones, skin, pose)
            # feet on the ground whatever the legs do
            if lift:
                P[:, 1] -= P[:, 1].min()
            co = np.stack([P[:, 0] + (k - (n - 1) / 2) * spacing, -P[:, 2], P[:, 1]], axis=1)
            no = np.stack([N[:, 0], -N[:, 2], N[:, 1]], axis=1)
            me = bpy.data.meshes.new("%s_pose%d" % (name, k))
            me.from_pydata(co.tolist(), [], t.tolist())
            li = np.zeros(len(me.loops), dtype=np.int32)
            me.loops.foreach_get("vertex_index", li)
            uv = np.stack([v[:, 6], 1.0 - v[:, 7]], axis=1)
            me.uv_layers.new(name="UVMap").data.foreach_set("uv", uv[li].astype(np.float32).reshape(-1))
            for p in me.polygons:
                p.use_smooth = True
            try:
                cn = me.attributes.new("custom_normal", "FLOAT_VECTOR", "CORNER")
                cn.data.foreach_set("vector", no[li].astype(np.float32).reshape(-1))
            except Exception:
                pass
            me.materials.append(mat)
            scene.collection.objects.link(bpy.data.objects.new(me.name, me))
    gm = bpy.data.materials.new("ground")
    gm.use_nodes = True
    gm.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (ground[0], ground[1], ground[2], 1)
    g = bpy.data.meshes.new("ground")
    g.from_pydata([(-60, -60, 0), (60, -60, 0), (60, 60, 0), (-60, 60, 0)], [], [(0, 1, 2, 3)])
    g.materials.append(gm)
    scene.collection.objects.link(bpy.data.objects.new("ground", g))
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 4.0
    sun.data.angle = 0.05
    sun.rotation_euler = (math.radians(55), 0, math.radians(35))
    scene.collection.objects.link(sun)
    w = bpy.data.worlds.new("w")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (0.6, 0.72, 0.95, 1)
    w.node_tree.nodes["Background"].inputs["Strength"].default_value = 1.1
    scene.world = w
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    scene.collection.objects.link(cam)
    scene.camera = cam
    half = (n - 1) / 2 * spacing
    dist = (half + 0.75) / (18.0 / 85.0)
    views = views or [("front", (0.0, -dist, 1.0), (0, 0, 0.88), 85), ("3q", (dist * 0.62, -dist * 0.78, 1.5), (0, 0, 0.85), 85), ("back", (-dist * 0.5, dist * 0.86, 1.3), (0, 0, 0.85), 85), ("side", (-dist, -0.4, 1.0), (0, 0, 0.85), 85)]
    out = []
    for label, pos, target, lens in views:
        cam.location = pos
        cam.rotation_euler = (Vector(target) - Vector(pos)).to_track_quat("-Z", "Y").to_euler()
        cam.data.lens = lens
        scene.render.filepath = os.path.join(OUT, "%s_%s_%s.png" % (name, tag, label))
        bpy.ops.render.render(write_still=True, scene=scene.name)
        out.append(scene.render.filepath)
    bpy.data.scenes.remove(scene)
    return out
