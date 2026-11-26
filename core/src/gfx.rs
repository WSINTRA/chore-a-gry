//! The description of what must be drawn: a small retained scene of nodes (a transform, a
//! visibility flag, a parent and some meshes with materials) that the simulation's renderer
//! (`render.rs`, `beasts.rs`) poses every frame. It knows nothing about any engine: the client
//! (Bevy/WebGPU in `webgpu/`) mirrors it into its own scene graph by
//! draining `Scene::take_changes` once a frame.
//!
//! A node is one of three things: a pivot (a transform only), a mesh (rigid: its surfaces move
//! with its transform), or a skinned mesh (`Scene::skinned`): surfaces whose vertices each follow
//! up to four bones. The bones are ordinary nodes of the scene, usually pivots, so whatever poses
//! them poses the skin and nothing is copied per frame: a vertex goes to the sum over its bones
//! of weight x (the bone node's world transform x a move by minus the bone's bind pivot) x its
//! rest position. The skinned node's own transform does NOT move the vertices; clients use it
//! only to place the mesh's rest-pose bounds for culling, so keep it where the body is.
use crate::meshgen::MeshData;
use crate::math::V3;
use nalgebra::UnitQuaternion;
use std::sync::Arc;

/// Mesh data shared between nodes. Clients cache their GPU mesh by `MeshData::id` and drop it
/// when the last `Arc` has gone.
pub type Mesh = Arc<MeshData>;

/// Which material a surface is drawn with. Clients decide what each looks like.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mat {
    /// Palette colour (see `meshgen::pal_uv`), matt.
    Solid,
    /// Palette colour with a polished finish: car paint, glass.
    Gloss,
    /// Palette colour that emits light whatever the hour: police lights, pickups, tracers, fire.
    Glow,
    /// Palette colour that emits light and comes up at dusk: street lamps.
    Lamp,
    /// One of the textures in `tex.rs` (`tex::T_*`).
    Tex(usize),
    /// A texture multiplied by a colour (0xRRGGBB): the paintwork of a Blender-built car, which
    /// is baked in neutral grey, or a wheelie bin. A client makes one material per pair in use.
    Tint(usize, u32),
    /// Window glass that carries a texture of what is behind it. A client that can blend draws it
    /// see-through; one that cannot draws it as `Tex`.
    Glass(usize),
    /// A texture burnt out: wrecks. A client draws its burnt finish (`tex::T_BURNT`) on the
    /// texture's unwrap, keeping the texture's relief.
    Burnt(usize),
    /// A horse's coat (one of `tex::HORSE_COATS`) with white laid over it where the markings
    /// mask, `horse_mk.png` (carried in the red of the horse's roughness map, `horse_r.png`), is
    /// under the level, in 255ths: a blaze on the head, socks on a leg (`coats::Marks::level`;
    /// assets/MAPS.md, "Markings"). A client makes one material per pair in use.
    Marked(usize, u8),
    /// Palette colour that emits light only after dark: headlamps and tail lamps. The core shows
    /// these nodes only when the lamps are on.
    CarLamp,
    /// A soft column of light (job destinations): additive, unlit, drawn from both sides, with
    /// v running 0 at the foot to 1 at the top where it has faded out. A client that cannot
    /// blend does not draw it.
    Beam,
    /// Open water, flat and facing up, uv the texture `tex::T_WATER` (its ripples) in world
    /// metres: a client gives each kind its own colour and finish, and one that can see through
    /// it shows the bed in the shallows.
    Water(WaterKind),
}

/// Which water a surface is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WaterKind {
    /// a beck or a gill: peat-stained, brown-black
    Beck,
    /// the harbour basin: murky grey-green
    Harbour,
    /// the North Sea
    Sea,
}

impl WaterKind {
    pub const ALL: [WaterKind; 3] = [WaterKind::Beck, WaterKind::Harbour, WaterKind::Sea];
}

/// The material ids, under the names the renderer has always used for them.
pub struct Mats {
    pub(crate) solid: Mat,
    pub(crate) glow: Mat,
    pub(crate) gloss: Mat,
    pub(crate) lamp: Mat,
    pub(crate) tex: Vec<Mat>,
}

