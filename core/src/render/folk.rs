//! The townsfolk's things (`meshgen::folk_props`, assets/props.py `folk`): the pram and the
//! shopping trolley in their hands, the busker's guitar (played across him in the market place,
//! slung on his back when he goes) and his case open on the pavement, and his nod to somebody who
//! comes close; and the club's scarf on whoever is going to the match at Beck Lane.
use crate::footing::{self, Asker, Hint};
use super::*;

/// The townsfolk's things, made once (by part name), and the busker's case on the pavement (by
/// his id).
#[derive(Default)]
pub(super) struct FolkGfx {
    surf: HashMap<&'static str, Surfs>,
    cases: HashMap<u32, H>,
    /// A drinker's pint (`gesture::holds_pint`), by their id: its node, the gesture it was last
    /// held in and the seconds since that began.
    pub(super) pints: HashMap<u32, (H, u8, f32)>,
    /// The glass, of bitter and of lager.
    pint_surf: Vec<Surfs>,
}

/// What one of the townsfolk carries (`HumanGfx::carry`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Thing {
    /// pushed ahead, both hands on the bar
    Pram,
    /// pulled behind on its wheels, by the right hand
    Trolley,
    /// played, or slung on his back
    Guitar,
}

pub(super) struct Carry {
    pub(super) thing: Thing,
    node: H,
    /// (the guitar) its node's parent's pivot in the figure's space: the top of the back
    at: V3,
}

/// Where the pram's bar (its origin on the ground under it) and the trolley's grip are, in the
/// figure's space (feet at the origin, +z ahead), and where the wrists go to hold them.
const PRAM_AT: [f32; 3] = [0.0, 0.0, 0.42];
const PRAM_HANDS: [[f32; 3]; 2] = [[0.19, 1.05, 0.37], [-0.19, 1.05, 0.37]];
const TROLLEY_AT: [f32; 3] = [-0.23, 0.0, -0.13];
const TROLLEY_HAND: [f32; 3] = [-0.23, 0.84, -0.11];
/// How far ahead of her feet the pram's back and front wheels stand, and the trolley's behind.
const PRAM_WHEELS: [f32; 2] = [PRAM_AT[2] + 0.1, PRAM_AT[2] + 0.85];
const TROLLEY_WHEELS: f32 = TROLLEY_AT[2] - 0.6;

/// How far what is laid under a point of a figure's space (`x` across, `z` ahead of her feet)
/// stands above or below what she stands on (`footing`'s `Asker::Feet`; a kerb's height or so at most).
fn under(h: &Human, x: f32, z: f32) -> f32 {
    let (s, c) = h.heading.sin_cos();
    let feet = h.y.max(footing::at(h.x, h.z, Asker::Feet, Hint::at(h.y)).y);
    (footing::at(h.x + x * c + z * s, h.z - x * s + z * c, Asker::Feet, Hint::at(h.y)).y - feet).clamp(-0.2, 0.2)
}

/// How near he must come for the busker to give him a nod, metres, and how long before he nods
/// again, seconds.
const NOD_R: f32 = 4.0;
const NOD_AGAIN: f32 = 25.0;

/// Skelby Town's scarf, in the figure's space (feet at the origin, +z ahead): wound once round
/// the neck under the head (its pivot at 1.545 m, `assets/PEOPLE.md`), its two ends hanging down
/// the chest, knitted in red and white bars.
fn scarf_geo() -> Geo {
    const RED: u32 = 0xb0141c;
    const WHITE: u32 = 0xf0eee6;
    let mut g = Geo::default();
    let m = |x: f32, y: f32, z: f32, q: UnitQuaternion<f32>| Matrix4::new_translation(&v3(x, y, z)) * q.to_homogeneous();
    // the turn round the neck: twelve pieces, bar by bar
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        g.uv_fix = Some(meshgen::pal_uv(if k % 2 == 0 { RED } else { WHITE }));
        g.cuboid_m(&m(a.sin() * 0.082, 1.455, -0.012 + a.cos() * 0.074, UnitQuaternion::from_axis_angle(&Vector3::y_axis(), a)), v3(0.046, 0.07, 0.034), (1.0, 1.0, 1.0));
    }
    // the ends, a little apart and one longer, lying forward down the chest
    for (x, len) in [(-0.045f32, 0.34f32), (0.035, 0.27)] {
        let n = (len / 0.06).round() as usize;
        for b in 0..n {
            let t = (b as f32 + 0.5) / n as f32;
            let (y, z) = (1.44 - t * len, 0.08 + t * 0.055);
            g.uv_fix = Some(meshgen::pal_uv(if b % 2 == 0 { WHITE } else { RED }));
            g.cuboid_m(&m(x, y, z, UnitQuaternion::from_axis_angle(&Vector3::x_axis(), -0.17)), v3(0.085, len / n as f32 + 0.004, 0.018), (1.0, 1.0, 1.0));
        }
    }
    g.uv_fix = None;
    g
}

