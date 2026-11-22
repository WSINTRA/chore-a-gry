//! The description of what must be drawn: a small retained scene of nodes (a transform, a
//! visibility flag, a parent and some meshes with materials) that the simulation's renderer
//! (`render.rs`, `beasts.rs`) poses every frame. It knows nothing about any engine: each client
//! (Fyrox/WebGL2 in `game/`, Bevy/WebGPU in `webgpu/`) mirrors it into its own scene graph by
//! draining `Scene::take_changes` once a frame.
use crate::meshgen::{MeshData, V3};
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
    /// A texture burnt black: wrecks.
    Burnt(usize),
    /// Palette colour that emits light only after dark: headlamps and tail lamps. The core shows
    /// these nodes only when the lamps are on.
    CarLamp,
    /// A soft column of light (job destinations): additive, unlit, drawn from both sides, with
    /// v running 0 at the foot to 1 at the top where it has faded out. A client that cannot
    /// blend does not draw it.
    Beam,
}

/// The material ids, under the names the renderer has always used for them.
pub struct Mats {
    pub solid: Mat,
    pub glow: Mat,
    pub gloss: Mat,
    pub lamp: Mat,
    pub tex: Vec<Mat>,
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

pub type Surf = (Mesh, Mat);
pub type Surfs = Vec<Surf>;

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

#[derive(Default)]
pub struct Scene {
    nodes: Vec<Node>,
    free: Vec<u32>,
    /// slots freed since the last drain: not reused until the client has seen the removal
    freed: Vec<u32>,
    ch: Changes,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    fn add(&mut self, surfs: Surfs, shadows: bool) -> H {
        let node = Node { pos: V3::zeros(), rot: UnitQuaternion::identity(), scale: V3::new(1.0, 1.0, 1.0), visible: true, parent: None, surfs, shadows, children: vec![], live: true, dirty: false };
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
}