impl Mats {
    pub fn new() -> Self {
        Mats { solid: Mat::Solid, glow: Mat::Glow, gloss: Mat::Gloss, lamp: Mat::Lamp, tex: (0..crate::tex::T_COUNT).map(Mat::Tex).collect() }
    }
}

impl Default for Mats {
    fn default() -> Self {
        Self::new()
    }
}

/// What a light source is, so a client can decide how to draw it (and which to drop first).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LightKind {
    /// A street lamp: throws its light downwards from the lantern.
    Lamp,
    /// Light spilling out of a lit shop front, window or sign.
    Spill,
    /// A pair of headlamps, as one beam along `dir`.
    Head,
    /// Tail lamps: a red glow on the road behind a car.
    Tail,
    /// A police roof light, mid-flash.
    Blue,
    /// A fire (a burning car), or the flash of an explosion: all round, flickering, by day as
    /// well as by night. `power` 1 is a car well alight.
    Fire,
    /// A fluorescent strip light indoors (`docks.rs`): on day and night, thrown downwards.
    Strip,
}

/// A source of light after dark. The core only says where the lamps are; a client that lights
/// its scene by the hour picks the nearest and decides how bright they are.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub kind: LightKind,
    pub pos: V3,
    /// Unit direction the light is thrown in (downwards for a street lamp, out of the wall for a
    /// shop front, forwards for headlamps).
    pub dir: V3,
    /// 0xRRGGBB
    pub color: u32,
    /// Relative strength within its kind (1 = an ordinary one).
    pub power: f32,
}

/// What a sprite is (`Sprite`), so a client knows how to shade it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum SpriteKind {
    /// A puff of smoke or steam: lit by the sky, the sun and the fires near it. `color` is its
    /// albedo (linear) and opacity.
    Smoke = 0,
    /// A sheet of flame standing along `axis` (world up, or leaning with the wind): bright and
    /// additive, animated by the client. `color.rgb` tints it, `color.a` is how fierce (0..1).
    Flame = 1,
    /// A glowing ember drifting in the hot air: a point of light, `color` its colour and strength.
    Ember = 2,
    /// A spark flying from a hit or a blast: a streak along `axis` (its velocity).
    Spark = 3,
    /// The ball of fire of an explosion: round, hot in its middle, turning to smoke as `age` goes.
    Fireball = 4,
    /// A bit of something thrown out: a small dark, matt chunk.
    Debris = 5,
    /// A drop of blood or water: matt, `color` its colour.
    Drop = 6,
    /// Soot on the ground under a burnt car: lies flat, `rot` turns it, `color.a` how black.
    Scorch = 7,
    /// Hot air over a fire: a client that can bends what is behind it, one that cannot leaves it out.
    Heat = 8,
}

/// A camera-facing quad drawn by the client (`Scene::sprites`): fire, smoke, sparks and the like,
/// listed afresh every frame by `fx.rs`. A client that cannot draw sprites never gets any (the
/// core turns the effects into plain nodes for it instead).
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub kind: SpriteKind,
    /// The middle of it, in the world.
    pub pos: V3,
    /// Half its length along a direction in the world (a flame's height, a spark's streak). Zero:
    /// it faces the camera square on and is `size` across in every direction.
    pub axis: V3,
    /// Half its width, metres.
    pub size: f32,
    /// Turned this far about the line of sight (radians).
    pub rot: f32,
    /// How far through its life it is, 0..1 (for a flame that never ends, a phase that runs on).
    pub age: f32,
    /// A random number of its own, 0..1, so that no two look alike.
    pub seed: f32,
    /// See `SpriteKind`.
    pub color: [f32; 4],
    /// Light from fires falling on it (linear rgb, in units of a flame's own brightness), and in
    /// `a` how far it is in the shade of the smoke round it (0 open .. 1 deep in a column).
    pub glow: [f32; 4],
}

pub type Surf = (Mesh, Mat);
pub(crate) type Surfs = Vec<Surf>;

/// The bones of a skinned mesh node, in the order the mesh's `Influence::bone` indices count them.
#[derive(Clone, Debug)]
pub struct Skin {
    /// The nodes whose world transforms are the joint matrices.
    pub bones: Vec<H>,
    /// Each bone's bind pivot in the mesh's rest space: its inverse bind matrix is a move by
    /// minus this.
    pub bind: Vec<V3>,
}