impl Render {
    /// Puts the club's scarf on a figure (`Human::scarf`), on the top of the back so that it
    /// moves with the chest.
    pub(super) fn dress_fan(&mut self, scene: &mut Scene, g: &HumanGfx) {
        let solid = self.mats.solid.clone();
        let surf = self.folk.surf.entry("scarf").or_insert_with(|| vec![(scarf_geo().build(), solid)]).clone();
        let node = mesh_node(scene, surf, true);
        let (parent, at) = g.trunk.as_ref().map_or((g.body, V3::zeros()), |t| (t.back[3], t.at_back[3]));
        scene.link(node, parent);
        scene.node(node).set_position(-at);
    }

    fn folk_part(&mut self, name: &'static str) -> Surfs {
        let tex = self.mats.tex[crate::tex::T_FOLK_PROP];
        self.folk.surf.entry(name).or_insert_with(|| meshgen::folk_props().iter().filter(|m| m.name == name).map(|m| (m.geo.clone().build(), tex)).collect()).clone()
    }

    /// Gives a new figure of one of the townsfolk what they carry (nothing for the others).
    pub(super) fn dress_folk(&mut self, scene: &mut Scene, g: &mut HumanGfx, look: Look) {
        let (thing, name) = match look.folk() {
            Some(FolkId::Mum) => (Thing::Pram, "pram"),
            Some(FolkId::Pensioner) => (Thing::Trolley, "shoptrolley"),
            Some(FolkId::Busker) => (Thing::Guitar, "guitar"),
            _ => return,
        };
        let node = mesh_node(scene, self.folk_part(name), true);
        let at = match thing {
            Thing::Guitar => {
                // on the top of the back, so it moves with his chest; built in the figure's space
                let (parent, at) = g.trunk.as_ref().map_or((g.body, V3::zeros()), |t| (t.back[3], t.at_back[3]));
                scene.link(node, parent);
                scene.node(node).set_position(-at);
                at
            }
            Thing::Pram | Thing::Trolley => {
                let p = if thing == Thing::Pram { PRAM_AT } else { TROLLEY_AT };
                scene.link(node, g.root);
                scene.node(node).set_position(v3(p[0], p[1], p[2]));
                V3::zeros()
            }
        };
        g.carry = Some(Carry { thing, node, at });
    }
}

