//! A reference client, for tests (here and in `chore_core`, with the feature `testkit`): it
//! applies a scene's `Changes` the way a client must, checking on the way that what it is told
//! makes sense and that it ends up holding the scene.
use super::{Changes, Node, Scene, H};
use crate::math::V3;
use nalgebra::UnitQuaternion;

/// What a client knows of a node: everything it was told, nothing it read since.
#[derive(Clone, PartialEq, Debug)]
pub struct Mirrored {
    pub parent: Option<H>,
    pub pos: V3,
    pub rot: UnitQuaternion<f32>,
    pub scale: V3,
    pub visible: bool,
    pub surfs: usize,
    pub skin: Option<Vec<H>>,
}

impl Mirrored {
    pub fn of(n: &Node) -> Self {
        // (the parent is told by `relinked`, not read when the node is made)
        Mirrored { parent: None, pos: n.pos, rot: n.rot, scale: n.scale, visible: n.visible, surfs: n.surfs.len(), skin: n.skin.as_ref().map(|s| s.bones.clone()) }
    }
}

/// A reference client: applies `Changes` in the documented order (removed, created,
/// relinked, dirty), reading a node's state only when it is made or marked dirty, and checks
/// on the way that what it is told makes sense and that it ends up holding the scene.
#[derive(Default)]
pub struct Mirror {
    pub live: std::collections::HashMap<H, Mirrored>,
}

impl Mirror {
    pub fn check(&mut self, s: &Scene, ch: Changes) {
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
}