/// Handle of a node in a `Scene`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct H(pub u32);

pub struct Node {
    pub pos: V3,
    pub rot: UnitQuaternion<f32>,
    pub scale: V3,
    /// An invisible node hides everything linked under it.
    pub visible: bool,
    pub parent: Option<H>,
    pub surfs: Surfs,
    pub shadows: bool,
    /// Draw only while the camera is between these distances (metres) from the middle of the
    /// node's geometry: levels of detail. Only set for a client that asked for them
    /// (`Render::lod`); one that did not draws everything it is given.
    pub range: Option<(f32, f32)>,
    /// Set on a skinned mesh node: the bones its `surfs` (meshes with `MeshData::w`) follow.
    pub skin: Option<Skin>,
    /// Set on a node that is a bone of a skinned mesh: its bind pivot, the place in the mesh's
    /// rest space that it turns about (the same number as in `Skin::bind`). A client that must
    /// know a bone when it makes the node reads it here.
    pub bind: Option<V3>,
    children: Vec<H>,
    live: bool,
    dirty: bool,
}

impl Node {
    pub fn set_position(&mut self, p: V3) -> &mut Self {
        self.pos = p;
        self
    }
    pub fn set_rotation(&mut self, q: UnitQuaternion<f32>) -> &mut Self {
        self.rot = q;
        self
    }
    pub fn set_scale(&mut self, s: V3) -> &mut Self {
        self.scale = s;
        self
    }
    pub fn set_visibility(&mut self, v: bool) -> &mut Self {
        self.visible = v;
        self
    }
    pub fn is_live(&self) -> bool {
        self.live
    }
}

/// What changed in a scene since the last drain, in the order a client should apply it.
#[derive(Default)]
pub struct Changes {
    /// Nodes that no longer exist, children before their parents.
    pub removed: Vec<H>,
    /// New nodes (check `Scene::get(h)`: one made and removed in the same frame is `None`).
    pub created: Vec<H>,
    /// Nodes whose parent changed after they were created.
    pub relinked: Vec<H>,
    /// Nodes whose transform or visibility may have changed.
    pub dirty: Vec<H>,
}

/// What a client draws, declared when it makes the game (`App::new`), so that the core hands it
/// only what it will use and the rest is a choice it made, not something it silently ignores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps {
    /// The client has no sky of its own: the core paints one (texture `T_SKY`) on a dome that
    /// follows the camera.
    pub sky_dome: bool,
    /// It draws a node only between the distances of `Node::range` (levels of detail): the
    /// trees come three times over, near, middle and far. Without it a cell's trees are its
    /// middle form, drawn at every distance.
    pub lod: bool,
    /// It lights the world by the hour (`App::hour`): the lamps of the far stand-ins and the
    /// vehicles' head and tail lamps come on after dark. Without it the hour still decides who
    /// is about (`crowd.rs`), and the lamps stay off.
    pub time_of_day: bool,
    /// It draws `Scene::sprites` (fire, smoke, sparks, soot) itself. Without it `fx.rs` poses
    /// them as plain spinning nodes and the list stays empty.
    pub sprites: bool,
    /// It lights the scene with `Scene::lights` (street lamps, shop fronts, police roof lights,
    /// the warehouse's strips, fires). Without it the list stays empty.
    pub lights: bool,
}

impl Caps {
    /// A client that draws everything the core describes and has a sky of its own.
    pub const FULL: Caps = Caps { sky_dome: false, lod: true, time_of_day: true, sprites: true, lights: true };
}

/// Where a client puts its camera this frame (`App::camera`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub pos: V3,
    /// The point it looks at.
    pub target: V3,
    /// Vertical field of view, radians (the game's 58 degrees; a story shot's lens changes it).
    pub fov: f32,
}