/// The pose's part of what the townsfolk carry: hands on the pram or the trolley (shown unless
/// they are down), the guitar across him while he plays and on his back otherwise, and the
/// busker's nod (the seconds since it began go to the strum as its `t`).
pub(super) fn hold_folk(scene: &mut Scene, g: &mut HumanGfx, gait: &mut Gait, h: &Human, player: (f32, f32), dt: f32) {
    let Some((thing, node, at)) = g.carry.as_ref().map(|c| (c.thing, c.node, c.at)) else { return };
    let down = h.dead || h.rag.is_some();
    if scene.get(node).is_some_and(|n| n.visible == down) {
        scene.node(node).set_visibility(!down);
    }
    if down {
        return;
    }
    let free = gait.hands.is_none() && gait.boxing.is_none() && gait.sit == [0.0; 2];
    let p = |a: [f32; 3]| v3(a[0], a[1], a[2]);
    // walked into: the pram (or the trolley) rocks a little on its wheels about where it stands;
    // and its wheels are on what is laid under them, not where her feet are: off the kerb ahead
    // of her the pram's front wheels go down, the trolley behind her comes up it after her
    if matches!(thing, Thing::Pram | Thing::Trolley) {
        let at = if thing == Thing::Pram { PRAM_AT } else { TROLLEY_AT };
        let roll = h.give.roll() * if thing == Thing::Pram { 1.0 } else { 0.6 };
        let (back, front) = if thing == Thing::Pram { (PRAM_WHEELS[0], PRAM_WHEELS[1]) } else { (TROLLEY_WHEELS, TROLLEY_WHEELS) };
        let (yb, yf) = (under(h, at[0], back), under(h, at[0], front));
        let pitch = if front > back { -((yf - yb) / (front - back)).atan() } else { 0.0 };
        set(scene, node, v3(at[0], at[1] + yb, at[2]), rot_x(pitch) * rot_z(roll));
    }
    match thing {
        Thing::Pram if free => {
            gait.hands = Some(([p(PRAM_HANDS[0]), p(PRAM_HANDS[1])], [1.0, 1.0]));
            gait.grip = [crate::gesture::H_REINS; 2];
        }
        Thing::Trolley if free => {
            gait.hands = Some(([v3(0.2, 0.86, 0.05), p(TROLLEY_HAND)], [0.0, 1.0]));
            gait.grip[1] = crate::gesture::H_REINS;
        }
        Thing::Guitar => {
            let playing = gait.perf.gesture == crate::gesture::STRUM;
            let r = if playing { UnitQuaternion::identity() } else { rot_y(PI) };
            set(scene, node, -(r * at) + if playing { V3::zeros() } else { v3(0.0, 0.0, -0.05) }, r);
            // a nod to him as he comes up (and not again for a while)
            g.nod.0 += dt;
            g.nod.1 -= dt;
            let d = (player.0 - h.x).hypot(player.1 - h.z);
            if playing && d < NOD_R && g.nod.1 <= 0.0 {
                g.nod = (0.0, NOD_AGAIN);
            }
            if d > NOD_R + 2.0 {
                g.nod.1 = g.nod.1.min(2.0);
            }
            if playing {
                gait.perf.gesture_t = g.nod.0;
            }
        }
        _ => {}
    }
}

/// A pint glass, its foot at the origin: the beer (bitter or lager) up to a head of froth, the
/// glass a little wider at the top.
fn pint_geo(lager: bool) -> Geo {
    let mut g = Geo::default();
    g.uv_fix = Some(crate::meshgen::pal_uv(if lager { 0xd8a530 } else { 0x8a4a1a }));
    g.prism(&Matrix4::identity(), 0.032, 0.038, 0.125, 10, true);
    g.uv_fix = Some(crate::meshgen::pal_uv(0xf2ead6));
    g.prism(&Matrix4::new_translation(&v3(0.0, 0.125, 0.0)), 0.038, 0.039, 0.022, 10, true);
    g
}

impl FolkGfx {
    /// A drinker's pint in the right hand while they hold it (`gesture::holds_pint`): put where
    /// the gesture wants the hand (`gesture::pint_hold`), upright, tipped to the mouth for a
    /// drink; the seconds since the gesture began go to it as its `t` (the cheer and the groan
    /// are taken up over a moment).
    pub(super) fn hold_pint(&mut self, scene: &mut Scene, mats: &Mats, g: &HumanGfx, gait: &mut Gait, h: &Human, dt: f32) {
        let want = crate::gesture::holds_pint(h.gesture) && !h.dead && h.speed < 0.1;
        if !want {
            self.hide_pint(scene, h.id);
            return;
        }
        if self.pint_surf.is_empty() {
            self.pint_surf = [false, true].map(|l| vec![(pint_geo(l).build(), mats.solid.clone())]).to_vec();
        }
        let surf = self.pint_surf[(crate::math::hash(h.id as i32, 9, 962) % 2) as usize].clone();
        let e = self.pints.entry(h.id).or_insert_with(|| {
            let n = mesh_node(scene, surf, false);
            scene.link(n, g.root);
            (n, h.gesture, 0.0)
        });
        if e.1 != h.gesture {
            (e.1, e.2) = (h.gesture, 0.0);
        } else {
            e.2 += dt;
        }
        if gait.perf.gesture == h.gesture {
            gait.perf.gesture_t = e.2;
        }
        let (at, tip) = crate::gesture::pint_hold(h.gesture, e.2, gait.t, gait.sit[0] > 0.0);
        // (the glass in the palm: its foot a little under the hand's middle)
        set(scene, e.0, at + v3(0.0, -0.075, 0.02), rot_x(-1.1 * tip));
        if scene.get(e.0).is_some_and(|n| !n.visible) {
            scene.node(e.0).set_visibility(true);
        }
    }