#[derive(Default)]
pub struct Scene {
    nodes: Vec<Node>,
    free: Vec<u32>,
    /// slots freed since the last drain: not reused until the client has seen the removal
    freed: Vec<u32>,
    ch: Changes,
    /// The light sources near the camera this frame (`render.rs` rebuilds the list every frame
    /// on a client that lights by the hour; empty otherwise).
    pub lights: Vec<Light>,
    /// Fire, smoke, sparks and the like this frame (`fx.rs`), for a client that draws sprites.
    pub sprites: Vec<Sprite>,
    /// How far indoors the camera is, 0 (out under the sky) .. 1 (under a roof: `docks::indoor`),
    /// for a client to take the sky's light down inside.
    pub indoor: f32,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    fn add(&mut self, surfs: Surfs, shadows: bool) -> H {
        let node = Node { pos: V3::zeros(), rot: UnitQuaternion::identity(), scale: V3::new(1.0, 1.0, 1.0), visible: true, parent: None, surfs, shadows, range: None, skin: None, bind: None, children: vec![], live: true, dirty: false };
        let h = match self.free.pop() {
            Some(i) => {
                self.nodes[i as usize] = node;
                H(i)
            }
            None => {
                self.nodes.push(node);
                H(self.nodes.len() as u32 - 1)
            }
        };
        self.ch.created.push(h);
        h
    }

    /// A node that draws meshes.
    pub fn mesh(&mut self, surfs: Surfs, shadows: bool) -> H {
        self.add(surfs, shadows)
    }

    /// A node that draws skinned meshes: every surface must carry bone influences
    /// (`MeshData::w`) that index `bones`, and `bind[i]` is the bind pivot of `bones[i]`. The
    /// bones must have been made since the last `take_changes` (make the bones, then the skin,
    /// in one go), and a node can be a bone of one skeleton only. The node's own transform does
    /// not move the vertices: see the module notes.
    pub fn skinned(&mut self, surfs: Surfs, bones: Vec<H>, bind: Vec<V3>, shadows: bool) -> H {
        assert_eq!(bones.len(), bind.len(), "one bind pivot per bone");
        debug_assert!(surfs.iter().all(|s| s.0.w.len() == s.0.v.len() && s.0.w.iter().all(|w| w.bone.iter().zip(w.weight).all(|(b, wt)| wt == 0 || (*b as usize) < bones.len()))), "a skinned surface needs influences within its bones");
        for (b, p) in bones.iter().zip(&bind) {
            debug_assert!(self.ch.created.contains(b), "a bone must be made in the same frame as its skin");
            self.nodes[b.0 as usize].bind = Some(*p);
        }
        let h = self.add(surfs, shadows);
        self.nodes[h.0 as usize].skin = Some(Skin { bones, bind });
        h
    }

    /// A node that only carries a transform for the nodes linked under it.
    pub fn pivot(&mut self) -> H {
        self.add(vec![], false)
    }

    /// The node, to change it.
    pub fn node(&mut self, h: H) -> &mut Node {
        let n = &mut self.nodes[h.0 as usize];
        debug_assert!(n.live, "dead scene node");
        if !n.dirty {
            n.dirty = true;
            self.ch.dirty.push(h);
        }
        n
    }

    /// The node, if it exists.
    pub fn get(&self, h: H) -> Option<&Node> {
        self.nodes.get(h.0 as usize).filter(|n| n.live)
    }

    pub fn link(&mut self, child: H, parent: H) {
        if let Some(old) = self.nodes[child.0 as usize].parent.replace(parent) {
            self.nodes[old.0 as usize].children.retain(|c| *c != child);
        }
        self.nodes[parent.0 as usize].children.push(child);
        self.ch.relinked.push(child);
    }

    /// Removes a node and everything linked under it.
    pub fn remove(&mut self, h: H) {
        if !self.nodes.get(h.0 as usize).is_some_and(|n| n.live) {
            return;
        }
        if let Some(p) = self.nodes[h.0 as usize].parent {
            self.nodes[p.0 as usize].children.retain(|c| *c != h);
        }
        self.remove_tree(h);
    }

    fn remove_tree(&mut self, h: H) {
        for c in std::mem::take(&mut self.nodes[h.0 as usize].children) {
            self.remove_tree(c);
        }
        let n = &mut self.nodes[h.0 as usize];
        n.live = false;
        n.surfs = vec![];
        n.skin = None;
        n.parent = None;
        self.freed.push(h.0);
        self.ch.removed.push(h);
    }

    /// Everything that changed since the last call. The client applies `removed`, then `created`
    /// (reading each node's current state), then `relinked`, then `dirty`.
    pub fn take_changes(&mut self) -> Changes {
        let ch = std::mem::take(&mut self.ch);
        for h in &ch.dirty {
            self.nodes[h.0 as usize].dirty = false;
        }
        self.free.append(&mut self.freed);
        ch
    }

    pub fn len(&self) -> usize {
        self.nodes.len() - self.free.len() - self.freed.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_reports_changes_once_and_recycles_slots_after_a_drain() {
        let mut s = Scene::new();
        let (a, b) = (s.pivot(), s.pivot());
        s.link(b, a);
        s.node(b).set_position(V3::new(1.0, 2.0, 3.0));
        s.node(b).set_visibility(false);
        let ch = s.take_changes();
        assert_eq!(ch.created, vec![a, b]);
        assert_eq!(ch.dirty, vec![b]);
        assert_eq!(ch.relinked, vec![b]);
        assert!(s.take_changes().dirty.is_empty());
        // removing the parent takes the child with it, child first; neither slot is reused yet
        s.remove(a);
        let c = s.pivot();
        assert!(c != a && c != b);
        let ch = s.take_changes();
        assert_eq!(ch.removed, vec![b, a]);
        assert!(s.get(a).is_none() && s.get(b).is_none() && s.get(c).is_some());
        let d = s.pivot();
        assert!(d == a || d == b);
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn a_skinned_node_names_its_bones_and_marks_them() {
        use crate::meshgen::{Geo, Influence, TriangleDefinition, Vertex};
        let mut g = Geo::default();
        for k in 0..3u8 {
            g.v.push(Vertex { position: V3::new(k as f32, 0.0, 0.0), tex_coord: nalgebra::Vector2::zeros(), normal: V3::y(), tangent: nalgebra::Vector4::new(1.0, 0.0, 0.0, 1.0) });
            g.w.push(Influence { bone: [k.min(1), 0, 0, 0], weight: [255, 0, 0, 0] });
        }
        g.t.push(TriangleDefinition([0, 1, 2]));
        let mesh = g.build();
        assert_eq!(mesh.w.len(), 3);
        let mut s = Scene::new();
        let root = s.pivot();
        let (a, b) = (s.pivot(), s.pivot());
        s.link(a, root);
        s.link(b, a);
        let skin = s.skinned(vec![(mesh, Mat::Solid)], vec![a, b], vec![V3::zeros(), V3::new(0.0, 1.0, 0.0)], true);
        s.link(skin, root);
        // the bones come before the skin in what a client is told, and carry their bind pivots
        let ch = s.take_changes();
        assert_eq!(ch.created, vec![root, a, b, skin]);
        assert_eq!(s.get(b).unwrap().bind, Some(V3::new(0.0, 1.0, 0.0)));
        assert!(s.get(root).unwrap().bind.is_none() && s.get(root).unwrap().skin.is_none());
        let sk = s.get(skin).unwrap().skin.as_ref().unwrap();
        assert_eq!((sk.bones.clone(), sk.bind.len()), (vec![a, b], 2));
        // removing the figure takes skin and bones together
        s.remove(root);
        assert_eq!(s.take_changes().removed.len(), 4);
        assert!(s.get(skin).is_none());
        // a recycled slot is a plain node again
        let p = s.pivot();
        assert!(s.get(p).unwrap().bind.is_none() && s.get(p).unwrap().skin.is_none());
    }

    #[test]
    fn a_node_made_and_removed_in_one_frame_is_told_of_and_absent() {
        let mut s = Scene::new();
        let keep = s.pivot();
        s.take_changes();
        let (a, b) = (s.pivot(), s.pivot());
        s.link(b, a);
        s.node(b).set_position(V3::new(0.0, 1.0, 0.0));
        s.remove(a);
        let ch = s.take_changes();
        // both are in `created` and in `removed`, and neither exists: a client skips them
        assert_eq!((ch.created.clone(), ch.removed.clone()), (vec![a, b], vec![b, a]));
        assert!(s.get(a).is_none() && s.get(b).is_none() && s.get(keep).is_some());
        let mut m = Mirror::default();
        m.live.insert(keep, Mirrored::of(s.get(keep).unwrap()));
        m.check(&s, ch);
    }

    #[test]
    fn relinking_moves_a_node_and_its_new_parent_takes_it_when_removed() {
        let mut s = Scene::new();
        let (a, b, c) = (s.pivot(), s.pivot(), s.pivot());
        s.link(c, a);
        let mut m = Mirror::default();
        let ch = s.take_changes();
        m.check(&s, ch);
        assert_eq!(m.live[&c].parent, Some(a));
        s.link(c, b);
        let ch = s.take_changes();
        assert_eq!(ch.relinked, vec![c]);
        m.check(&s, ch);
        assert_eq!(m.live[&c].parent, Some(b));
        // the old parent goes alone; the new one takes it
        s.remove(a);
        let ch = s.take_changes();
        assert_eq!(ch.removed, vec![a]);
        m.check(&s, ch);
        s.remove(b);
        let ch = s.take_changes();
        assert_eq!(ch.removed, vec![c, b]);
        m.check(&s, ch);
        assert!(m.live.is_empty() && s.is_empty());
    }

    /// What a client knows of a node: everything it was told, nothing it read since.
    #[derive(Clone, PartialEq, Debug)]
    struct Mirrored {
        parent: Option<H>,
        pos: V3,
        rot: UnitQuaternion<f32>,
        scale: V3,
        visible: bool,
        surfs: usize,
        skin: Option<Vec<H>>,
    }

    impl Mirrored {
        fn of(n: &Node) -> Self {
            // (the parent is told by `relinked`, not read when the node is made)
            Mirrored { parent: None, pos: n.pos, rot: n.rot, scale: n.scale, visible: n.visible, surfs: n.surfs.len(), skin: n.skin.as_ref().map(|s| s.bones.clone()) }
        }
    }

    /// A reference client: applies `Changes` in the documented order (removed, created,
    /// relinked, dirty), reading a node's state only when it is made or marked dirty, and checks
    /// on the way that what it is told makes sense and that it ends up holding the scene.
    #[derive(Default)]
    struct Mirror {
        live: std::collections::HashMap<H, Mirrored>,
    }

    impl Mirror {
        fn check(&mut self, s: &Scene, ch: Changes) {
            let made: std::collections::HashSet<H> = ch.created.iter().copied().collect();
            let gone: std::collections::HashSet<H> = ch.removed.iter().copied().collect();
            for h in &ch.removed {
                match self.live.remove(h) {
                    // children before their parents: nothing the client still has hangs under it
                    Some(_) => assert!(self.live.values().all(|m| m.parent != Some(*h)), "{h:?} removed before its children"),
                    None => assert!(made.contains(h), "{h:?} removed, but the client never had it"),
                }
            }
            for (k, h) in ch.created.iter().enumerate() {
                assert!(!self.live.contains_key(h), "{h:?} made again before its removal was seen: a slot reused too soon");
                let Some(n) = s.get(*h) else {
                    assert!(gone.contains(h), "{h:?} made, absent, and not removed");
                    continue;
                };
                if let Some(sk) = &n.skin {
                    for b in &sk.bones {
                        // bones before the skin, in the same frame, and alive
                        assert!(self.live.contains_key(b) && ch.created[..k].contains(b), "the bone {b:?} of {h:?} was not made before it");
                        assert!(s.get(*b).is_some_and(|n| n.bind.is_some()), "the bone {b:?} of {h:?} has no bind pivot");
                    }
                }
                self.live.insert(*h, Mirrored::of(n));
            }
            for h in &ch.relinked {
                let Some(n) = s.get(*h) else {
                    assert!(gone.contains(h), "{h:?} relinked, absent, and not removed");
                    continue;
                };
                let p = n.parent.expect("relinked to no parent");
                assert!(self.live.contains_key(&p), "{h:?} relinked under {p:?}, which the client does not have");
                self.live.get_mut(h).unwrap_or_else(|| panic!("{h:?} relinked, but the client does not have it")).parent = Some(p);
            }
            for h in &ch.dirty {
                let Some(n) = s.get(*h) else {
                    assert!(gone.contains(h), "{h:?} dirty, absent, and not removed");
                    continue;
                };
                let m = self.live.get_mut(h).unwrap_or_else(|| panic!("{h:?} dirty, but the client does not have it"));
                *m = Mirrored { parent: m.parent, ..Mirrored::of(n) };
            }
            // no dangling handles either way, and every change was told
            assert_eq!(self.live.len(), s.len(), "the client holds {} nodes, the scene {}", self.live.len(), s.len());
            for (h, m) in &self.live {
                let n = s.get(*h).unwrap_or_else(|| panic!("the client holds {h:?}, which the scene does not"));
                let now = Mirrored { parent: n.parent, ..Mirrored::of(n) };
                assert_eq!(m, &now, "{h:?} changed without being told");
                if let Some(bones) = &m.skin {
                    assert!(bones.iter().all(|b| self.live.contains_key(b)), "{h:?} outlives one of its bones");
                }
            }
        }

        /// Runs the game for `frames` frames with `keys` held, checking every frame's changes.
        fn follow(&mut self, a: &mut App, frames: usize, keys: u32) {
            for _ in 0..frames {
                a.keys = keys;
                a.frame(1.0 / 60.0);
                let ch = a.scene.take_changes();
                self.check(&a.scene, ch);
            }
        }
    }

    use crate::app::App;
    use crate::js;

    /// The scene of the real game, followed for 300 frames by the reference client: walking,
    /// a sprint, getting into a car and driving it, a fight, the police.
    #[test]
    fn a_reference_client_keeps_up_with_300_frames_of_the_game() {
        let mut a = App::new(Caps::FULL);
        a.fixed_step = true;
        let mut m = Mirror::default();
        m.follow(&mut a, 1, 0);
        assert!(m.live.len() > 500, "the town is in the first frame: {}", m.live.len());
        m.follow(&mut a, 60, js::K_W);
        m.follow(&mut a, 40, js::K_W | js::K_SHIFT);
        a.command("lineup");
        a.command("box spar brawler 2");
        m.follow(&mut a, 60, 0);
        a.command("heat 2");
        a.command("mount");
        m.follow(&mut a, 80, js::K_W);
        a.command("tp -40 -44 0");
        m.follow(&mut a, 59, js::K_D);
    }

    /// The same for the other set of capabilities, while the map moves under the client: cells
    /// dropped and made as he crosses the town, figures and fire coming and going, and then the
    /// warehouse with its guards and dogs.
    #[test]
    fn a_reference_client_keeps_up_when_the_map_moves_under_it() {
        let mut a = App::new(Caps { sky_dome: true, lod: false, time_of_day: false, sprites: false, lights: false });
        a.fixed_step = true;
        let mut m = Mirror::default();
        m.follow(&mut a, 1, 0);
        let start = a.sim.world.cells.len();
        a.command("place market");
        a.command("spawn van");
        a.command("ignite");
        m.follow(&mut a, 90, 0);
        a.command("tp -72.7 16 0");
        m.follow(&mut a, 60, js::K_W);
        a.command("stealth captive");
        m.follow(&mut a, 90, 0);
        a.command("stealth dogs");
        m.follow(&mut a, 59, 0);
        assert!(start > 0 && a.sim.world.cells.len() > 0);
    }

    /// A client gets what its capabilities ask for and nothing else: lights after dark, fire
    /// as sprites, trees by distance, the painted sky.
    #[test]
    fn a_client_gets_only_what_it_says_it_draws() {
        let none = Caps { sky_dome: true, lod: false, time_of_day: false, sprites: false, lights: false };
        let look = |caps: Caps| {
            let mut a = App::new(caps);
            a.fixed_step = true;
            a.command("time 22");
            a.command("spawn sedan");
            a.command("ignite");
            for _ in 0..240 {
                a.frame(1.0 / 60.0);
            }
            let ranged = a.scene.nodes.iter().filter(|n| n.live && n.range.is_some()).count();
            (a.scene.lights.len(), a.scene.sprites.len(), ranged)
        };
        let (lights, sprites, ranged) = look(Caps::FULL);
        assert!(lights > 0 && sprites > 0 && ranged > 0, "lights {lights}, sprites {sprites}, ranged nodes {ranged}");
        assert_eq!(look(none), (0, 0, 0));
    }
}