    pub(super) fn hide_pint(&mut self, scene: &mut Scene, id: u32) {
        if let Some(e) = self.pints.get(&id) {
            if scene.get(e.0).is_some_and(|n| n.visible) {
                scene.node(e.0).set_visibility(false);
            }
        }
    }
}

impl Render {
    /// The busker's case, open on the pavement in front of him while he is at his place, and
    /// gone with him.
    pub(super) fn sync_cases(&mut self, scene: &mut Scene, sim: &Sim) {
        let mut seen = vec![];
        for h in sim.posing().people {
            let Some(st) = sim.crowd.stay(h.id).filter(|s| s.spot.act == crate::sim::crowd::Act::Busk) else { continue };
            seen.push(h.id);
            if !self.folk.cases.contains_key(&h.id) {
                let node = mesh_node(scene, self.folk_part("case"), true);
                let (x, z, face) = crate::sim::crowd::busk_case(&st.spot);
                set(scene, node, v3(x, footing::at(x, z, Asker::Feet, Hint::NONE).y, z), rot_y(face));
                self.folk.cases.insert(h.id, node);
            }
        }
        let gone: Vec<u32> = self.folk.cases.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(n) = self.folk.cases.remove(&k) {
                scene.remove(n);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each of the townsfolk is drawn with their own model and what they carry: the busker's
    /// guitar on the top of his back, the pram and the trolley on the figure.
    #[test]
    fn the_townsfolk_carry_their_things() {
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene);
        for (k, thing) in [(FolkId::Mum, Some(Thing::Pram)), (FolkId::Pensioner, Some(Thing::Trolley)), (FolkId::Busker, Some(Thing::Guitar)), (FolkId::Goth, None)] {
            let look = Look::Folk(k, 0x56);
            assert_eq!(crate::look::PEOPLE[look.person()].file, format!("person_{}", k.name()));
            assert!((0.85..1.1).contains(&look.size()));
            let (hs, size) = r.look_surf(look);
            let mut g = build_human(&mut scene, &hs, size);
            r.dress_folk(&mut scene, &mut g, look);
            assert_eq!(g.carry.as_ref().map(|c| c.thing), thing);
            if thing == Some(Thing::Guitar) {
                assert_eq!(scene.get(g.carry.as_ref().unwrap().node).unwrap().parent, Some(g.trunk.as_ref().unwrap().back[3]));
            }
        }
        // the room they take on the ground (`sim/carry.rs`) covers the pram and the trolley
        // where they are drawn: the pram from its bar to its front wheels, the trolley from her
        // hand to its wheels behind
        let inside = |look: Look, p: (f32, f32)| crate::sim::gear_at(look, 0.0, 0.0, 0.0).is_some_and(|c| c.gap(&crate::sim::Capsule::disc(p.0, p.1, 0.0)) <= 0.0);
        let mum = Look::Folk(FolkId::Mum, 0);
        for (x, z) in [(0.0, PRAM_AT[2] + 0.05), (0.0, PRAM_AT[2] + 0.9), (0.25, PRAM_AT[2] + 0.5), (-0.25, PRAM_AT[2] + 0.5)] {
            assert!(inside(mum, (x, z)), "the pram at {x}, {z} is outside its room");
        }
        let gran = Look::Folk(FolkId::Pensioner, 0);
        for (x, z) in [(TROLLEY_AT[0], TROLLEY_AT[2] - 0.3), (TROLLEY_AT[0], TROLLEY_AT[2] - 0.7), (TROLLEY_AT[0] + 0.18, TROLLEY_AT[2] - 0.5)] {
            assert!(inside(gran, (x, z)), "the trolley at {x}, {z} is outside its room");
        }
        // no random look is one of them
        for look in [0u32, 7, 0xffff_ffff & !crate::look::CAST_BIT, 0x2000_0000, 0xdead_beef & !crate::look::CAST_BIT] {
            assert!(Look::from_u32(look).folk().is_none());
        }
    }
}
