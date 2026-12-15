//! The people's figures: a character built from its parts and skeleton (v2: the back in four
//! pieces, the collarbones, the feet), and posed walking, running, seated, getting in and out,
//! boxing, acting a scene, and as a ragdoll. Moved out of `render.rs` as it was (AGILE.md 10.2).
use crate::footing::{self, Asker, Hint};
use super::*;

/// Hips this far under the model's hip point: the figures are longer in the body than the cabins
/// allow for, so they sit low, lean back and are drawn a little small.
pub(super) const SEAT_SINK: f32 = 0.11;

pub(super) const SEAT_SCALE: f32 = 0.9;

pub(super) const SEAT_RECLINE: f32 = 0.42;

/// Somebody sat in a car seat, in the car's own frame (x to its left, z ahead): `right` is the
/// seat's place across the car, `wheel` the steering angle when they have one to hold.
/// Sat in a vehicle at `seat` (metres right of the centre line, ahead of the middle, hips above
/// the road: `seat_local`, `passenger_local`), with his hands on the wheel or in his lap.
pub(super) fn seated_gait(seat: (f32, f32, f32), wheel: Option<f32>, frame: (V3, UnitQuaternion<f32>), t: f32) -> Gait {
    let right = seat.0;
    let mut g = Gait::on_foot(-right, 0.0, seat.1, 0.0, 0.0, 0.0);
    g.frame = Some(frame);
    g.sit = [1.0, 1.0];
    g.seat = seat.2 - SEAT_SINK;
    g.drive = 1.0;
    g.duck = -SEAT_RECLINE;
    g.shrink = SEAT_SCALE;
    g.t = t;
    g.hands = Some(match wheel {
        Some(a) => (wheel_hands(a), [1.0, 1.0]),
        // hands in the lap
        None => ([v3(0.1, HIP_Y + 0.12, 0.2), v3(-0.1, HIP_Y + 0.12, 0.2)], [1.0, 1.0]),
    });
    g
}

/// Ten to two on a car's wheel, which turns under them (`steer`): where the hands are in the
/// figure's own space at the wheel (`seated_gait`) and as he gets in and out (`board_pose`).
fn wheel_hands(steer: f32) -> [V3; 2] {
    let (c, r) = (v3(0.0, HIP_Y + 0.27, 0.43), 0.165);
    let at = |side: f32| c + v3(side * r * (steer * 1.6).cos(), -side * r * (steer * 1.6).sin() + 0.05, 0.0);
    [at(1.0), at(-1.0)]
}

pub(super) struct HumanGfx {
    pub(super) root: H,
    pub(super) body: H,
    /// [left, right]
    pub(super) leg: [H; 2],
    pub(super) shin: [H; 2],
    pub(super) arm: [H; 2],
    pub(super) fore: [H; 2],
    /// the right palm, which whatever he holds turns with
    pub(super) gun: H,
    /// the weapons he can show: which shape (`models::weapon_geo`) and its node under `gun`
    pub(super) guns: Vec<(usize, H)>,
    pub(super) head: Option<H>,
    pub(super) hand: Option<H>,
    /// When the model is one skinned mesh: the part nodes above are pivots, and bones of this.
    pub(super) skin: Option<SkinRig>,
    /// drawn this much larger or smaller than the skeleton
    pub(super) scale: f32,
    /// smoothed speed and aim blend, so poses ease instead of snapping
    pub(super) speed: f32,
    pub(super) aim: f32,
    /// smoothed head yaw and pitch relative to the chest
    pub(super) look: (f32, f32),
    /// The face and finger bones of a skinned file that has them (`face.rs`, `gesture.rs`):
    /// posed only near the camera.
    pub(super) face: Option<crate::face::Rig>,
    pub(super) fingers: [Option<crate::gesture::HandRig>; 2],
    /// Skeleton v2's trunk and feet, when the file has them (`assets/MAPS.md`).
    pub(super) trunk: Option<Trunk>,
    /// How much of `HUNCH` this one carries: 1 for the player, each townsperson their own
    /// (`Look::hunch`).
    pub(super) hunch: f32,
    /// BOXING HOOK: the man his punch is on its way to, kept from frame to frame
    /// (`fight::aim_of_him`: followed up to the punch's moment, where he was from then).
    pub(super) aimed: crate::fight::Aimed,
    /// What one of the townsfolk carries (`folk.rs`), and the busker's nod: the seconds since he
    /// last nodded, and until he may again.
    pub(super) carry: Option<super::folk::Carry>,
    pub(super) nod: (f32, f32),
    /// How far the gesture is taken up, eased (a gesture comes on and goes off, it never snaps:
    /// one asked for on the move waits until he is still, unless it `gesture::walks`); -1 before
    /// the first pose. And the last gesture asked for, and its clock: what lets go meanwhile.
    pub(super) act: f32,
    pub(super) was: (u8, f32),
    /// The tab, the lighter and its flame of the gesture `tab` (`gesture::tab`): Ladjo has them.
    pub(super) tab: Option<TabGfx>,
    /// The joints as the blending sees them (`blend.rs`), the inertial blend that takes out what
    /// jumps between frames, and the snap measure.
    pub(super) joints: Vec<blend::Joint>,
    pub(super) inertia: blend::Inertia,
    pub(super) meter: blend::SnapMeter,
    /// STEALTH: into the crouch and out of it (`Gait::sneak` is where he wants to be), eased with
    /// a settle; the legs lead, the trunk and then the arms follow.
    pub(super) crouch: blend::Tween,
    /// Sitting down and getting up (`seat_fade`): how far, and the pose sat in.
    pub(super) seated: blend::Tween,
    pub(super) seat_was: u8,
    /// A blend the posing asks for this frame whatever the joints do (`blend::Settle::force`).
    pub(super) interrupt: bool,
    /// A gun drawn (1) or put away (0): the right hand goes to the hip and back meanwhile, the
    /// gun shown from half way (`None` before the first pose: as he is).
    pub(super) draw: Option<blend::Tween>,
    /// What he was doing at the last frame, if it was plain standing, walking or running
    /// (`plain_mode`): while that holds the blending leaves him as posed (`settle_figure`).
    pub(super) plain: Option<u32>,
    /// BOXING HOOK: the fighter's hands as drawn (`guard_follow`).
    pub(super) guard: Option<GuardFollow>,
    /// Coming up onto his feet out of a ragdoll or a roll: until the blend out of it is over his
    /// soles are kept out of the ground (`feet_up`, `settle_figure`).
    pub(super) keep_up: bool,
    /// Where posing meant his hands to be this frame, and where what they hold is drawn: for
    /// the movement-quality probe (`animq.rs`) to hold the hands to. Nothing is posed from it.
    pub(super) hands_at: HandsAt,
    /// How far his head and shoulders are turned ahead of his hips into a turn, radians, and how
    /// fast that is changing (`Gait::turning`): 0 whenever he is not turning.
    pub(super) lead: (f32, f32),
    /// The notes and the cap of a trotting match's gestures (`render/held.rs`), built the first
    /// time one asks for them.
    pub(super) held: Option<super::held::HeldGfx>,
}

/// What posing meant of a figure's hands this frame (left, right), kept for the probe.
#[derive(Clone, Copy, Default)]
pub(super) struct HandsAt {
    /// Where the hand (the end of the forearm's reach) was meant to be, in the figure's own
    /// space, and how strongly, 0..1 (0: left to the gait): reins, a wheel, the bars, a door's
    /// handle, a gesture's or an action's hands, the gun at the aim.
    pub(super) goal: [(V3, f32); 2],
    /// Where the thing in the hand is drawn, in the world, when something else draws it there
    /// (the reins, from where the hands were meant to be: `Render::sync_reins`).
    pub(super) held: [Option<V3>; 2],
}

/// The hands of a fighter's guard as drawn: where (left, right, in his own space) and how much,
/// each with its rate, and the clock then (`guard_follow`).
#[derive(Clone, Copy)]
pub(super) struct GuardFollow {
    at: [V3; 2],
    w: [f32; 2],
    at_v: [V3; 2],
    w_v: [f32; 2],
    t: f32,
}

/// The things of the gesture `tab` (`models::tab_geo` and the rest): the tab in his right hand
/// (between the first two fingers) and in his lips, each with its lit end, and the lighter in his
/// left hand with its flame.
pub(super) struct TabGfx {
    pub(super) in_hand: H,
    pub(super) in_lips: H,
    pub(super) ember: [H; 2],
    pub(super) lighter: H,
    pub(super) flame: H,
    /// (`kindle`) a match between the fingers of his right hand, and its flame
    pub(super) matchstick: H,
    pub(super) match_flame: H,
}

/// Where the tab sits in his right hand (the hand's node: `hand_r`, the middle of the palm), so
/// that it is exactly where the one in his lips is (`TAB_LIPS`) when the hand is at his mouth
/// (`gesture::tab` at 1.2 s and 4.05 s): across the fingers between the first two, its filter on
/// the palm side.
const TAB_HAND: ([f32; 3], [f32; 4]) = ([0.0456, -0.0509, -0.0289], [0.3172, 0.5112, -0.1089, -0.7913]);
/// The tab in his lips, from the head's pivot (the lips' middle is 4.3 cm above it and 12 cm
/// ahead): its filter just in them, tipped a little down.
const TAB_LIPS: ([f32; 3], f32) = ([0.0, 0.043, 0.112], 0.12);
/// The lighter in his left hand's fingers (the hand's node, `hand_l`), standing up along them.
const LIGHTER_HAND: [f32; 3] = [-0.015, -0.04, 0.012];

/// A match: a pale wooden stick along +z with a red head at its far end.
const MATCH_LONG: f32 = 0.048;
fn match_geo() -> Geo {
    let mut g = Geo::default();
    g.uv_fix = Some(crate::meshgen::pal_uv(0xd9c49a));
    g.cuboid(v3(0.0, 0.0, MATCH_LONG * 0.45), v3(0.0024, 0.0024, MATCH_LONG * 0.9));
    g.uv_fix = Some(crate::meshgen::pal_uv(0x8a1c14));
    g.cuboid(v3(0.0, 0.0, MATCH_LONG * 0.95), v3(0.0036, 0.0036, MATCH_LONG * 0.12));
    g
}

/// Builds the tab's things on a skinned figure with both hands and a head; `None` otherwise.
fn tab_gfx(scene: &mut Scene, head: Option<H>, hand_r: Option<H>, hand_l: Option<H>) -> Option<TabGfx> {
    let (head, hand_r, hand_l) = (head?, hand_r?, hand_l?);
    let solid = |scene: &mut Scene, g: Geo, parent: H| {
        let h = mesh_node(scene, vec![(g.build(), Mat::Solid)], true);
        scene.link(h, parent);
        scene.node(h).set_visibility(false);
        h
    };
    let glow = |scene: &mut Scene, g: Geo, parent: H| {
        let h = mesh_node(scene, vec![(g.build(), Mat::Glow)], false);
        scene.link(h, parent);
        scene.node(h).set_visibility(false);
        h
    };
    let in_hand = solid(scene, crate::models::tab_geo(), hand_r);
    let (p, q) = TAB_HAND;
    scene.node(in_hand).set_position(v3(p[0], p[1], p[2])).set_rotation(UnitQuaternion::from_quaternion(nalgebra::Quaternion::new(q[0], q[1], q[2], q[3])));
    let in_lips = solid(scene, crate::models::tab_geo(), head);
    scene.node(in_lips).set_position(v3(TAB_LIPS.0[0], TAB_LIPS.0[1], TAB_LIPS.0[2])).set_rotation(rot_x(TAB_LIPS.1));
    let ember = [in_hand, in_lips].map(|t| {
        let e = glow(scene, crate::models::ember_geo(), t);
        scene.node(e).set_position(v3(0.0, 0.0, crate::models::TAB_LONG));
        e
    });
    let lighter = solid(scene, crate::models::lighter_geo(), hand_l);
    scene.node(lighter).set_position(v3(LIGHTER_HAND[0], LIGHTER_HAND[1], LIGHTER_HAND[2])).set_rotation(rot_z(PI));
    let flame = glow(scene, crate::models::flame_geo(), lighter);
    scene.node(flame).set_position(v3(0.0, crate::models::LIGHTER_TOP, 0.0));
    // the match: where the tab sits in his fingers, a pale stick with a red head at its end
    let matchstick = solid(scene, match_geo(), hand_r);
    scene.node(matchstick).set_position(v3(p[0], p[1], p[2])).set_rotation(UnitQuaternion::from_quaternion(nalgebra::Quaternion::new(q[0], q[1], q[2], q[3])));
    let match_flame = glow(scene, crate::models::flame_geo(), matchstick);
    scene.node(match_flame).set_position(v3(0.0, 0.0, MATCH_LONG)).set_rotation(rot_x(-0.6));
    Some(TabGfx { in_hand, in_lips, ember, lighter, flame, matchstick, match_flame })
}

/// Shows the tab's things as the gesture has them now (`None`: none of them). `t` flickers the
/// flame.
fn pose_tab(scene: &mut Scene, g: &TabGfx, tab: Option<crate::gesture::Tab>, t: f32) {
    let tab = tab.unwrap_or_default();
    let show = |scene: &mut Scene, h: H, on: bool| {
        if scene.get(h).is_some_and(|n| n.visible != on) {
            scene.node(h).set_visibility(on);
        }
    };
    show(scene, g.in_hand, tab.cig == 1);
    show(scene, g.in_lips, tab.cig == 2);
    let lit = tab.ember > 0.0;
    for (k, e) in g.ember.iter().enumerate() {
        show(scene, *e, lit && tab.cig == k as u8 + 1);
        if lit {
            let s = 0.75 + 0.45 * tab.ember;
            scene.node(*e).set_scale(v3(s, s, 1.0));
        }
    }
    show(scene, g.lighter, tab.lighter);
    show(scene, g.flame, tab.lighter && tab.flame > 0.01);
    show(scene, g.matchstick, tab.stick);
    show(scene, g.match_flame, tab.stick && tab.flame > 0.01);
    if tab.flame > 0.01 {
        let f = 0.9 + 0.08 * (t * 31.0).sin() + 0.05 * (t * 53.0 + 1.0).sin();
        let fl = if tab.stick { g.match_flame } else { g.flame };
        scene.node(fl).set_scale(v3(tab.flame.sqrt(), tab.flame * f, tab.flame.sqrt()));
    }
}

impl HumanGfx {
    pub(super) fn with_hunch(mut self, hunch: f32) -> Self {
        self.hunch = hunch;
        self
    }
}

/// The bones of skeleton v2 (`assets/hwm.py` `HumanSkeleton`): the back in four above the pelvis
/// (`body`), the collarbones, the feet and toes. Each is a pivot under its parent, as the file
/// has it (each piece of the back on the one below, a collarbone on the top of the back, a foot
/// under its shin, a toe under its foot), and the head hangs from the top of the back.
/// `pose_human` turns them; left at rest the figure is posed exactly as one without them.
pub(super) struct Trunk {
    /// lower back, middle of the back, chest, upper back (`BACK`)
    pub(super) back: [H; 4],
    pub(super) clav: [H; 2],
    pub(super) foot: [H; 2],
    pub(super) toe: [H; 2],
    /// their bind pivots, in the figure's space
    pub(super) at_back: [V3; 4],
    pub(super) at_clav: [V3; 2],
    pub(super) at_foot: [V3; 2],
    pub(super) at_toe: [V3; 2],
}

/// The pieces of the back, from the pelvis up (`Trunk::back`).
pub(super) const BACK: [&str; 4] = ["spine", "spine2", "chest", "chest2"];

/// How a stance, a lean, a twist or a tip is shared out up the back (`BACK`): each column adds
/// to one; the pelvis takes `PELVIS_LEAN` of a lean before any of this.
pub(super) const BACK_LEAN: [f32; 4] = [0.15, 0.15, 0.15, 0.15];

pub(super) const BACK_YAW: [f32; 4] = [0.2, 0.25, 0.3, 0.25];

pub(super) const BACK_TIP: [f32; 4] = [0.25, 0.25, 0.25, 0.25];

pub(super) const PELVIS_LEAN: f32 = 0.4;

/// (skeleton v2) How far each leg is turned out at the hip, toes out (radians).
pub(super) const TOE_OUT: f32 = 0.06;

/// The forward hunch the player carries: how far each piece of the back curls forward at rest
/// (radians, most of it high in the back), and how far the shoulders come round with it. Each
/// figure carries its own share of it (`HumanGfx::hunch`).
pub(super) const HUNCH: [f32; 4] = [0.0, 0.03, 0.05, 0.09];

pub(super) const HUNCH_SHOULDERS: f32 = 0.10;

/// The skinned mesh of a figure and the bones the game derives for it.
pub(super) struct SkinRig {
    /// The skinned mesh node, linked under the root. Its transform moves no vertex (`gfx.rs`);
    /// it is kept where the body is so that a client's bounds are about the figure.
    pub(super) node: H,
    pub(super) helpers: Vec<Helper>,
}

/// A bone that sits at a joint, turned halfway between the two parts that meet there, so that
/// the skin round a bent knee or elbow keeps its girth (`meshgen::Bone`, kind 1).
pub(super) struct Helper {
    pub(super) node: H,
    /// the part nodes it goes between; it sits at `b`'s joint
    pub(super) a: H,
    pub(super) b: H,
    pub(super) bulge: V3,
}

/// Shared mesh data for one model of character. A model is either rigid parts (the lists below
/// each hold a mesh) or one skinned mesh (`skin`; the part lists are then empty and the parts are
/// made as pivots).
#[derive(Clone)]
pub(super) struct HumanSurf {
    pub(super) body: Surfs,
    pub(super) thigh: [Surfs; 2],
    pub(super) shin: [Surfs; 2],
    pub(super) upper: [Surfs; 2],
    pub(super) fore: [Surfs; 2],
    /// weapon shape and its mesh
    pub(super) guns: Vec<(usize, Surf)>,
    /// head mesh and its pivot (the top of the neck) in body space
    pub(super) head: Option<(Surfs, V3)>,
    /// right hand, pivoting at the palm with the gun
    pub(super) hand: Option<Surfs>,
    /// the skinned mesh and its bones
    pub(super) skin: Option<(Surf, Arc<Vec<Bone>>)>,
}

/// Every character is a Blender-built model on the joints in `models.rs` (assets/player.py,
/// assets/people.py), so the same poses drive them all: either rigid parts whose pivots are
/// those joints, or one skinned mesh (a part with bone influences, `bones` being the file's
/// skeleton) whose bones are the same parts by name plus helpers at the joints.
pub(super) fn person_surf(models: &[Model], bones: &[Bone], tex: Mat, guns: Vec<(usize, Surf)>) -> HumanSurf {
    if let Some(m) = models.iter().find(|m| !m.geo.w.is_empty()) {
        let neck = bones.iter().find(|b| b.name == "head").map_or(v3(NECK.0, NECK.1, NECK.2), |b| b.pivot);
        let none = || [vec![], vec![]];
        return HumanSurf { body: vec![], thigh: none(), shin: none(), upper: none(), fore: none(), guns, head: Some((vec![], neck)), hand: Some(vec![]), skin: Some(((m.geo.clone().build(), tex), Arc::new(bones.to_vec()))) };
    }
    let get = |name: &str| {
        let model = models.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("a character model has no part {name}"));
        (vec![(model.geo.clone().build(), tex)], model.pivot)
    };
    let s = |name: &str| get(name).0;
    HumanSurf {
        body: s("body"),
        thigh: [s("thigh_l"), s("thigh_r")],
        shin: [s("shin_l"), s("shin_r")],
        upper: [s("upper_l"), s("upper_r")],
        fore: [s("fore_l"), s("fore_r")],
        guns,
        head: Some(get("head")),
        hand: Some(s("hand_r")),
        skin: None,
    }
}

pub(super) fn build_human(scene: &mut Scene, hs: &HumanSurf, scale: f32) -> HumanGfx {
    let root = pivot(scene);
    scene.node(root).set_scale(v3(scale, scale, scale));
    let body = mesh_node(scene, hs.body.clone(), true);
    scene.link(body, root);
    let part = |scene: &mut Scene, s: &Surfs, parent: H, pos: V3| {
        let h = mesh_node(scene, s.clone(), true);
        scene.node(h).set_position(pos);
        scene.link(h, parent);
        h
    };
    let (mut leg, mut shin, mut arm, mut fore) = ([root; 2], [root; 2], [root; 2], [root; 2]);
    for k in 0..2 {
        let sx = if k == 0 { 1.0 } else { -1.0 };
        leg[k] = part(scene, &hs.thigh[k], root, v3(sx * HIP_X, HIP_Y, 0.0));
        shin[k] = part(scene, &hs.shin[k], leg[k], v3(0.0, -KNEE, 0.0));
        arm[k] = part(scene, &hs.upper[k], root, v3(sx * SHOULDER_X, SHOULDER_Y, 0.0));
        fore[k] = part(scene, &hs.fore[k], arm[k], v3(0.0, -ELBOW, 0.0));
    }
    let gun = pivot(scene);
    scene.node(gun).set_position(v3(0.0, -HAND, 0.0));
    scene.link(gun, fore[1]);
    let guns = hs
        .guns
        .iter()
        .map(|(w, s)| {
            let h = part(scene, &vec![s.clone()], gun, v3(0.0, 0.0, 0.0));
            scene.node(h).set_visibility(false);
            (*w, h)
        })
        .collect();
    let head = hs.head.as_ref().map(|(s, p)| part(scene, s, body, *p));
    let hand = hs.hand.as_ref().map(|s| part(scene, s, fore[1], v3(0.0, -HAND, 0.0)));
    // one skinned mesh over the parts: each bone the game drives is the part node of its name,
    // each helper a pivot under the root that `pose_helpers` places after every pose
    let mut face = None;
    let mut fingers = [None, None];
    let mut trunk = None;
    let skin = hs.skin.as_ref().map(|(surf, bones)| {
        let mut nodes: Vec<H> = Vec::with_capacity(bones.len());
        for (i, b) in bones.iter().enumerate() {
            let named = match b.name.as_str() {
                _ if b.kind != 0 => None,
                "body" => Some(body),
                "head" => head,
                "thigh_l" => Some(leg[0]),
                "thigh_r" => Some(leg[1]),
                "shin_l" => Some(shin[0]),
                "shin_r" => Some(shin[1]),
                "upper_l" => Some(arm[0]),
                "upper_r" => Some(arm[1]),
                "fore_l" => Some(fore[0]),
                "fore_r" => Some(fore[1]),
                "hand_r" => hand,
                _ => None,
            };
            nodes.push(named.unwrap_or_else(|| {
                // a helper, or a bone the game has no part for: that one rides on its parent
                let (to, at) = match usize::try_from(b.parent).ok().filter(|p| *p < i && b.kind == 0) {
                    Some(p) => (nodes[p], b.pivot - bones[p].pivot),
                    None => (root, b.pivot),
                };
                let h = pivot(scene);
                scene.node(h).set_position(at);
                scene.link(h, to);
                h
            }));
        }
        let at = |i: i32| usize::try_from(i).ok().and_then(|i| nodes.get(i).copied()).unwrap_or(body);
        let helpers = bones.iter().zip(&nodes).filter(|(b, _)| b.kind != 0).map(|(b, n)| Helper { node: *n, a: at(b.a), b: at(b.b), bulge: b.bulge }).collect();
        face = crate::face::rig(scene, bones, &nodes, root.0);
        fingers = [crate::gesture::hand_rig(bones, &nodes, 0), crate::gesture::hand_rig(bones, &nodes, 1)];
        trunk = trunk_rig(scene, bones, &nodes, head);
        let node = scene.skinned(vec![surf.clone()], nodes, bones.iter().map(|b| b.pivot).collect(), true);
        scene.link(node, root);
        SkinRig { node, helpers }
    });
    // (the tab is Ladjo's, as the telephone receiver is: whoever has that has this)
    let tab = if hs.guns.iter().any(|(w, _)| *w == crate::models::RECEIVER) { tab_gfx(scene, head, hand, fingers[0].as_ref().and_then(|f| f.hand)) } else { None };
    HumanGfx {
        root, body, leg, shin, arm, fore, gun, guns, head, hand, skin, scale, speed: 0.0, aim: 0.0,
        look: (0.0, 0.0), face, fingers, trunk, hunch: 1.0, aimed: None, carry: None, nod: (99.0, 0.0), act: -1.0, was: (0, 0.0),
        tab, joints: vec![], inertia: Default::default(), meter: Default::default(), crouch: Default::default(),
        seated: Default::default(), seat_was: 0, interrupt: false, draw: None, plain: None, guard: None,
        keep_up: false, hands_at: HandsAt::default(), lead: (0.0, 0.0), held: None
    }.with_joints()
}

impl HumanGfx {
    /// Lists the figure's joints for the blending (`blend::Joint`): the root, the pelvis, the
    /// back, the legs and feet, the collarbones and arms, the hand and the head.
    fn with_joints(mut self) -> Self {
        use blend::{Joint, Mask};
        let mut j = vec![];
        let mut add = |h: H, group: Mask, name: &'static str, major: bool, on_root: bool| j.push(Joint { h, group, name, major, on_root });
        add(self.root, Mask::ROOT, "root", true, false);
        add(self.body, Mask::LOWER, "pelvis", true, true);
        const SIDE: [[&str; 6]; 2] = [["thigh_l", "shin_l", "foot_l", "toe_l", "upper_l", "fore_l"], ["thigh_r", "shin_r", "foot_r", "toe_r", "upper_r", "fore_r"]];
        for k in 0..2 {
            add(self.leg[k], Mask::LOWER, SIDE[k][0], true, true);
            add(self.shin[k], Mask::LOWER, SIDE[k][1], true, false);
            add(self.arm[k], Mask::UPPER, SIDE[k][4], true, true);
            add(self.fore[k], Mask::UPPER, SIDE[k][5], true, false);
        }
        if let Some(t) = &self.trunk {
            for (k, name) in BACK.iter().enumerate() {
                add(t.back[k], Mask::UPPER, name, true, false);
            }
            for k in 0..2 {
                add(t.foot[k], Mask::LOWER, SIDE[k][2], false, false);
                add(t.toe[k], Mask::LOWER, SIDE[k][3], false, false);
                add(t.clav[k], Mask::UPPER, ["clav_l", "clav_r"][k], false, false);
            }
        }
        add(self.gun, Mask::UPPER, "wrist_r", false, false);
        if let Some(h) = self.head {
            add(h, Mask::HEAD, "head", true, false);
        }
        self.joints = j;
        self
    }

    /// Measures this frame's pose for the snap measure (`blend::SnapMeter`).
    pub(super) fn measure(&mut self, scene: &Scene, now: f32, dt: f32, fast: blend::Mask) -> (f32, &'static str) {
        self.meter.measure(scene, &self.joints, now, dt, fast)
    }
}

/// Finds skeleton v2's bones among a skinned figure's, and hangs the head from the chest (at the
/// same place, so the bind pose is unchanged); `None` for a file without all of them.
pub(super) fn trunk_rig(scene: &mut Scene, bones: &[Bone], nodes: &[H], head: Option<H>) -> Option<Trunk> {
    let find = |n: &str| bones.iter().position(|b| b.name == n && b.kind == 0).map(|i| (nodes[i], bones[i].pivot));
    let pair = |n: &str| Some([find(&format!("{n}_l"))?, find(&format!("{n}_r"))?]);
    let back = [find(BACK[0])?, find(BACK[1])?, find(BACK[2])?, find(BACK[3])?];
    let (clav, foot, toe) = (pair("clav")?, pair("foot")?, pair("toe")?);
    if let (Some(h), Some(neck)) = (head, bones.iter().find(|b| b.name == "head")) {
        scene.link(h, back[3].0);
        scene.node(h).set_position(neck.pivot - back[3].1);
    }
    Some(Trunk {
        back: back.map(|c| c.0),
        clav: clav.map(|c| c.0),
        foot: foot.map(|c| c.0),
        toe: toe.map(|c| c.0),
        at_back: back.map(|c| c.1),
        at_clav: clav.map(|c| c.1),
        at_foot: foot.map(|c| c.1),
        at_toe: toe.map(|c| c.1),
    })
}

/// Eases skeleton v2's bones back towards rest by `w` (1: all the way), for poses written for
/// the figure without them: a move (`moves.rs`) or the ragdoll.
pub(super) fn relax_trunk(scene: &mut Scene, g: &HumanGfx, w: f32) {
    let Some(t) = &g.trunk else { return };
    let id = UnitQuaternion::identity();
    for h in t.back.into_iter().chain(t.clav).chain(t.foot).chain(t.toe) {
        let cur = scene.get(h).map_or(id, |n| n.rot);
        scene.node(h).set_rotation(blend(cur, id, w));
    }
    // and the legs back onto the hips where a trunk of one piece has them
    for (k, sx) in [(0, 1.0), (1, -1.0)] {
        let rest = v3(sx * HIP_X, HIP_Y, 0.0);
        let cur = scene.get(g.leg[k]).map_or(rest, |n| n.pos);
        scene.node(g.leg[k]).set_position(cur + (rest - cur) * w);
    }
}

/// `b` (a place and a turn in the space of `a`'s node) carried into the space `a` is given in.
pub(super) fn then(a: (V3, UnitQuaternion<f32>), b: (V3, UnitQuaternion<f32>)) -> (V3, UnitQuaternion<f32>) {
    (a.0 + a.1 * b.0, a.1 * b.1)
}

/// The angle `d` away from `c` the short way round, for a bump in a cycle.
pub(super) fn bump_at(x: f32, c: f32, w: f32) -> f32 {
    let d = (x - c + PI).rem_euclid(2.0 * PI) - PI;
    (-(d / w) * (d / w)).exp()
}

/// Where a node is and how it is turned in the space of `root`, some way above it. Nothing
/// between the two may be scaled (only a figure's root is).
pub(super) fn under_root(scene: &Scene, h: H, root: H) -> (V3, UnitQuaternion<f32>) {
    let Some(n) = scene.get(h) else { return (V3::zeros(), UnitQuaternion::identity()) };
    let (mut p, mut q, mut up) = (n.pos, n.rot, n.parent);
    while let Some(n) = up.filter(|u| *u != root).and_then(|u| scene.get(u)) {
        p = n.pos + n.rot * p;
        q = n.rot * q;
        up = n.parent;
    }
    (p, q)
}

/// Where a point on one of a figure's nodes (`local`, in that node's own frame) is in the world,
/// through the figure's root (its scale included).
pub(super) fn world_point(scene: &Scene, h: H, root: H, local: V3) -> V3 {
    let (p, q) = under_root(scene, h, root);
    let Some(r) = scene.get(root) else { return p };
    r.pos + r.rot * (r.scale.component_mul(&(p + q * local)))
}

/// Places a skinned figure's helper bones from the parts as they have just been posed: each at
/// its joint, turned exactly halfway (along the shorter arc) between the two parts that meet
/// there, and pushed out by its bulge times the sine of half the angle between them. Positions
/// are in the root's space, so the root's scale carries the bulge with the figure's size.
pub(super) fn pose_helpers(scene: &mut Scene, g: &HumanGfx) {
    let Some(rig) = &g.skin else { return };
    for h in &rig.helpers {
        let ((_, qa), (pb, qb)) = (under_root(scene, h.a, g.root), under_root(scene, h.b, g.root));
        let near = if qa.coords.dot(&qb.coords) < 0.0 { UnitQuaternion::new_unchecked(-qb.into_inner()) } else { qb };
        // halfway, the normalised sum is the spherical mean exactly
        let half = qa.nlerp(&near, 0.5);
        let bend = qa.angle_to(&qb);
        set(scene, h.node, pb + half * (h.bulge * (bend * 0.5).sin()), half);
    }
}

/// Everything `pose_human` needs to know about a character this frame.
pub(super) struct Gait {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) z: f32,
    pub(super) heading: f32,
    pub(super) phase: f32,
    /// ground speed, m/s
    pub(super) speed: f32,
    pub(super) aiming: bool,
    /// aim elevation in radians, up positive
    pub(super) elev: f32,
    pub(super) armed: bool,
    pub(super) dead: bool,
    /// where the eyes want to go: yaw relative to the heading (left positive) and pitch (up positive)
    pub(super) look: (f32, f32),
    /// clock for idle movement
    pub(super) t: f32,
    /// How far each leg (left, right) is folded into a sitting position, 0..1.
    pub(super) sit: [f32; 2],
    /// Height of the hips above `y` when fully seated.
    pub(super) seat: f32,
    /// Extra height of the whole figure (climbing a step).
    pub(super) rise: f32,
    /// Extra forward lean of the chest (ducking under a door frame).
    pub(super) duck: f32,
    /// Where the hands (left, right) should be, in the figure's own space with the feet at the
    /// origin and +z ahead, and how strongly (0..1): reins, a door handle, a rail.
    pub(super) hands: Option<([V3; 2], [f32; 2])>,
    /// Which of his weapons is in his hand (index into `HumanGfx::guns`).
    pub(super) weapon: usize,
    /// Sat in a car seat rather than on a box: legs out in front towards the pedals, 0..1.
    pub(super) drive: f32,
    /// Drawn this much smaller (a figure in a car seat), as a factor.
    pub(super) shrink: f32,
    /// When set, `x`, `y`, `z` and `heading` are in this frame (a vehicle's position and
    /// attitude) and not in the world.
    pub(super) frame: Option<(V3, UnitQuaternion<f32>)>,
    /// BOXING HOOK: a fighter's stance, punch, slip or hit (`boxing::pose`): lean, twist, crouch,
    /// feet apart, head. The hands go through `hands`.
    pub(super) boxing: Option<crate::boxing::BoxPose>,
    /// Thigh angle and knee bend when fully seated (a bench by default; a step, a bale ...).
    pub(super) sit_legs: (f32, f32),
    /// How they act (`gesture.rs`): where they look, face, speech, gesture, hand poses.
    pub(super) perf: crate::gesture::Perform,
    /// What the hands hold when nothing else says (`gesture::HANDS`): reins, a wheel, a gun.
    pub(super) grip: [u8; 2],
    /// Close enough to the camera for the face and fingers to be worth moving.
    pub(super) near: bool,
    /// STEALTH: crouched and creeping, 0..1: knees bent, hips down, the chest forward.
    pub(super) sneak: f32,
    /// BOXING HOOK: a man put down by fists (`ragdoll::fall`), tipped over as a whole about his
    /// hips: `x`, `z` are then where his hips are and `y` the ground under them.
    pub(super) floor: Option<Floor>,
    /// Each thigh turned out to its side, radians (astride a bike: `render/motos.rs`).
    pub(super) splay: f32,
    /// The joints moving fast on purpose this frame (a punch, a roll): the blending leaves them
    /// sharp (`blend::Settle::fast`).
    pub(super) fast: blend::Mask,
    /// Each leg (left, right) set outright, (thigh forward, knee bend, thigh turned
    /// out towards +x), taken over the rest by the weight given: getting on and off a bike, a
    /// foot put down off its peg (`render/motos.rs`).
    pub(super) legs: Option<([(f32, f32, f32); 2], [f32; 2])>,
    /// How fast his heading is turning to face the way he goes, radians a second, left positive
    /// (`sim::moves::Moves::turn`): his head and shoulders go ahead of his hips into the turn.
    pub(super) turning: f32,
    /// The chest leaned to his left, radians, over the hips (a scooter's rider into a turn:
    /// `render/scooters.rs`).
    pub(super) tilt: f32,
    /// The head tipped to his left, radians, on top of the chest (a bike's rider keeping his
    /// head nearer level than the bike: `render/motolife.rs`).
    pub(super) head_roll: f32,
    /// Which way each elbow points (in the figure's space, as `hands`) while `hands` has the
    /// hands; none, the usual down, out and a little back (over a bike's bars: `render/motos.rs`).
    pub(super) poles: Option<[V3; 2]>,
    /// How far each hand that `hands` has is kept within the arm's reach and off the shoulder
    /// (`render/motos.rs` `arm_eased`), 0..1: over a bike's bars.
    pub(super) arm_room: f32,
}

/// How a man on the floor is turned and how high his hips are (`floor_gait`).
#[derive(Clone, Copy)]
pub(super) struct Floor {
    /// His hips off the ground, metres, and his whole turn in the world.
    pub(super) hip: f32,
    pub(super) turn: UnitQuaternion<f32>,
    /// How far he is up on his feet or a knee (no tip of the trunk): that much of the height of
    /// his hips is left to his feet and knees as a man stood is drawn, so that he goes on into
    /// standing up without a jump.
    pub(super) upright: f32,
}

/// BOXING HOOK: a man put down by fists, as `ragdoll::fall` has him `left` seconds before he
/// may be up: going down, lying there, getting up onto a knee; going down from `from` when his
/// guard was not the boxer's (`Fall::body_from`).
pub(super) fn floor_gait(f: &crate::ragdoll::fall::Fall, left: f32, t: f32, from: Option<&crate::ragdoll::fall::Body>) -> Gait {
    let body = f.body_from(left, from);
    let (x, z) = f.hips_at(&body);
    let mut g = Gait::on_foot(x, footing::at(x, z, Asker::Feet, Hint::NONE).y, z, f.heading, 0.0, 0.0);
    g.t = t;
    let b = crate::boxing::body_pose(&body);
    g.boxing = Some(b);
    g.hands = Some((b.hands, b.w));
    g.floor = Some(Floor { hip: body.hip_height(), turn: f.turn(&body), upright: body.upright() });
    // (out of it on the floor: the eyes shut until he starts to get up)
    g.perf.shut = f.age > 0.5 && body.upright() < 0.2 && left > crate::ragdoll::fall::GET_UP * 0.7;
    g
}

impl Gait {
    /// Standing or walking on the ground.
    pub(super) fn on_foot(x: f32, y: f32, z: f32, heading: f32, phase: f32, speed: f32) -> Gait {
        Gait {
            x, y, z, heading, phase, speed, aiming: false, elev: 0.0, armed: false, dead: false, look: (0.0, 0.0),
            t: 0.0, sit: [0.0; 2], seat: 0.0, rise: 0.0, duck: 0.0, hands: None, weapon: 0, drive: 0.0, shrink: 1.0,
            frame: None, sit_legs: (1.36, 1.28), perf: Default::default(), grip: [crate::gesture::H_RELAXED; 2],
            near: false, boxing: None, sneak: 0.0, floor: None, splay: 0.0, legs: None, fast: blend::Mask::NONE,
            turning: 0.0, tilt: 0.0, head_roll: 0.0, poles: None, arm_room: 0.0
        }
    }
}

/// How somebody at a place holds themselves when they are still (`crowd.rs`, `Human::pose`):
/// sat on a bench, legs folded and hips at seat height. (Leaning has no pose of its own yet:
/// they stand with their back to the wall.)
pub(super) fn stay_pose(g: &mut Gait, fig: &mut HumanGfx, h: &crate::sim::Human, perf: crate::gesture::Perform, dt: f32) {
    g.perf = perf;
    // STORY HOOK: what a story scene's people do with their hands (`story::data::GESTURES`;
    // `gesture.rs` turns it into hands, head and shoulders in `pose_human`)
    if g.perf.gesture == 0 {
        g.perf.gesture = h.gesture;
    }
    if h.speed < 0.1 && !h.dead {
        seat_fade(g, fig, h.pose, dt);
    } else {
        g.perf.gesture = 0;
        seat_fade(g, fig, 0, dt);
    }
}

/// Sits a figure that is still in one of `gesture::POSES` (a bench, a step, a bale, a trap's seat).
pub(super) fn seat_pose(g: &mut Gait, pose: u8) {
    seat_pose_w(g, pose, 1.0);
}

/// `seat_pose` taken `w` of the way (0: stood, 1: sat).
pub(super) fn seat_pose_w(g: &mut Gait, pose: u8, w: f32) {
    if let Some((hip, legs, lean, hands)) = crate::gesture::seat(pose).filter(|_| w > 1e-3) {
        g.sit = [w, w];
        g.seat = hip;
        g.sit_legs = legs;
        g.duck += lean * w;
        // (a drinker sat at a table keeps the pint in hand, `gesture::PINT`)
        if g.hands.is_none() && !crate::gesture::holds_pint(g.perf.gesture) {
            g.hands = Some((hands, [0.75 * w, 0.75 * w]));
        }
    }
}

/// Sits a figure down into `pose` (one of `gesture::POSES`; 0 or another that is no seat: up
/// again) over about half a second rather than at once: the hips lowered and the legs folded
/// together, eased, the chest coming forward over the knees on the way down and up.
pub(super) fn seat_fade(gait: &mut Gait, g: &mut HumanGfx, pose: u8, dt: f32) {
    let sits = crate::gesture::seat(pose).is_some();
    if sits {
        g.seat_was = pose;
    }
    let down = sits && g.seated.target() < 0.5;
    let (dur, e) = if sits || down { (0.6, blend::Ease::InOut) } else { (0.5, blend::Ease::InOut) };
    let w = g.seated.go(if sits { 1.0 } else { 0.0 }, dur, 1.0, e, dt);
    if w > 1e-3 {
        seat_pose_w(gait, g.seat_was, w);
        // (the weight over the feet: forward as the hips go back and down, and as they come up)
        if g.seated.busy() {
            gait.duck += 0.28 * (g.seated.progress() * PI).sin();
        }
    }
}

/// Hands in front of the body holding a pair of reins (or a wheel), for a seated figure.
pub(super) fn rein_hands(t: f32) -> ([V3; 2], [f32; 2]) {
    let give = 0.012 * (t * 2.1).sin();
    ([v3(0.085, HIP_Y + 0.30 + give, 0.33), v3(-0.085, HIP_Y + 0.31 - give, 0.34)], [1.0, 1.0])
}

/// Rotation taking a limb's rest axes (hanging down -y, front +z) to point along `down` with its
/// front as close to `front` as possible.
pub(super) fn limb_frame(down: V3, front: V3) -> UnitQuaternion<f32> {
    let y = -down;
    let mut z = front - y * front.dot(&y);
    if z.norm() < 1e-4 {
        z = v3(0.0, 0.0, 1.0) - y * y.z;
        if z.norm() < 1e-4 {
            z = v3(0.0, 1.0, 0.0);
        }
    }
    let z = z.normalize();
    let x = y.cross(&z);
    UnitQuaternion::from_rotation_matrix(&Rotation3::from_matrix_unchecked(Matrix3::from_columns(&[x, y, z])))
}

/// Two-bone reach from shoulder `s` to `t`: returns the upper arm rotation and the forearm rotation
/// (both in the character's space). `pole` says which way the elbow should point.
pub(super) fn reach(s: V3, t: V3, l1: f32, l2: f32, pole: V3, front: V3) -> (UnitQuaternion<f32>, UnitQuaternion<f32>) {
    let d = t - s;
    let dist = d.norm().clamp(0.05, l1 + l2 - 0.002);
    let n = d.try_normalize(1e-5).unwrap_or_else(|| v3(0.0, 0.0, 1.0));
    let a = (l1 * l1 - l2 * l2 + dist * dist) / (2.0 * dist);
    let h = (l1 * l1 - a * a).max(0.0).sqrt();
    let pp = (pole - n * pole.dot(&n)).try_normalize(1e-5).unwrap_or_else(|| v3(0.0, -1.0, 0.0));
    let e = s + n * a + pp * h;
    let t = s + n * dist;
    (limb_frame((e - s).normalize(), front), limb_frame((t - e).normalize(), front))
}

/// `reach`, each bone rolled about its length by the elbow's hinge (across the plane of
/// shoulder, elbow and hand), not towards a `front`: the forearm turns only by its bend, and
/// nothing flips round as it passes through that front's line, as a punch's fist goes out from
/// the guard (the rule `punchroll`; its old snap: 90 to 127° in a frame).
pub(super) fn reach_bent(s: V3, t: V3, l1: f32, l2: f32, pole: V3) -> (UnitQuaternion<f32>, UnitQuaternion<f32>) {
    let d = t - s;
    let dist = d.norm().clamp(0.05, l1 + l2 - 0.002);
    let n = d.try_normalize(1e-5).unwrap_or_else(|| v3(0.0, 0.0, 1.0));
    let a = (l1 * l1 - l2 * l2 + dist * dist) / (2.0 * dist);
    let h = (l1 * l1 - a * a).max(0.0).sqrt();
    // (the elbow where `reach` puts it)
    let off = pole - n * pole.dot(&n);
    let pp = off.try_normalize(1e-5).unwrap_or_else(|| v3(0.0, -1.0, 0.0));
    let e = s + n * a + pp * h;
    let t = s + n * dist;
    // (the hinge: +x of a limb at rest, about which an elbow pointing back bends the forearm
    // forward; both bones lie across it. With the arm's line near the pole's the pole says
    // little of which way the elbow goes, and a straight arm (a hand pushed on the floor to get
    // up) would flip its roll with it: there the hinge is eased towards an elbow straight out to
    // its side, where nothing is put)
    let out = v3(pole.x.signum(), 0.0, 0.0);
    let ease = (1.0 - off.norm() / (HINGE_SURE * pole.norm())).max(0.0);
    let hinge = n.cross(&(off / pole.norm() + (out - n * out.dot(&n)) * ease));
    let frame = |down: V3| {
        let y = -down;
        let z = hinge.cross(&y).try_normalize(1e-5).unwrap_or_else(|| v3(0.0, 0.0, 1.0));
        UnitQuaternion::from_rotation_matrix(&Rotation3::from_matrix_unchecked(Matrix3::from_columns(&[y.cross(&z), y, z])))
    };
    (frame((e - s).normalize()), frame((t - e).normalize()))
}

/// How far off the arm's line the pole must be (the sine of the angle between them) for
/// `reach_bent`'s hinge to go by the pole alone.
const HINGE_SURE: f32 = 0.35;

/// Where a seated figure's hand targets are in the world.
pub(super) fn hand_world(g: &Gait, targets: &[V3; 2]) -> [V3; 2] {
    let q = rot_y(g.heading);
    let base = v3(g.x, g.y + g.seat - HIP_Y + g.rise, g.z);
    [base + q * targets[0], base + q * targets[1]]
}

pub(crate) fn blend(a: UnitQuaternion<f32>, b: UnitQuaternion<f32>, t: f32) -> UnitQuaternion<f32> {
    if t <= 0.001 {
        a
    } else if t >= 0.999 {
        b
    } else {
        a.try_slerp(&b, t, 1e-6).unwrap_or(b)
    }
}

/// Shapes a figure for the stage of getting into or out of a vehicle that the simulation says he
/// is at (`Sim::update_board` moves him; this is what his body does meanwhile). A car: a hand to
/// the door handle, then he ducks, folds and slides across onto the seat; a trap: hands to the
/// rail, a foot up on the step, up and round onto the box. Leaving is the same run backwards.
/// `eased` (the player at a car's door, with the rule `boardease`): on the way round to the door
/// he is left running as on his feet, so that his run is drawn as any other is; into the driver's
/// seat his hands go to the wheel as he settles and come off it as he gets up, as `seated_gait`
/// has them there.
pub(super) fn board_pose(g: &mut Gait, b: &BoardView, eased: bool) {
    if eased && b.stage == BoardStage::Approach {
        return;
    }
    let e = |x: f32| smooth(x, 0.0, 1.0);
    // 0 = stood at the door, 1 = in the seat
    let (reach, seated) = match b.stage {
        BoardStage::Approach => (0.0, 0.0),
        BoardStage::Reach => (e(b.k), 0.0),
        BoardStage::In => (1.0 - e((b.k - 0.5) / 0.5), b.k),
        BoardStage::Out => (e((b.k - 0.6) / 0.4) * 0.6, 1.0 - b.k),
        BoardStage::Clear => (0.6 * (1.0 - e(b.k)), 0.0),
    };
    g.seat = if b.trap { b.seat_y } else { b.seat_y - SEAT_SINK };
    // the hand on the vehicle's side: he faces across it, so that is the one nearer its front
    // when stood at the right-hand door
    let near = if b.side > 0.0 { 0 } else { 1 };
    let sx = if near == 0 { 1.0 } else { -1.0 };
    if b.trap {
        // up: the leading foot goes to the step, the body rises on it, then he turns and sits
        let foot_up = e(seated / 0.16);
        let step = e((seated - 0.12) / 0.26);
        let over = e((seated - 0.4) / 0.6);
        g.rise = 0.50 * step * (1.0 - over);
        let lead_leg = 0.8 * foot_up * (1.0 - step * 0.7) * (1.0 - over);
        g.sit = [over, over];
        g.sit[near] = g.sit[near].max(lead_leg);
        g.duck = 0.3 * (seated * PI).sin() + 0.06 * over;
        // both hands to the seat rail and the dash while he climbs: they stay where the trap is
        // as he comes up past them
        let w = reach.max((seated.min(0.999) * PI).sin().powf(0.6));
        let hy = HIP_Y + 0.5 - g.rise * 0.8;
        g.hands = Some(([v3(0.22, hy, 0.36), v3(-0.22, hy, 0.36)], [w, w]));
    } else {
        let fold = e((seated - 0.12) / 0.7);
        g.sit = [fold, fold];
        // he settles back into the seat as he arrives, and is drawn the size the cabin allows
        let settle = e((seated - 0.45) / 0.55);
        g.drive = settle;
        g.shrink = 1.0 + (SEAT_SCALE - 1.0) * settle;
        if eased {
            // (looking about as he does at the wheel by the time he is sat, `sync_player`)
            g.look = (g.look.0 + (g.look.0.clamp(-1.2, 1.2) - g.look.0) * settle, g.look.1 * (1.0 - settle));
        }
        // the inside leg goes in first
        g.sit[near] = e(seated / 0.6);
        // head and shoulders under the roof rail on the way through
        // (eased: taken up and let go without a snap, at the door and as he sits back)
        let duck = (seated.min(1.0) * PI).sin().powf(0.8) * if eased { e(seated / 0.25) * e((1.0 - seated) / 0.25) } else { 1.0 };
        g.duck = 0.55 * duck - SEAT_RECLINE * settle;
        let handle = v3(sx * 0.12, HIP_Y + 0.16, 0.40);
        let mut w = [0.0, 0.0];
        w[near] = reach;
        let mut at = [handle, handle];
        // (to the wheel from the handle as he settles; off it as he gets up)
        let grab = match b.stage {
            _ if !eased => 0.0,
            BoardStage::In => e((b.k - 0.55) / 0.45),
            BoardStage::Out => 1.0 - e(b.k),
            _ => 0.0,
        };
        if grab > 0.0 {
            let on = wheel_hands(0.0);
            at = on;
            at[near] = handle + (on[near] - handle) * (grab / (grab + reach));
            w = [grab, grab];
            // (held all along from the one to the other, never weaker than either)
            w[near] = reach + grab - reach * grab;
        }
        g.hands = Some((at, w));
    }
}

/// What a figure's body is doing this frame, worked out once in `pose_human` for each of its
/// parts.
#[derive(Clone, Copy)]
struct Motion {
    /// Into a walk and into a run, 0..1; the leg's swing and the knee's; the stride's phase.
    walk: f32,
    run: f32,
    amp: f32,
    knee_swing: f32,
    ph: f32,
    aim: f32,
    /// (BOXING HOOK) the knees' give and the feet apart.
    bx_crouch: f32,
    bx_stance: f32,
    /// Stood still, his breath, and the weight going from foot to foot (the trunk's roll).
    still: f32,
    breath: f32,
    roll: f32,
    /// The trunk as one piece: lean forward, twist, tipped to the side.
    lean: f32,
    twist: f32,
    side: f32,
    /// (skeleton v2) the bones are there; the stride; the weight on the left foot (> 0); the
    /// pelvis's turn, tip and sway.
    v2: bool,
    stride: f32,
    stand: f32,
    p_yaw: f32,
    p_roll: f32,
    sway: f32,
    /// (STEALTH) how far into the crouch the legs, the trunk and the arms are (`HumanGfx::crouch`):
    /// the legs lead and the rest follow; below 0 the push up out of it.
    sn_legs: f32,
    sn_trunk: f32,
    sn_arms: f32,
    /// How far the head is turned ahead of the hips into a turn (`HumanGfx::lead`); the
    /// shoulders take `LEAD_SHOULDERS` of it (in `twist`).
    lead: f32,
}

/// The head leads a turn by where the heading will be this many seconds on, at most this far
/// (radians: 25 degrees), the shoulders by this share of it; and how stiff the spring is that
/// takes it up and lets it go (there in about a third of a second).
const LEAD_AHEAD: f32 = 0.2;
const LEAD_MOST: f32 = 0.436;
const LEAD_SHOULDERS: f32 = 0.4;
const LEAD_OMEGA: f32 = 14.0;

/// The trunk as posed (`pose_trunk`): the body's frame, the chest's (that the head, the shoulders
/// and the gun hang from) and its pivot, the trunk's turn as one piece, and what turns the head.
#[derive(Clone, Copy)]
struct Torso {
    body_f: (V3, UnitQuaternion<f32>),
    chest_f: (V3, UnitQuaternion<f32>),
    chest_at: V3,
    qb: UnitQuaternion<f32>,
    head_ref: UnitQuaternion<f32>,
}

/// Poses a figure for this frame (`pose_figure`), then takes out whatever jumped since the last
/// (`settle_figure`). Posing that lays more over the figure after this (`moves::pose`) calls the
/// two itself, settling last.
pub(super) fn pose_human(scene: &mut Scene, g: &mut HumanGfx, p: &Gait, dt: f32) {
    pose_figure(scene, g, p, dt);
    settle_figure(scene, g, p, dt);
}

/// What a figure is doing, if it is plain standing, walking or running on its own feet (hands
/// free or holding something, armed or not, crouched or not; the player's jump and landing over
/// the run with it: `moves.rs` eases those itself): a number that changes when what it is doing
/// changes. `None` for anything else: in or on a vehicle or getting into or out of one, on the
/// floor, sat, fighting, a gesture or an action, a roll, and while it crouches, stands, sits,
/// gets up, draws or puts away.
fn plain_mode(g: &HumanGfx, p: &Gait) -> Option<u32> {
    let moving = g.crouch.busy() || g.seated.busy() || g.seated.value() > 1e-3 || g.draw.is_some_and(|d| d.busy());
    let acting = p.perf.gesture != 0 || g.act > 1e-3 || p.boxing.is_some() || p.fast != blend::Mask::NONE;
    // (`seat`: at a vehicle's door, getting in or out: `board_pose`)
    if p.frame.is_some() || p.floor.is_some() || p.dead || p.legs.is_some() || p.sit != [0.0; 2] || p.seat != 0.0 || moving || acting {
        return None;
    }
    Some(p.hands.is_some() as u32 | (p.armed as u32) << 1 | (p.aiming as u32) << 2 | ((p.sneak > 0.5) as u32) << 3 | (p.weapon as u32) << 8)
}

/// The inertial blend over a figure's pose as posed this frame (`blend::Inertia`), and its
/// skin's joints placed again if it moved anything. A figure that is plainly standing, walking
/// or running, as it was the frame before (`plain_mode`), starts no blend: it is drawn as posed,
/// where the simulation has it and facing as it does, however fast its gait moves a joint. With
/// the blending off (`blend::on`) nothing is done at all.
pub(super) fn settle_figure(scene: &mut Scene, g: &mut HumanGfx, p: &Gait, dt: f32) {
    if !blend::on() {
        g.inertia.reset();
        g.plain = None;
        g.keep_up = false;
        return;
    }
    let mode = plain_mode(g, p);
    let steady = mode.is_some() && mode == g.plain;
    g.plain = mode;
    let s = blend::Settle { now: p.t, dt, fast: p.fast, force: std::mem::take(&mut g.interrupt), frame: p.frame, at: v3(p.x, p.y, p.z), watch: !steady };
    g.inertia.settle(scene, &g.joints, g.root, s);
    if g.inertia.blending() {
        // (up out of a ragdoll or a roll: his feet on the ground while the rest comes up)
        if g.keep_up && p.frame.is_none() && p.floor.is_none() {
            feet_up(scene, g, p.y);
        }
        pose_helpers(scene, g);
    } else if p.fast != blend::Mask::ALL {
        // (not in the roll itself, which is drawn as posed: over once the blend out of it is)
        g.keep_up = false;
    }
}

/// BOXING HOOK: a fighter's hands follow the guard on critically damped springs rather than as
/// fast as the stance changes (squaring up, standing down, back to the guard after a punch, the
/// guard let go when the fight is over); a punch, a slip or a blow taken (`Gait::fast`) is drawn
/// as it is. Only where nothing else holds his hands.
pub(super) fn guard_follow(g: &mut HumanGfx, gait: &mut Gait, dt: f32) {
    const OMEGA: f32 = 18.0;
    if !blend::on() {
        g.guard = None;
        return;
    }
    let st = g.guard.filter(|s| gait.t > s.t && gait.t - s.t < dt * 2.5 + 1e-3);
    let want = match (gait.boxing.is_some(), gait.hands, st) {
        (true, Some(h), _) => h,
        // let go: the hands down from where they were
        (false, None, Some(s)) if s.w[0].max(s.w[1]) > 0.01 => (s.at, [0.0; 2]),
        _ => {
            g.guard = None;
            return;
        }
    };
    let mut s = st.unwrap_or(GuardFollow { at: want.0, w: [0.0; 2], at_v: [V3::zeros(); 2], w_v: [0.0; 2], t: gait.t });
    if gait.fast.has(blend::Mask::UPPER) {
        s = GuardFollow { at: want.0, w: want.1, at_v: [V3::zeros(); 2], w_v: [0.0; 2], t: gait.t };
    } else {
        for k in 0..2 {
            for a in 0..3 {
                blend::spring(&mut s.at[k][a], &mut s.at_v[k][a], want.0[k][a], OMEGA, dt);
            }
            blend::spring(&mut s.w[k], &mut s.w_v[k], want.1[k], OMEGA, dt);
            s.w[k] = s.w[k].clamp(0.0, 1.0);
        }
    }
    s.t = gait.t;
    g.guard = Some(s);
    gait.hands = Some((s.at, s.w));
}

/// The figure out of a ragdoll's pose this frame: the next frame stood blends out of it, from
/// where its body lay, its feet kept out of the ground meanwhile (`feet_up`).
pub(super) fn ragdoll_drawn(scene: &Scene, g: &mut HumanGfx, now: f32) {
    if blend::on() {
        // (`pose_ragdoll` has the body's own frame under its feet, turned as the trunk lies)
        let lying = scene.get(g.body).map_or((V3::zeros(), UnitQuaternion::identity()), |n| (n.pos, n.rot));
        g.inertia.after_ragdoll(scene, &g.joints, now, lying);
        g.keep_up = true;
    }
}

/// The soles of a figure in its root's space: for the left foot then the right, the heel, the
/// ball of the foot and the tip of the toe. With skeleton v2 the foot's own bones (the sole is
/// at y = 0 of the figure at rest, the heel 8 cm behind the leg's line and the toe's tip 19 cm
/// ahead of it, as `leg_angles` has them); without, a rigid foot on the shin.
pub(super) fn soles(scene: &Scene, g: &HumanGfx) -> [[V3; 3]; 2] {
    let at = |h: H, local: V3| {
        let (p, q) = under_root(scene, h, g.root);
        p + q * local
    };
    std::array::from_fn(|k| match &g.trunk {
        Some(t) => {
            let (af, tf) = (t.at_foot[k], t.at_toe[k]);
            [at(t.foot[k], v3(0.0, -af.y, -0.08 - af.z)), at(t.toe[k], v3(0.0, -tf.y, 0.0)), at(t.toe[k], v3(0.0, -tf.y, 0.19 - tf.z))]
        }
        None => [at(g.shin[k], v3(0.0, -FOOT, -0.08)), at(g.shin[k], v3(0.0, -FOOT, 0.12)), at(g.shin[k], v3(0.0, -FOOT, 0.19))],
    })
}

/// Lifts a figure's root until no sole of its feet is under `floor` (the height it stands at):
/// for a figure coming up onto its feet from another pose (out of a ragdoll, out of a roll),
/// whose hips are on their way up while its legs are already under it. A figure whose soles are
/// on or over the floor is not touched.
pub(super) fn feet_up(scene: &mut Scene, g: &HumanGfx, floor: f32) {
    let Some(r) = scene.get(g.root).map(|n| (n.pos, n.rot, n.scale)) else { return };
    let low = soles(scene, g).iter().flatten().map(|s| (r.0 + r.1 * r.2.component_mul(s)).y).fold(f32::MAX, f32::min);
    if low < floor {
        scene.node(g.root).set_position(r.0 + v3(0.0, floor - low, 0.0));
    }
}

/// Where the ankle is ahead of the hip for a thigh `th` forward and a knee bent `kn`, metres.
fn ankle_ahead(th: f32, kn: f32) -> f32 {
    KNEE * th.sin() + FOOT * (th - kn).sin()
}

/// How far the crouch bends the thighs forward and the knees, all the way down.
const CROUCH_THIGH: f32 = 0.75;
const CROUCH_KNEE: f32 = 1.35;

/// Poses a figure for this frame, as the gait says, before any blending.
pub(super) fn pose_figure(scene: &mut Scene, g: &mut HumanGfx, p: &Gait, dt: f32) {
    let id = UnitQuaternion::identity();
    // ease in and out of walking and aiming so poses never snap
    let k = (dt * 12.0).min(1.0);
    g.speed += (p.speed - g.speed) * k;
    g.aim += ((if p.aiming && !p.dead { 1.0 } else { 0.0 }) - g.aim) * (dt * 16.0).min(1.0);
    let sp = if p.dead { 0.0 } else { g.speed };
    let aim = g.aim;
    let walk = (sp / 1.0).min(1.0);
    let run = {
        let t = ((sp - 4.7) / 2.2).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let amp = walk * (0.28 + 0.035 * sp.min(4.2)) + run * 0.38;
    let knee_swing = walk * (0.70 + 0.08 * sp.min(4.2)) + run * 0.85;
    let ph = p.phase;
    // BOXING HOOK: a fighter's knees give (thigh forward, knee bent twice as much: the hips drop
    // straight down) and his feet are apart, the left leading
    let (bx_crouch, bx_stance) = p.boxing.map_or((0.0, 0.0), |b| ((1.0 - b.crouch / 0.9).clamp(0.3, 1.0).acos(), b.stance));

    // acting (`gesture.rs`): what a gesture asks of the hands, head and shoulders, and the small
    // movement of somebody stood or sat still: breath, and the weight going from foot to foot
    let sat = p.sit[0].min(p.sit[1]);
    // (getting into a seat, `boardease`: let go as he settles, as at the wheel, where it is none)
    let free = (1.0 - aim) * if p.dead || p.frame.is_some() { 0.0 } else if crate::compare::on(crate::compare::Rule::Boardease) { 1.0 - p.drive } else { 1.0 };
    let still = (1.0 - walk) * free;
    // the gesture is taken up and let go over a third of a second or so, never all at once: one
    // asked for on the move waits for him to be still unless it is one done walking; one let go
    // goes on as it was while it goes
    if p.perf.gesture > 0 {
        g.was = (p.perf.gesture, p.perf.gesture_t);
    } else {
        g.was.1 += dt;
    }
    let want = if p.perf.gesture == 0 {
        0.0
    } else if crate::gesture::walks(p.perf.gesture) {
        free
    } else {
        still
    };
    g.act = if g.act < 0.0 { want } else { g.act + (want - g.act) * (dt * 7.0).min(1.0) };
    let act = (g.was.0 > 0 && g.act > 1e-3).then(|| crate::gesture::body(g.was.0, g.was.1, p.t, sat > 0.5).scaled(g.act)).unwrap_or_default();
    // the tab's things (and the hands it wants) go with the gesture itself
    let tab = act.tab.filter(|_| matches!(p.perf.gesture, crate::gesture::TAB | crate::gesture::KINDLE) && !p.dead);
    let (roll, breath, chest) = if p.near { crate::gesture::idle(p.t) } else { (0.0, 0.0, 0.0) };
    let roll = roll * still * (1.0 - sat);

    // STEALTH: into the crouch over about a third of a second, the knees and hips first, the
    // chest coming forward over them a little after and the arms in last, overshooting a touch
    // and settling; out of it a little quicker, with a push up past standing before he settles
    let (dur, e) = if p.sneak > g.crouch.target() || p.sneak > 0.5 { (0.36, blend::Ease::Settle(0.07)) } else { (0.3, blend::Ease::Settle(0.08)) };
    g.crouch.go(p.sneak.clamp(0.0, 1.0), dur, 1.0, e, dt);
    let (sn_legs, sn_trunk, sn_arms) = (g.crouch.value(), g.crouch.lag(0.12).max(-0.05), g.crouch.lag(0.22).max(0.0));
    let push = (-sn_legs).max(0.0);
    let sn_legs = sn_legs.max(0.0);

    // AN3: into a turn his head and shoulders go ahead of his hips: by where his heading will be
    // in a fifth of a second, 25 degrees at most, taken up and let go on a spring (a head
    // follows; nothing of the gait is on it). At rest, exactly 0, whenever his heading is not
    // turning: plain standing, walking and running straight are drawn as they were.
    let lead_to = if p.dead { 0.0 } else { (p.turning * LEAD_AHEAD).clamp(-LEAD_MOST, LEAD_MOST) };
    blend::spring(&mut g.lead.0, &mut g.lead.1, lead_to, LEAD_OMEGA, dt);
    let lead = g.lead.0;

    // torso: leans into the run, shoulders counter-rotate against the hips
    let lean = 0.035 * walk + 0.20 * run + 0.03 * aim + p.duck + act.lean + chest * still + p.boxing.map_or(0.0, |b| b.lean) + sn_trunk * 0.42;
    let twist = (0.07 * walk + 0.08 * run) * ph.sin() * (1.0 - aim) + p.boxing.map_or(0.0, |b| b.twist) + LEAD_SHOULDERS * lead;
    // (BOXING HOOK: a slip or a hit tips the chest to one side)
    let side = p.boxing.map_or(0.0, |b| b.side) + p.tilt;

    // SKELETON V2 (`Trunk`): walking, the pelvis goes over the foot it stands on, drops on the
    // side of the leg swinging through and turns with the stride, and the back turns and tips the
    // shoulders against it; stood still the weight sits on one leg (`gesture::idle` says which, and
    // when it goes over), that hip up, the other knee easy. Without those bones none of this is done
    let v2 = g.trunk.is_some() && !p.dead;
    let stride = if v2 { walk * (1.0 - sat) * (1.0 - sn_legs.min(1.0)) } else { 0.0 };
    // > 0 while the left leg swings through
    let swing_l = (ph + 0.4).cos();
    // > 0 with the weight on the left foot
    let stand = if v2 { (roll / 0.022).clamp(-1.0, 1.0) } else { 0.0 };
    let p_yaw = -0.09 * stride * ph.sin();
    let p_roll = -0.065 * stride * (1.0 - 0.5 * run) * swing_l + 0.055 * stand;
    let sway = -0.022 * stride * (1.0 - 0.6 * run) * swing_l + 0.03 * stand;
    let m = Motion { walk, run, amp, knee_swing, ph, aim, bx_crouch, bx_stance, still, breath, roll, lean, twist, side, v2, stride, stand, p_yaw, p_roll, sway, sn_legs, sn_trunk, sn_arms, lead };

    let (legs, feet, splay, low) = leg_angles(g, p, &m, &act);
    let size = g.scale * p.shrink;
    let lift = (-(HIP_Y + low) + run * 0.07 * ph.sin().powi(2)) * size;
    let lift = lift + (p.seat - HIP_Y * size - lift) * sat + p.rise + act.rise + push * 0.45 * size;
    // (an action moves him on: up a step; STEALTH: the hips go back as he crouches, so that his
    // feet stay where they are)
    let plant = if sn_legs > 0.0 {
        let d: f32 = legs.iter().map(|&(th, kn)| ankle_ahead(th, kn) - ankle_ahead(th - CROUCH_THIGH * sn_legs, kn - CROUCH_KNEE * sn_legs)).sum::<f32>() * 0.5;
        // (not as far as a leg is set outright: `Gait::legs`)
        let kept = 1.0 - p.legs.map_or(0.0, |(_, w)| (w[0] + w[1]) * 0.5);
        d * (1.0 - walk) * size * kept
    } else {
        0.0
    };
    let fwd = act.fwd - plant;
    let (fx, fz) = (p.heading.sin() * fwd, p.heading.cos() * fwd);
    let (at, turn) = if p.dead {
        (v3(p.x, p.y + 0.14, p.z), rot_y(p.heading) * rot_x(-PI / 2.0))
    } else if let Some(f) = p.floor {
        // BOXING HOOK: on the floor, turned about his hips, set on the ground by his own lowest
        // point; as he comes up onto his feet or a knee, by them as a man stood is
        let hip = p.y + f.hip * size + (lift + HIP_Y * size - f.hip * size) * f.upright;
        (v3(p.x, hip, p.z) - f.turn * v3(0.0, HIP_Y * size, 0.0), f.turn)
    } else {
        (v3(p.x + fx, p.y + lift, p.z + fz), rot_y(p.heading))
    };
    match p.frame {
        Some((o, q)) => set(scene, g.root, o + q * at, q * turn),
        None => set(scene, g.root, at, turn),
    }
    scene.node(g.root).set_scale(v3(size, size, size));

    let torso = pose_trunk(scene, g, &m);
    // (an action's hands placed above the ground: in his own space, which is down with him)
    let act_hands_y = if act.ground { -lift / size } else { 0.0 };
    // (STORY HOOK: the receiver of a call box, held to the ear, `gesture::PHONE`)
    let phone = p.perf.gesture == crate::gesture::PHONE && !p.dead;
    // a gun drawn or put away: the right hand down to the hip and back up, the gun in it from
    // half way (into the aim from there, if he aims)
    let armed = p.armed && !p.dead && !phone;
    let dr = g.draw.get_or_insert(blend::Tween::at(if armed { 1.0 } else { 0.0 }));
    dr.go(if armed { 1.0 } else { 0.0 }, 0.42, 1.0, blend::Ease::InOut, dt);
    let (shown, to_hip) = (dr.value() > 0.5, if dr.busy() { (dr.progress() * PI).sin() * 0.9 } else { 0.0 });
    let (wrist_q, goal) = pose_limbs(scene, g, p, &m, &torso, &act, (legs, feet, splay), act_hands_y, to_hip);
    g.hands_at = HandsAt { goal, held: [None; 2] };
    for (i, (w, h)) in g.guns.iter().enumerate() {
        let want = if *w == crate::models::RECEIVER { phone } else { armed && shown && i == p.weapon };
        if scene.get(*h).is_some_and(|n| n.visible != want) {
            scene.node(*h).set_visibility(want);
        }
    }

    let head = g.head;
    let gaze = match head {
        Some(h) => pose_head(scene, g, p, h, &m, &torso, &act, (lift, size), dt),
        None => (0.0, 0.0),
    };
    pose_face(scene, g, p, gaze, &act, &wrist_q, dt);
    if let Some(t) = &g.tab {
        pose_tab(scene, t, tab, p.t);
    }
    super::held::pose(scene, g, &act);
    if let Some(rig) = &g.skin {
        // the skinned mesh's bounds are about the root (a ragdoll leaves it elsewhere)
        if scene.get(rig.node).is_some_and(|n| n.pos != V3::zeros() || n.rot != id) {
            set(scene, rig.node, V3::zeros(), id);
        }
        pose_helpers(scene, g);
    }
}

/// The legs: each thigh's angle forward of vertical and its knee's flexion, (skeleton v2) each
/// foot's turn in its shin and the toes' in the foot, (BOXING HOOK) each thigh turned out to its
/// side, and the lowest point of the feet, which sets the body's height.
#[allow(clippy::type_complexity)]
fn leg_angles(g: &HumanGfx, p: &Gait, m: &Motion, act: &crate::gesture::Body) -> ([(f32, f32); 2], [(f32, f32); 2], [f32; 2], f32) {
    let Motion { walk, run, amp, knee_swing, ph, bx_crouch, bx_stance, stride, stand, p_roll, v2, .. } = *m;
    let mut low = f32::MAX;
    let mut legs = [(0.0f32, 0.0f32); 2];
    let mut feet = [(0.0f32, 0.0f32); 2];
    let mut splay = [0.0f32; 2];
    let rx = |t: f32, y: f32, z: f32| (y * t.cos() - z * t.sin(), y * t.sin() + z * t.cos());
    for kx in 0..2 {
        let sx = if kx == 0 { 1.0 } else { -1.0 };
        let f = ph + if kx == 1 { PI } else { 0.0 };
        let th = amp * f.sin() + 0.02 * walk + 0.20 * run;
        // the knee folds while the leg swings through (cos > 0) and gives a little on landing
        let kn = 0.05 + knee_swing * (f + 0.55).cos().max(0.0).powf(1.25) + 0.10 * walk * f.sin().max(0.0) + 0.25 * run * (f - 0.9).sin().max(0.0);
        // sitting: thigh out in front, shin hanging from the knee, feet a little apart
        let s = p.sit[kx];
        let (th, kn) = (th + (p.sit_legs.0 + 0.12 * p.drive - th) * s, kn + (p.sit_legs.1 - 0.62 * p.drive - kn) * s);
        let (th, kn) = (th + bx_crouch + bx_stance * if kx == 0 { 0.2 } else { -0.16 }, kn + bx_crouch * 2.0 + bx_stance * 0.08);
        // (STEALTH: crouched, the thighs come forward and the knees fold)
        let (th, kn) = (th + m.sn_legs * CROUCH_THIGH, kn + m.sn_legs * CROUCH_KNEE);
        // (skeleton v2) the leg the weight is off, stood still: knee easy, foot a little forward
        let free = (-sx * stand).max(0.0);
        let (mut th, mut kn) = (th + 0.06 * free, kn + 0.16 * free);
        // BOXING HOOK: a foot knocked back a step (`BoxPose::feet`: the knee lifts as it goes),
        // or the legs as a pose of their own (on the floor, getting up)
        if let Some(b) = p.boxing {
            let (fx, fz, lift) = b.feet[kx];
            th += fz / (KNEE + FOOT) + 0.4 * lift;
            kn += lift;
            splay[kx] = fx / (KNEE + FOOT);
            if let Some((lg, w)) = b.legs {
                th += (lg[kx].0 - th) * w;
                kn += (lg[kx].1 - kn) * w;
                splay[kx] += (lg[kx].2 - splay[kx]) * w;
            }
        }
        // (an action's legs: knelt, squatting, a foot up a step)
        if let Some((lg, w)) = act.legs.filter(|l| l.1 > 1e-3) {
            th += (lg[kx].0 - th) * w;
            kn += (lg[kx].1 - kn) * w;
        }
        // (astride: the knees out)
        splay[kx] += sx * p.splay;
        // a leg set outright (on or off a bike, a foot down)
        if let Some((lg, w)) = p.legs {
            let w = w[kx];
            th += (lg[kx].0 - th) * w;
            kn += (lg[kx].1 - kn) * w;
            splay[kx] += (lg[kx].2 - splay[kx]) * w;
        }
        legs[kx] = (th, kn);
        let (a, b) = (-th, -th + kn);
        match &g.trunk {
            Some(t) if v2 => {
                // the foot: flat on the ground under the leg it stands on, half following the shin
                // as it swings; the heel strikes toes up and the foot rolls off onto its toes
                let swing = stride * (f + 0.55).cos().max(0.0);
                let roll_off = stride * (-0.22 * bump_at(f, 1.75, 0.35) + (0.45 + 0.2 * run) * bump_at(f, 4.75, 0.4)) + 0.12 * free;
                let fl = (-b * (1.0 - 0.5 * swing) + roll_off).clamp(-0.6, 0.9);
                let c = b + fl;
                // the toes stay down while the heel is up
                let tl = -c.max(0.0) * 0.85;
                feet[kx] = (fl, tl);
                let (af, at) = (t.at_foot[kx], t.at_toe[kx]);
                // the ankle from the knee, the heel and the ball of the foot from the ankle, the
                // tip of the toe from the ball (y up, z ahead; the sole is at y = 0 at rest)
                let ank = rx(b, af.y - (HIP_Y - KNEE), af.z);
                let ball = (at.y - af.y, at.z - af.z);
                let toe_at = rx(c, ball.0, ball.1);
                let pts = [rx(c, -af.y, -0.08 - af.z).0, rx(c, -af.y, ball.1).0, toe_at.0 + rx(c + tl, -at.y, 0.19 - at.z).0];
                let hip_y = sx * HIP_X * p_roll.sin();
                for y in pts {
                    low = low.min(hip_y - KNEE * a.cos() + ank.0 + y);
                }
                // (a knee on the ground, kneeling)
                low = low.min(hip_y - KNEE * a.cos() - 0.05);
            }
            _ => {
                for (fy, fz) in [(-FOOT, -0.08f32), (-FOOT, 0.19)] {
                    low = low.min(-KNEE * a.cos() + fy * b.cos() - fz * b.sin());
                }
                low = low.min(-KNEE * a.cos() - 0.05);
            }
        }
    }
    (legs, feet, splay, low)
}

/// The trunk. Without skeleton v2 it is one piece turned about the hips; with it the pelvis
/// takes some of the lean and its own walk, and the back the rest.
fn pose_trunk(scene: &mut Scene, g: &HumanGfx, m: &Motion) -> Torso {
    let Motion { lean, twist, side, v2, p_yaw, p_roll, sway, aim, .. } = *m;
    let hip = v3(0.0, HIP_Y, 0.0);
    let qb = rot_x(lean) * rot_y(twist) * rot_z(m.roll - side);
    let (body_f, chest_f, chest_at) = match &g.trunk {
        Some(t) if v2 => {
            let qp = rot_y(p_yaw) * rot_z(p_roll) * rot_x(lean * PELVIS_LEAN);
            let body_f = (hip - qp * hip + v3(sway, 0.0, 0.0), qp);
            // up the back: the rest of the lean, and his hunch (less of it when he aims); the
            // shoulders end up turned by `twist` and tipped half the pelvis's way back
            let (yaw, tip, hunch) = (twist - p_yaw, -side - 1.5 * p_roll, g.hunch * (1.0 - 0.6 * aim));
            let mut f = body_f;
            let mut below = V3::zeros();
            for k in 0..4 {
                let q = rot_x(lean * BACK_LEAN[k] + HUNCH[k] * hunch) * rot_y(yaw * BACK_YAW[k]) * rot_z(tip * BACK_TIP[k]);
                scene.node(t.back[k]).set_rotation(q);
                f = then(f, (t.at_back[k] - below, q));
                below = t.at_back[k];
            }
            (body_f, f, below)
        }
        _ => {
            // (a figure with skeleton v2 that is dead: its back and feet at rest, so it lies as
            // one without them)
            relax_trunk(scene, g, 1.0);
            let body_f = (hip - qb * hip, qb);
            (body_f, body_f, V3::zeros())
        }
    };
    set(scene, g.body, body_f.0, body_f.1);
    // what turns the head is worked out against the trunk as one piece (`qb`); the head then
    // hangs from the chest, so it stays as steady as that and keeps level when the pelvis tips
    let head_ref = if v2 { rot_x(lean) * rot_y(twist) * rot_z(-side) } else { qb };
    Torso { body_f, chest_f, chest_at, qb, head_ref }
}

/// The legs and arms set on the skeleton: the legs from their angles (`leg_angles`), the arms
/// swinging against them, on the gun when he aims and to a gesture's or a hold's hand targets.
/// Returns the turn each wrist has from the arm (the gun squared to the line of fire), and
/// where each hand was meant to be and how strongly (`HandsAt::goal`).
#[allow(clippy::type_complexity)]
fn pose_limbs(scene: &mut Scene, g: &HumanGfx, p: &Gait, m: &Motion, torso: &Torso, act: &crate::gesture::Body, (legs, feet, splay): ([(f32, f32); 2], [(f32, f32); 2], [f32; 2]), ground_y: f32, to_hip: f32) -> ([UnitQuaternion<f32>; 2], [(V3, f32); 2]) {
    let id = UnitQuaternion::identity();
    let Motion { walk, run, amp, ph, aim, twist, v2, stride, still, breath, .. } = *m;
    let Torso { body_f, chest_f, chest_at, qb, .. } = *torso;
    let hip = v3(0.0, HIP_Y, 0.0);
    // (a gesture's hands that go with the chest: where they are on him as he leans and hunches;
    // an action's at things on the ground: their heights above it)
    let act_hands = act.hands.map(|(t, w)| (if act.chest { t.map(|x| chest_f.0 + chest_f.1 * (x - chest_at)) } else if act.ground { t.map(|x| x + v3(0.0, ground_y, 0.0)) } else { t }, w));
    // (a gun drawn or put away: the right hand to the hip on his right, where it is carried)
    let holster = (to_hip > 1e-3).then(|| ([v3(0.2, 0.9, 0.06), v3(-0.2, HIP_Y - 0.02, -0.03)], [0.0, to_hip]));
    let hands_want = p.hands.or(act_hands).or(holster);
    let elbows = act.elbows.filter(|_| p.hands.is_none()).map(|e| if act.chest { e.map(|v| chest_f.1 * v) } else { e }).or(p.poles.filter(|_| p.hands.is_some()));

    // aim: both hands meet on the pistol, pushed out along the line of fire
    let dir = v3(0.0, p.elev.sin(), p.elev.cos());
    let up = v3(0.0, p.elev.cos(), -p.elev.sin());
    // a pistol at arm's length in both hands; a long gun into the shoulder with the left hand
    // forward on it; the launcher's tube on the shoulder
    let held = g.guns.get(p.weapon).map_or(0, |w| w.0);
    let (gx, gy, gz, out) = match held {
        1 | 2 | crate::models::CARBINE => (-0.15, -0.075, 0.06, 0.30),
        3 => (-0.2, 0.0, 0.02, 0.24),
        _ => (-0.07, 0.045, 0.06, 0.5),
    };
    let grip = chest_f.0 + chest_f.1 * (v3(gx, SHOULDER_Y + gy, gz) - chest_at) + dir * out;
    let fore_hand = weapon_fore_hand(held);

    let mut wrist_q = [id; 2];
    let mut goal = [(V3::zeros(), 0.0f32); 2];
    for kx in 0..2 {
        let sx = if kx == 0 { 1.0 } else { -1.0 };
        let (th, kn) = legs[kx];
        match &g.trunk {
            Some(t) if v2 => {
                // the leg hangs from the pelvis; turned in at the hip so the foot stays under the
                // body as it sways, the toes a little out
                let at = body_f.0 + body_f.1 * v3(sx * HIP_X, HIP_Y, 0.0);
                let q = rot_z(splay[kx] - (at.x - sx * HIP_X) / (KNEE + FOOT)) * rot_y(sx * TOE_OUT) * rot_x(-th);
                scene.node(g.leg[kx]).set_position(at).set_rotation(q);
                scene.node(t.foot[kx]).set_rotation(rot_x(feet[kx].0));
                scene.node(t.toe[kx]).set_rotation(rot_x(feet[kx].1));
            }
            _ => {
                scene.node(g.leg[kx]).set_position(v3(sx * HIP_X, HIP_Y, 0.0)).set_rotation(rot_z(splay[kx]) * rot_x(-th));
            }
        }
        scene.node(g.shin[kx]).set_position(v3(0.0, -KNEE, 0.0)).set_rotation(rot_x(kn));

        // arm swings against the leg on its own side, elbow relaxed and folding as it comes forward
        let f = ph + if kx == 1 { PI } else { 0.0 };
        let sw = -f.sin();
        // (STEALTH: crouched, the arms come in, forward and bent, and swing less)
        let sn = m.sn_arms;
        let sh_a = (0.60 * amp * (1.0 - run) + 0.62 * run) * sw * (1.0 - 0.55 * sn) - 0.12 * run + 0.03 + 0.26 * sn;
        let el = 0.14 + 0.16 * walk + 0.16 * walk * (1.0 - run) * sw.max(0.0) + run * (1.15 + 0.25 * sw) + 0.85 * sn;
        let ua_w = rot_y(twist) * rot_z(sx * (0.045 + 0.05 * run - 0.03 * sn)) * rot_x(-sh_a);
        let fa_w = rot_y(-sx * 0.35 * run) * rot_x(-el);
        let sh = match &g.trunk {
            Some(t) if v2 => {
                // (skeleton v2) the collarbone carries the shoulder: forward with the arm's swing,
                // up with a shrug and a breath
                // (and round with his hunch)
                let qcl = rot_y(-sx * (0.12 * stride * sh_a + HUNCH_SHOULDERS * g.hunch * (1.0 - 0.6 * aim))) * rot_z(sx * (act.shrug + breath * still) / 0.17);
                scene.node(t.clav[kx]).set_rotation(qcl);
                let cl = then(chest_f, (t.at_clav[kx] - chest_at, qcl));
                cl.0 + cl.1 * (v3(sx * SHOULDER_X, SHOULDER_Y, 0.0) - t.at_clav[kx])
            }
            _ => hip + qb * v3(sx * SHOULDER_X, SHOULDER_Y - HIP_Y + act.shrug + breath * still, 0.0),
        };
        let (mut ua, mut fa) = if aim > 0.001 {
            let target = if kx == 1 {
                grip
            } else if held == 0 {
                grip + v3(0.03, -0.012, -0.004)
            } else {
                grip + dir * fore_hand.0 + up * fore_hand.1 + v3(0.02, 0.0, 0.0)
            };
            let pole = v3(sx * 0.55, -1.0, -0.1);
            let (qu, qf) = reach(sh, target, ELBOW, HAND, pole, up);
            goal[kx] = (target, aim);
            (blend(ua_w, qu, aim), blend(fa_w, qu.inverse() * qf, aim))
        } else {
            (ua_w, fa_w)
        };
        if let Some((targets, w)) = hands_want.as_ref() {
            if w[kx] > 0.001 {
                let pole = elbows.map_or(v3(sx * 0.7, -1.0, -0.25), |e| e[kx]);
                // (a fighter's: rolled by the elbow's bend, so the fist turns smoothly out and
                // back: the rule `punchroll`)
                // (kept within the arm's reach and off the shoulder, as far as asked: over a
                // bike's bars, `render/motos.rs`)
                let target = if p.arm_room > 0.0 { targets[kx] + (sh + super::motos::arm_eased(targets[kx] - sh) - targets[kx]) * p.arm_room } else { targets[kx] };
                let (qu, qf) = if p.boxing.is_some() && crate::compare::on(crate::compare::Rule::Punchroll) { reach_bent(sh, target, ELBOW, HAND, pole) } else { reach(sh, target, ELBOW, HAND, pole, v3(0.0, 0.3, 1.0)) };
                ua = blend(ua, qu, w[kx]);
                fa = blend(fa, qu.inverse() * qf, w[kx]);
                goal[kx] = (target, w[kx]);
            }
        }
        scene.node(g.arm[kx]).set_position(sh).set_rotation(if p.dead { id } else { ua });
        scene.node(g.fore[kx]).set_rotation(if p.dead { id } else { fa });
        // the wrist squares the pistol to the line of fire; otherwise a gesture or a hand pose
        // may turn it about the forearm (`pose_fingers` below)
        let gq = if kx == 1 && aim > 0.001 { blend(id, (ua * fa).inverse() * limb_frame(dir, up), aim) } else { id };
        if kx == 1 {
            // (an officer's truncheon is held across his fist, not along his forearm as a
            // gun's barrel: the rule `truncheon`, `hold_truncheon`)
            let stick = g.guns.iter().find(|w| w.0 == crate::models::TRUNCHEON && held == w.0).map(|w| w.1);
            match stick.filter(|_| !p.dead && aim <= 0.001 && crate::compare::on(crate::compare::Rule::Truncheon)) {
                Some(h) => hold_truncheon(scene, g.gun, h, ua * fa, p.boxing.and_then(|b| b.stick.map(|d| (d, b.w[1])))),
                None => {
                    scene.node(g.gun).set_rotation(gq);
                    if let Some(h) = stick {
                        scene.node(h).set_position(V3::zeros());
                    }
                }
            }
        }
        wrist_q[kx] = gq;
        if p.dead {
            goal[kx].1 = 0.0;
        }
    }
    (wrist_q, goal)
}

/// The middle of the fist about which a truncheon is held, in the forearm's frame from the wrist
/// (`HumanGfx::gun`, where a gun's grip sits).
const FIST: (f32, f32, f32) = (0.0, -0.08, 0.0);

/// An officer's truncheon in his right fist (the rule `truncheon`): turned in the hand from the
/// forearm's line (`models::weapon_geo` makes it as a barrel along it) to lie across the fist
/// as a stick is held, out of the thumb side (`truncheons::carried`), or, squared up, the way
/// the fight points it (`squared`: the way in his own space, for as much of it as the weight),
/// and set so that it passes through the middle of the fist. `fore` is the forearm's turn in
/// his own space; `gun` the hand's pivot for what it holds, `stick` the truncheon's node on it.
fn hold_truncheon(scene: &mut Scene, gun: H, stick: H, fore: UnitQuaternion<f32>, squared: Option<(V3, f32)>) {
    let carried = fore * crate::truncheons::carried();
    let want = match squared {
        Some((d, w)) => (carried + (d - carried) * w.clamp(0.0, 1.0)).try_normalize(1e-4).unwrap_or(d),
        None => carried,
    };
    // the least turn from the forearm's line to that (never back up the arm: across it instead)
    let along = fore * v3(0.0, -1.0, 0.0);
    let q = UnitQuaternion::rotation_between(&along, &want).unwrap_or_else(|| UnitQuaternion::from_axis_angle(&(fore * Vector3::x_axis()), PI));
    let r = fore.inverse() * q * fore;
    scene.node(gun).set_rotation(r);
    scene.node(stick).set_position(r.inverse() * v3(FIST.0, FIST.1, FIST.2));
}

/// The furthest a fighter's head turns off his chest, radians (75°: a neck goes about 80;
/// the rule `neck`).
const NECK_TURN: f32 = 1.31;

/// The head: turns and tips to where he is looking, within what a neck allows; a look far over
/// the shoulder is given up rather than held at the limit. At rest it drifts a little, and it
/// settles onto the sights when he aims. Returns where the eyes want to be, relative to the head,
/// once it has turned.
#[allow(clippy::too_many_arguments)]
fn pose_head(scene: &mut Scene, g: &mut HumanGfx, p: &Gait, h: H, m: &Motion, torso: &Torso, act: &crate::gesture::Body, (lift, size): (f32, f32), dt: f32) -> (f32, f32) {
    let Motion { walk, run, aim, twist, lean, .. } = *m;
    // a point to look at (somebody's face) turns the head most of the way there and the
    // eyes the rest; otherwise the head goes where `look` says
    let target = p.perf.look.filter(|_| !p.dead && aim < 0.5).map(|t| {
        // the target in the figure's own space (it may sit in a vehicle's frame)
        let eye = v3(p.x, p.y + lift + (NECK.1 + 0.11) * size, p.z);
        let t = v3(t[0], t[1], t[2]);
        let t = match p.frame {
            Some((o, q)) => q.inverse() * (t - o),
            None => t,
        };
        let d = rot_y(-p.heading) * (t - eye);
        (d.x.atan2(d.z), d.y.atan2(d.x.hypot(d.z)))
    });
    let (mut yaw, mut pitch) = match target {
        Some((y, pt)) => {
            // a look far over the shoulder is given up rather than held at the limit
            let k = 1.0 - smooth(y.abs(), 2.0, 2.6);
            ((y * 0.75).clamp(-1.0, 1.0) * k, (pt * 0.35).clamp(-0.22, 0.2) * k)
        }
        None => {
            let (yaw, pitch) = p.look;
            // (AN3: while his head leads a turn it does not also look back to where the camera
            // looks: that waits until the turn is made)
            let free = 1.0 - (m.lead.abs() / LEAD_MOST).min(1.0);
            // the camera looks down on him from behind; he looks at the horizon unless he is aiming
            (yaw.clamp(-1.05, 1.05) * (1.0 - smooth(yaw.abs(), 1.9, 2.7)) * 0.85 * free, (pitch * (0.4 + 0.5 * aim)).clamp(-0.45, 0.5))
        }
    };
    // (something done at his mouth: he keeps his head to it)
    yaw *= 1.0 - act.steady;
    pitch *= 1.0 - act.steady;
    if let Some(b) = p.boxing {
        // BOXING HOOK: chin down behind the guard, the head going with a punch taken
        yaw += b.head.0;
        pitch += b.head.1;
    }
    let rest = (1.0 - walk) * (1.0 - aim) * if target.is_some() { 0.3 } else { 1.0 } * (1.0 - act.steady);
    yaw += rest * (0.10 * (p.t * 0.37).sin() + 0.05 * (p.t * 0.83 + 1.0).sin()) + act.head.0;
    pitch += rest * 0.03 * (p.t * 0.51 + 2.0).sin() - 0.05 * run + act.head.1;
    if p.dead {
        (yaw, pitch) = (0.5, -0.1);
    }
    let kh = (dt * if target.is_some() { 5.0 } else { 7.0 }).min(1.0);
    g.look.0 += (yaw - g.look.0) * kh;
    g.look.1 += (pitch - g.look.1) * kh;
    let gaze = match target {
        Some((y, pt)) if y.abs() < 2.4 => (y - g.look.0, pt - g.look.1),
        _ => ((p.look.0.clamp(-1.6, 1.6) * 0.85 - g.look.0) * 0.5, 0.0),
    };
    // the chest already leans and twists; the head stays level and steady over it
    // (and nods with what he says: `face::Rig::nod`, a stressed syllable)
    let nod = if p.near { g.face.as_ref().map_or(0.0, |f| f.nod()) } else { 0.0 };
    // (BOXING HOOK: a head snapped by a blow goes at once, not eased as a look)
    let snap = p.boxing.map_or((0.0, 0.0, 0.0), |b| b.snap);
    // (AN3: ahead of the hips into a turn by `lead` in all: the shoulders have turned their
    // share, of which the head keeps a fifth as it keeps a fifth of any twist)
    let ahead = m.lead * (1.0 - 0.2 * LEAD_SHOULDERS);
    let mut yaw = g.look.0 + snap.0 - twist * 0.8 + ahead;
    if p.boxing.is_some() && crate::compare::on(crate::compare::Rule::Neck) {
        // (BOXING HOOK, AN18: a look and a blow's snap together turn the head no further off
        // the chest than a neck goes; the chest's own turn from the blow counts against it:
        // `r0`, how far the head's reference is already turned off the chest)
        let f = torso.chest_f.1.inverse() * torso.head_ref * v3(0.0, 0.0, 1.0);
        let r0 = f.x.atan2(f.z);
        yaw = wrap_angle_euclid(r0 + yaw).clamp(-NECK_TURN, NECK_TURN) - r0;
    }
    let q = rot_y(yaw) * rot_x(-g.look.1 - snap.1 - lean * 0.8 + nod) * rot_z(-0.10 * aim + act.head.2 + snap.2 - p.head_roll) * rot_y(-0.10 * aim);
    // (that is the turn on a trunk of one piece; the head hangs from whatever the chest is)
    scene.node(h).set_rotation(torso.chest_f.1.inverse() * torso.head_ref * q);
    gaze
}

/// The face and the fingers (`face.rs`, `gesture.rs`) of a figure near the camera; further off
/// the face goes back to rest and the fingers stay as they were. `gaze` is where the eyes should
/// turn in the head, `wrist` the turn each hand already has from the arm (a gun squared up).
pub(super) fn pose_face(scene: &mut Scene, g: &mut HumanGfx, p: &Gait, gaze: (f32, f32), act: &crate::gesture::Body, wrist: &[UnitQuaternion<f32>; 2], dt: f32) {
    use crate::gesture::*;
    if let Some(f) = g.face.as_mut() {
        if p.near {
            let w = crate::face::Want { expr: p.perf.face, gaze, talk: p.perf.talk, wide: p.perf.wide, shape: p.perf.mouth, shut: p.dead || p.perf.shut };
            f.pose(scene, &w, dt);
        } else {
            f.rest(scene);
        }
    }
    for k in 0..2 {
        let node = if k == 1 { g.hand } else { None };
        match g.fingers[k].as_mut() {
            Some(r) if p.near => {
                let gestured = act.hands.is_some_and(|h| h.1[k] > 0.05);
                // (a tab in his right hand is held between two fingers however the arm goes)
                let holds_tab = k == 1 && g.tab.is_some() && p.perf.gesture == TAB && act.tab.is_some_and(|t| t.cig == 1);
                let pose = if p.perf.hands[k] > 0 {
                    p.perf.hands[k]
                } else if k == 1 && p.armed && !p.dead {
                    H_FIST
                } else if k == 0 && g.aim > 0.3 {
                    H_MUG
                } else if gestured {
                    act.hand[k]
                } else if holds_tab {
                    H_TAB
                } else {
                    p.grip[k]
                };
                let (turn, flex) = if gestured { (act.wrist[k], act.flex[k]) } else { (0.0, 0.0) };
                pose_hand(scene, r, k, pose, turn, flex, node, wrist[k], dt);
            }
            _ => {
                if let Some(h) = node {
                    scene.node(h).set_rotation(wrist[k]);
                }
            }
        }
    }
}

/// Poses the character meshes from ragdoll points (all in world space; the root sits at the origin).
pub(super) fn pose_ragdoll(scene: &mut Scene, g: &HumanGfx, rd: &Ragdoll, armed: bool) {
    use ragdoll::*;
    relax_trunk(scene, g, 1.0);
    set(scene, g.root, v3(0.0, 0.0, 0.0), UnitQuaternion::identity());
    // the parts are placed in the world, joint to joint, so the figure is its natural size here
    scene.node(g.root).set_scale(v3(1.0, 1.0, 1.0));
    let hips = rd.hips();
    let up = (rd.chest() - hips).try_normalize(1e-5).unwrap_or_else(Vector3::y);
    let mut left = rd.p[S_L] - rd.p[S_R];
    left -= up * left.dot(&up);
    let left = left.try_normalize(1e-5).unwrap_or_else(Vector3::x);
    let fwd = left.cross(&up);
    let m = Matrix3::from_columns(&[left, up, fwd]);
    let q = UnitQuaternion::from_matrix(&m);
    set(scene, g.body, hips - q * v3(0.0, HIP_Y, 0.0), q);
    let down = v3(0.0, -1.0, 0.0);
    let mut limb = |h: H, a: V3, b: V3| {
        let d = (b - a).try_normalize(1e-5).unwrap_or(down);
        let r = UnitQuaternion::rotation_between(&down, &d).unwrap_or_else(|| rot_x(PI));
        set(scene, h, a, r);
    };
    // attach limbs to the drawn torso rather than the wider physics shoulders
    let sh = |s: f32| hips + q * v3(s * SHOULDER_X, SHOULDER_Y - HIP_Y, 0.0);
    limb(g.arm[0], sh(1.0), rd.p[HAND_L]);
    limb(g.arm[1], sh(-1.0), rd.p[HAND_R]);
    limb(g.leg[0], hips + q * v3(HIP_X, 0.0, 0.0), rd.p[FOOT_L]);
    limb(g.leg[1], hips + q * v3(-HIP_X, 0.0, 0.0), rd.p[FOOT_R]);
    for k in 0..2 {
        scene.node(g.shin[k]).set_rotation(rot_x(0.12));
        scene.node(g.fore[k]).set_rotation(rot_x(-0.25));
    }
    scene.node(g.gun).set_rotation(UnitQuaternion::identity());
    if !armed {
        for (_, h) in &g.guns {
            scene.node(*h).set_visibility(false);
        }
    }
    if let Some(h) = g.hand {
        scene.node(h).set_rotation(UnitQuaternion::identity());
    }
    if let Some(h) = g.head {
        // the head lolls the way the body is falling
        let v = rd.p[S_L] - rd.p[S_R];
        scene.node(h).set_rotation(rot_z((v.y * 1.2).clamp(-0.45, 0.45)) * rot_x(0.2));
    }
    if let Some(rig) = &g.skin {
        // the root stays at the world's origin here: carry the skinned mesh's bounds with the body
        // (the face shut, the hands loose)
        set(scene, rig.node, hips - q * v3(0.0, HIP_Y, 0.0), q);
        pose_helpers(scene, g);
    }
}

impl Render {
    /// Person model `model` (`look::PEOPLE`), with the gun its row holds (the bobbies' pistol,
    /// armed response's SMG) and, for the police models, what else they may carry
    /// (`truncheons::in_hand`): the bobbies' truncheon; armed response's carbine and pistol.
    pub(super) fn person(&mut self, model: usize) -> HumanSurf {
        let (mats, guns) = (&self.mats, &self.gun_surf);
        self.human_surf
            .entry(model)
            .or_insert_with(|| {
                let held = crate::look::PEOPLE[model].gun.map(|w| (w, (guns[w].clone(), mats.solid)));
                let more: &[usize] = if crate::look::BOBBIES.contains(&model) {
                    &[crate::models::TRUNCHEON]
                } else if model == crate::look::ARMED {
                    &[crate::models::CARBINE, 0]
                } else {
                    &[]
                };
                let more = more.iter().map(|&w| (w, (guns.get(w).cloned().unwrap_or_else(|| crate::models::weapon_geo(w).build()), mats.solid)));
                person_surf(meshgen::person_models(model), meshgen::person_bones(model), mats.tex[meshgen::person_tex(model)], held.into_iter().chain(more).collect())
            })
            .clone()
    }

    /// The model and size of a look.
    pub(super) fn look_surf(&mut self, look: Look) -> (HumanSurf, f32) {
        (self.person(look.person()), look.size())
    }
}

/// The people within this of the camera count in the snap measure (`Render::snap_npc`).
const SNAP_NEAR: f32 = 30.0;

/// The player's joints moving fast on purpose: his punches, slips and blows taken, and the whole
/// of him in a roll.
fn player_fast(sim: &Sim) -> blend::Mask {
    if matches!(sim.posing().him.moves.state, crate::sim::moves::Move::Roll | crate::sim::moves::Move::RollOut) {
        return blend::Mask::ALL;
    }
    fight_fast(Some(&crate::fight::of(sim).me).filter(|_| crate::fight::of(sim).fists))
}

/// Going down under a blow is fast on purpose: the whole figure (getting up is not).
fn fall_fast(f: &crate::ragdoll::fall::Fall, other: blend::Mask) -> blend::Mask {
    if f.age < FALL_FAST {
        blend::Mask::ALL
    } else {
        other
    }
}

/// How long going down under a blow is fast on purpose (`fall_fast`): until he is on the floor.
const FALL_FAST: f32 = crate::ragdoll::fall::FALL;

/// The joints of a fighter moving fast on purpose (a punch thrown, a slip, a blow taken):
/// left sharp by the blending and not counted by the snap measure.
pub(super) fn fight_fast(f: Option<&crate::boxing::Fighter>) -> blend::Mask {
    match f {
        Some(f) if f.mv.is_some() || f.react > 0.0 || f.slip != 0 => blend::Mask::UPPER | blend::Mask::HEAD,
        _ => blend::Mask::NONE,
    }
}

impl Render {
    /// The townspeople, the police and everyone else on foot.
    pub(super) fn sync_humans(&mut self, scene: &mut Scene, sim: &Sim, dt: f32) {
        // humans
        let cam = sim.shot().pos;
        let mut seen: HashSet<u32> = HashSet::new();
        for h in sim.posing().people {
            seen.insert(h.id);
            if !self.humans.contains_key(&h.id) {
                let (hs, size) = self.look_surf(h.look);
                let mut g = build_human(scene, &hs, size).with_hunch(h.look.hunch());
                if h.kind == HKind::Ped {
                    self.dress_folk(scene, &mut g, h.look);
                    if h.scarf {
                        self.dress_fan(scene, &g);
                    }
                }
                self.humans.insert(h.id, g);
            }
            let g = self.humans.get_mut(&h.id).unwrap();
            match h.rag.as_ref() {
                Some(rd) => {
                    self.folk.hide_pint(scene, h.id);
                    // (whatever they carried is not drawn while they fall)
                    super::folk::hold_folk(scene, g, &mut Gait::on_foot(h.x, h.y, h.z, h.heading, 0.0, 0.0), h, (sim.posing().him.x, sim.posing().him.z), dt);
                    match rd.script.as_ref().filter(|_| !h.dead) {
                        // BOXING HOOK: put down by fists, drawn as a pose
                        Some(f) => {
                            // (an officer goes down from his truncheon's stance)
                            let from = crate::truncheons::floored_from(crate::fight::of(sim).fighter(h.id));
                            let mut gait = floor_gait(f, rd.t, self.time + h.id as f32, from.as_ref());
                            gait.fast = fall_fast(f, fight_fast(crate::fight::of(sim).fighter(h.id)));
                            guard_follow(g, &mut gait, dt);
                            gait.near = (h.x - cam.x).hypot(h.z - cam.z) < crate::face::NEAR;
                            pose_human(scene, g, &gait, dt);
                        }
                        None => {
                            pose_ragdoll(scene, g, rd, false);
                            ragdoll_drawn(scene, g, self.time + h.id as f32);
                        }
                    }
                }
                None => {
                    let mut gait = Gait::on_foot(h.x, h.y.max(footing::at(h.x, h.z, Asker::Feet, Hint::at(h.y)).y), h.z, h.heading, h.phase, h.speed);
                    gait.aiming = h.aiming;
                    gait.armed = h.armed && h.kind != HKind::Ped;
                    // (what an officer has out: the rule `arms`)
                    gait.weapon = crate::truncheons::in_hand(h.kind, h.id);
                    gait.t = self.time + h.id as f32;
                    gait.dead = h.dead;
                    gait.near = (h.x - cam.x).hypot(h.z - cam.z) < crate::face::NEAR;
                    gait.fast = fight_fast(crate::fight::of(sim).fighter(h.id));
                    stay_pose(&mut gait, g, h, sim.acting.perf(h.id), dt);
                    // BOXING HOOK: squared up, punching, hit, getting up; a lookout on his phone
                    if let Some(b) = crate::fight::human_pose(h, crate::fight::of(sim).fighter(h.id), crate::gang::of(sim).signal(h.id), gait.t, crate::fight::aim_of_man(sim, h, self.time, &mut g.aimed)).filter(|_| !h.dead) {
                        gait.boxing = Some(b);
                        // (an officer with his truncheon squared up: his free hand an open guard)
                        gait.grip = if b.stick.is_some() { [crate::gesture::H_OPEN, crate::gesture::H_FIST] } else { [crate::gesture::H_FIST; 2] };
                        gait.hands = Some((b.hands, b.w));
                    } else if gait.near && gait.perf.look.is_none() && !h.actor && !h.dead && h.speed < 2.0 && sim.posing().him.car.is_none() {
                        // somebody in the street looks at the player as he comes close
                        let d = (sim.posing().him.x - h.x).hypot(sim.posing().him.z - h.z);
                        if d < 4.5 && (h.id % 3 != 0 || d < 2.5) {
                            gait.perf.look = Some([sim.posing().him.x, sim.posing().him.y + 1.62, sim.posing().him.z]);
                        }
                    }
                    // (SCOOTERS: an old lad sat on his mobility scooter: `render/scooters.rs`)
                    self.scooters.seat_rider(&mut gait, h, dt);
                    // the townsfolk's things in their hands, the busker's guitar and nod, a drinker's pint
                    super::folk::hold_folk(scene, g, &mut gait, h, (sim.posing().him.x, sim.posing().him.z), dt);
                    self.folk.hold_pint(scene, &self.mats, g, &mut gait, h, dt);
                    if !h.dead {
                        guard_follow(g, &mut gait, dt);
                    }
                    pose_human(scene, g, &gait, dt)
                }
            }
            // (the snap measure of the people near the camera)
            let fast = match h.rag.as_ref().and_then(|rd| rd.script.as_ref()) {
                Some(f) => fall_fast(f, fight_fast(crate::fight::of(sim).fighter(h.id))),
                None => fight_fast(crate::fight::of(sim).fighter(h.id)),
            };
            if h.rag.as_ref().is_some_and(|rd| rd.script.is_none() || h.dead) {
                g.meter.ragdoll(scene, &g.joints, self.time);
            } else {
                let m = g.measure(scene, self.time, dt, fast);
                if (h.x - cam.x).hypot(h.z - cam.z) < SNAP_NEAR {
                    self.snap_npc.add(m);
                }
            }
        }
        let gone: Vec<u32> = self.humans.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.humans.remove(&k) {
                scene.remove(g.root);
            }
            self.folk.pints.remove(&k);
        }
    }

    /// Whoever is being given a lift.
    pub(super) fn sync_rider(&mut self, scene: &mut Scene, sim: &Sim, rider: Option<crate::jobs::RiderView>, dt: f32) {
        let cam = sim.shot().pos;
        // whoever is being given a lift: waiting, walking round, getting in at the nearside door, sat
        match rider {
            Some(r) => {
                if self.rider.as_ref().is_some_and(|g| g.0 != r.look) {
                    if let Some((_, old)) = self.rider.take() {
                        scene.remove(old.root);
                    }
                }
                if self.rider.is_none() {
                    let (hs, size) = self.look_surf(r.look);
                    self.rider = Some((r.look, build_human(scene, &hs, size).with_hunch(r.look.hunch())));
                }
                let car = r.car.and_then(|id| sim.posing().vehicles.iter().find(|c| c.id == id));
                let g = &mut self.rider.as_mut().unwrap().1;
                let mut gait = Gait::on_foot(r.x, footing::at(r.x, r.z, Asker::Feet, Hint::NONE).y, r.z, r.heading, r.phase, r.speed);
                gait.t = self.time + 5.0;
                gait.near = (r.x - cam.x).hypot(r.z - cam.z) < crate::face::NEAR;
                match (r.state, car) {
                    (RiderState::Seated, Some(c)) if c.kind != CarKind::Trap => {
                        gait = seated_gait(passenger_local(c.kind), None, self.kerbs.drawn(c), self.time);
                    }
                    (RiderState::Seated, Some(c)) => {
                        // on the box of a trap, beside the driver
                        gait.sit = [1.0, 1.0];
                        gait.seat = seat_local(c.kind).2;
                        gait.hands = Some(([v3(0.1, HIP_Y + 0.12, 0.2), v3(-0.1, HIP_Y + 0.12, 0.2)], [1.0, 1.0]));
                    }
                    (RiderState::Reach | RiderState::In, Some(c)) => {
                        let stage = if r.state == RiderState::Reach { BoardStage::Reach } else { BoardStage::In };
                        board_pose(&mut gait, &BoardView { car: c.id, stage, k: r.k, trap: c.kind == CarKind::Trap, side: -1.0, seat_y: seat_local(c.kind).2, moto: None, leaving: false }, false);
                    }
                    _ => {}
                }
                pose_human(scene, g, &gait, dt);
            }
            None => {
                if let Some((_, old)) = self.rider.take() {
                    scene.remove(old.root);
                }
            }
        }
    }

    /// PLAY-AS HOOK: the player drawn as whom he is now (`Player::look`): Ladjo's model, or a
    /// story character's own on the same rig, with the same things to hold. The one he was is
    /// hidden and kept for when he is that one again.
    fn play_look(&mut self, scene: &mut Scene, look: Option<CastId>) {
        if look == self.player_look {
            return;
        }
        let g = match self.player_others.iter().position(|o| o.0 == look) {
            Some(i) => self.player_others.remove(i).1,
            None => {
                let held: Vec<(usize, Surf)> = self.gun_surf.iter().enumerate().map(|(w, m)| (w, (m.clone(), self.mats.solid))).chain(std::iter::once((crate::models::RECEIVER, (crate::models::receiver_geo().build(), self.mats.solid)))).collect();
                let (models, bones, tex, scale) = match look {
                    Some(c) => {
                        let (m, scale) = (c.person(), Look::Cast(c).size());
                        (meshgen::person_models(m), meshgen::person_bones(m), self.mats.tex[meshgen::person_tex(m)], scale)
                    }
                    None => (meshgen::player_models(), meshgen::player_bones(), self.mats.tex[crate::tex::T_PLAYER], 1.0),
                };
                build_human(scene, &person_surf(models, bones, tex, held), scale)
            }
        };
        let old = std::mem::replace(&mut self.player, g);
        scene.node(old.root).set_visibility(false);
        scene.node(self.player.root).set_visibility(true);
        // (the bale he carries goes with him)
        scene.link(self.bale, self.player.root);
        self.player_others.push((self.player_look, old));
        self.player_look = look;
    }

    /// Where the player's hands are in the world, left and right (the middle of the fingers).
    fn hands_now(&self, scene: &Scene) -> Option<[V3; 2]> {
        let g = &self.player;
        let left = g.fingers[0].as_ref().and_then(|f| f.hand);
        let at = |h: Option<H>, k: usize| -> V3 {
            match h {
                Some(h) => world_point(scene, h, g.root, v3(0.0, -0.05, 0.02)),
                None => world_point(scene, g.fore[k], g.root, v3(0.0, -crate::models::HAND, 0.0)),
            }
        };
        scene.get(g.root)?;
        Some([at(left, 0), at(g.hand, 1)])
    }

    /// The bale he carries, hung from his hands by its strings (in his own space), a little
    /// swing to it as he walks.
    fn hang_bale(&self, scene: &mut Scene, speed: f32) {
        let g = &self.player;
        let left = g.fingers[0].as_ref().and_then(|f| f.hand);
        let local = |h: Option<H>, k: usize| -> V3 {
            match h {
                Some(h) => {
                    let (p, q) = under_root(scene, h, g.root);
                    p + q * v3(0.0, -0.05, 0.02)
                }
                None => {
                    let (p, q) = under_root(scene, g.fore[k], g.root);
                    p + q * v3(0.0, -crate::models::HAND, 0.0)
                }
            }
        };
        let (l, r) = (local(left, 0), local(g.hand, 1));
        let mid = (l + r) * 0.5;
        let d = l - r;
        let yaw = (-d.z).atan2(d.x);
        let swing = 0.04 * (speed / 1.4).min(1.0) * (self.time * 5.2).sin();
        scene.node(self.bale).set_position(mid - v3(0.0, crate::gesture::BALE_BELOW, 0.0)).set_rotation(rot_y(yaw) * rot_x(swing)).set_scale(v3(1.0, 1.0, 1.0));
    }

    /// The player, wherever he is (`seats`: where the cars step found him sitting).
    pub(super) fn sync_player(&mut self, scene: &mut Scene, sim: &Sim, seats: Seats, board: Option<BoardView>, load: &LoadView, dt: f32) {
        self.play_look(scene, sim.posing().him.look);
        let Seats { seat, in_car, passenger, ride } = seats;
        // player: on foot, getting in or out of something, sat on the trap, or at the wheel of a car
        let p = sim.posing().him;
        let mut player_hands: Option<(u32, [V3; 2])> = None;
        let carrying = load.carrying && p.car.is_none() && p.rag.is_none() && board.is_none();
        let mut hands_at = None;
        if scene.get(self.bale).is_some_and(|n| n.visible != carrying) {
            scene.node(self.bale).set_visibility(carrying);
        }
        if let Some((hip, h, id)) = seat {
            // driving the trap: sat on the box with the reins, looking where the camera looks
            let mut gait = Gait::on_foot(hip.x, hip.y, hip.z, h, 0.0, 0.0);
            gait.sit = [1.0, 1.0];
            gait.seat = seat_local(CarKind::Trap).2;
            gait.duck = 0.06;
            gait.t = self.time;
            gait.look = (wrap_angle_euclid(sim.looks().yaw - h), 0.0);
            let mut hands = rein_hands(self.time);
            gait.grip = [crate::gesture::H_REINS; 2];
            // (of the gestures, only those made on the box: the winner's arm, the loser's nod)
            let perf = sim.posing().him.perf;
            gait.perf = Perform { gesture: if crate::gesture::on_box(perf.gesture) { perf.gesture } else { 0 }, pose: 0, ..perf };
            // (by his pace and effort: `render/drive.rs`)
            if let (true, Some(t), Some(c)) = (crate::compare::on(crate::compare::Rule::Drive), self.traps.get(&id), sim.posing().vehicles.iter().find(|c| c.id == id)) {
                hands = t.drive.pose(&mut gait, c.stride, self.time);
            }
            hands = super::drive::on_box(&mut gait, hands);
            gait.hands = Some(hands);
            gait.near = self.cam_near(hip);
            pose_human(scene, &mut self.player, &gait, dt);
            player_hands = Some((id, hand_world(&gait, &hands.0)));
        } else if let Some((hip, h)) = ride {
            // sat beside somebody else driving a trap: no reins, his hands in his lap,
            // looking where the camera looks
            let mut gait = Gait::on_foot(hip.x, hip.y, hip.z, h, 0.0, 0.0);
            gait.sit = [1.0, 1.0];
            gait.seat = seat_local(CarKind::Trap).2;
            gait.duck = 0.04;
            gait.t = self.time;
            gait.look = (wrap_angle_euclid(sim.looks().yaw - h).clamp(-1.3, 1.3), 0.0);
            gait.hands = Some(([v3(0.12, HIP_Y + 0.1, 0.24), v3(-0.12, HIP_Y + 0.1, 0.24)], [1.0, 1.0]));
            gait.perf = Perform { gesture: 0, pose: 0, hands: [0; 2], ..sim.posing().him.perf };
            gait.near = self.cam_near(hip);
            pose_human(scene, &mut self.player, &gait, dt);
        } else if let Some((frame, kind)) = passenger {
            // DRIVEN HOOK: in the passenger seat, hands in his lap, looking where the camera looks
            let mut gait = seated_gait(passenger_local(kind), None, frame, self.time);
            let heading = sim.posing().vehicles.iter().find(|c| Some(c.id) == p.car).map_or(p.heading, |c| c.h);
            gait.look = (wrap_angle_euclid(sim.looks().yaw - heading).clamp(-1.2, 1.2), 0.0);
            // (his face as the story has it: he talks on the way)
            gait.perf = Perform { gesture: 0, pose: 0, hands: [0; 2], ..sim.posing().him.perf };
            gait.near = self.cam_near(frame.0);
            pose_human(scene, &mut self.player, &gait, dt);
        } else if let Some((frame, kind, steer)) = in_car {
            // at the wheel: in the seat, hands on the wheel, glancing where the camera looks
            // (astride a bike, hands on the grips: `render/motos.rs`)
            let mut gait = match kind {
                CarKind::Moto => self.player_on_moto(frame, steer).unwrap_or_else(|| seated_gait(seat_local(kind), Some(steer), frame, self.time)),
                // (FARM HOOK: up on the tractor, astride the quad: `render/farmgfx.rs`)
                CarKind::Tractor | CarKind::Quad | CarKind::Dumper | CarKind::Scooter => self.farm_rider(kind, frame, steer),
                _ => seated_gait(seat_local(kind), Some(steer), frame, self.time),
            };
            let heading = sim.posing().vehicles.iter().find(|c| Some(c.id) == p.car).map_or(p.heading, |c| c.h);
            gait.look = (wrap_angle_euclid(sim.looks().yaw - heading).clamp(-1.2, 1.2), 0.0);
            // (SCOOTERS: sat to what his scooter does: `render/scooters.rs`)
            if kind == CarKind::Scooter {
                self.scooters.ride_his(&mut gait, sim.his_car(), self.time, dt);
            }
            // (TURNROLL: into the turn on the tractor and the quad: `render/turnroll.rs`)
            if let Some(c) = sim.his_car().filter(|c| matches!(c.kind, CarKind::Tractor | CarKind::Quad) && super::turnroll::on()) {
                gait.tilt += self.turnroll.lean(c.id);
            }
            // (sat to what his bike does: `render/motolife.rs`)
            if kind == CarKind::Moto {
                self.motos.life.ride_his(&mut gait, sim.his_car(), self.time, dt);
            }
            // (sat to what his car does: `render/drivelife.rs`)
            self.drivelife.drive_his(&mut gait, sim.his_car().filter(|c| c.kind.motor_car()), self.time, dt);
            gait.grip = [crate::gesture::H_REINS; 2];
            gait.perf = Perform { gesture: 0, pose: 0, ..sim.posing().him.perf };
            gait.near = self.cam_near(frame.0);
            pose_human(scene, &mut self.player, &gait, dt);
        } else if let Some(mut gait) = board.filter(|b| b.moto.is_some() && b.stage != BoardStage::Approach && p.rag.is_none() && p.car.is_none()).and_then(|b| self.player_mount(sim, &b)) {
            // getting on or off a bike, past the walk round to it (`render/motos.rs`)
            gait.perf = Perform { gesture: 0, pose: 0, hands: [0; 2], ..sim.posing().him.perf };
            gait.near = self.cam_near(v3(p.x, p.y, p.z));
            pose_human(scene, &mut self.player, &gait, dt);
        } else if p.car.is_none() {
            match p.rag.as_ref() {
                // BOXING HOOK: put down by fists, drawn as a pose
                Some(rd) if rd.script.is_some() && !p.dead => {
                    let mut gait = floor_gait(rd.script.as_ref().unwrap(), rd.t, self.time, None);
                    gait.fast = fall_fast(rd.script.as_ref().unwrap(), player_fast(sim));
                    guard_follow(&mut self.player, &mut gait, dt);
                    gait.near = self.cam_near(v3(p.x, p.y, p.z));
                    pose_human(scene, &mut self.player, &gait, dt);
                }
                Some(rd) => {
                    pose_ragdoll(scene, &self.player, rd, true);
                    ragdoll_drawn(scene, &mut self.player, self.time);
                }
                None => hands_at = self.player_on_foot(scene, sim, board, carrying, dt),
            }
        }
        // (the snap measure: his pose this frame against the last)
        let fast = match p.rag.as_ref().and_then(|rd| rd.script.as_ref()) {
            Some(f) => fall_fast(f, player_fast(sim)),
            None => player_fast(sim),
        };
        if p.rag.as_ref().is_some_and(|rd| rd.script.is_none() || p.dead) && p.car.is_none() {
            self.player.meter.ragdoll(scene, &self.player.joints, self.time);
        } else {
            let m = self.player.measure(scene, self.time, dt, fast);
            self.snap.add(m);
        }
        // (and what he holds in his right hand, for what is posed after him: `act::rope_points`)
        let hold = if crate::gesture::action(p.perf.gesture) { crate::gesture::body(p.perf.gesture, p.perf.gesture_t, 0.0, false).hold } else { 0.0 };
        self.player_hands = hands_at.map(|h| (h, hold));
        if let Some((id, hands)) = player_hands {
            // (the horse was posed with the trap above; its points are recomputed cheaply here)
            if let Some(g) = self.traps.get(&id) {
                let pts = g.horse_points.clone();
                self.sync_reins(scene, id, Some(hands), &pts);
                // (for the probe: the reins are drawn from where his hands were meant to be)
                self.player.hands_at.held = hands.map(Some);
            }
        }
    }

    /// The player on his feet: walking, aiming, crouched, acting what a scene has him do, getting
    /// in or out of something (`board`), carrying the bale, boxing. Says where his hands are now.
    fn player_on_foot(&mut self, scene: &mut Scene, sim: &Sim, board: Option<BoardView>, carrying: bool, dt: f32) -> Option<[V3; 2]> {
        let p = sim.posing().him;
        // the camera looks down on the player, so the line of fire drops by its pitch
        let elev = (0.04 - sim.looks().pitch).clamp(-1.0, 0.6);
        let mut gait = Gait::on_foot(p.x, p.y.max(footing::at(p.x, p.z, Asker::Feet, Hint::at(p.y)).y), p.z, p.heading, p.phase, p.speed);
        gait.aiming = p.aim_t > 0.0 && board.is_none() && !carrying;
        gait.elev = elev;
        // (a man in the middle of a gesture or sat down has put the gun away; BOXING HOOK:
        // nothing in his hands unless he has drawn a gun)
        gait.armed = board.is_none() && !carrying && !self.story_unarmed && !crate::fight::of(sim).fists && (p.perf.gesture == 0 && p.perf.pose == 0 || p.aim_t > 0.0);
        gait.weapon = p.weapon;
        gait.dead = p.dead;
        // STEALTH HOOK: crouched (not while swimming: then he is low in the water)
        gait.sneak = if p.moves.crouch && !p.moves.swim { 1.0 } else { 0.0 };
        gait.look = (wrap_angle_euclid(sim.looks().yaw - p.heading), elev);
        // (AN3: his head and shoulders ahead of his hips into a turn; not with that rule off)
        gait.turning = if crate::compare::on(crate::compare::Rule::Turn) { p.moves.turn } else { 0.0 };
        gait.t = self.time;
        gait.near = self.cam_near(v3(p.x, p.y, p.z));
        // STORY HOOK: how a scene has Ladjo act (`gesture.rs`)
        // (on the move a gesture waits until he is still, unless it is one done
        // walking: `pose_human`)
        gait.perf = p.perf;
        // (sat down and got up eased: `seat_fade`)
        let sit = if board.is_none() && p.speed < 0.1 { p.perf.pose } else { 0 };
        seat_fade(&mut gait, &mut self.player, sit, dt);
        if board.is_some() {
            gait.perf.gesture = 0;
        }
        if let Some(b) = board {
            let eased = !b.trap && b.moto.is_none() && crate::compare::on(crate::compare::Rule::Boardease);
            board_pose(&mut gait, &b, eased);
            gait.grip = [crate::gesture::H_OPEN; 2];
            // (`boardease`: as he settles, drawn where he will be sat, `seated_gait` in the car's
            // frame, tipped as it stands, not where the simulation has the seat on the level)
            if let Some(c) = sim.posing().vehicles.iter().find(|c| c.id == b.car).filter(|_| eased && gait.drive > 0.0) {
                let ((o, q), s) = (car_frame(c), seat_local(c.kind));
                let lift = gait.seat - HIP_Y * self.player.scale * gait.shrink;
                let (x, z) = c.local(s.0, s.1);
                let off = o + q * v3(-s.0, lift, s.1) - v3(x, gait.y + lift, z);
                (gait.x, gait.y, gait.z) = (gait.x + off.x * gait.drive, gait.y + off.y * gait.drive, gait.z + off.z * gait.drive);
            }
        }
        // STORY HOOK: an action (`act`, gesture.rs): the whole body, and his head on
        // what he is doing, not where the camera looks
        let acting = crate::gesture::action(p.perf.gesture);
        if acting {
            gait.look = (0.0, 0.0);
            gait.armed = false;
        }
        if carrying && !acting {
            // the bale held in front by its strings, arms long, leaning back against
            // its weight (more as he walks with it)
            gait.hands = Some((crate::gesture::CARRY_HANDS, [1.0, 1.0]));
            gait.duck = -0.05 - 0.05 * (p.speed / 1.4).min(1.0);
            gait.grip = [crate::gesture::H_REINS; 2];
            gait.perf.gesture = 0;
        } else if let Some(b) = crate::boxing::pose_aimed(&crate::fight::of(sim).me, self.time, crate::fight::aim_of_him(sim, self.time, &mut self.player.aimed).as_ref()).filter(|_| board.is_none() && !p.dead && crate::fight::of(sim).fists) {
            // BOXING HOOK: his hands up, the punch he is throwing, a slip, a hit
            gait.boxing = Some(b);
            gait.grip = [crate::gesture::H_FIST; 2];
            gait.hands = Some((b.hands, b.w));
            gait.armed = false;
            gait.aiming = false;
        }
        // (a punch, a slip, a blow taken, a roll: fast on purpose, not blended)
        gait.fast = player_fast(sim);
        if !carrying && board.is_none() {
            guard_follow(&mut self.player, &mut gait, dt);
        }
        pose_figure(scene, &mut self.player, &gait, dt);
        // MOVES HOOK: sprint, jump and rolls over the walk (render/moves.rs)
        if board.is_none() && !p.dead {
            moves::pose(scene, &mut self.player, &mut self.moves_gfx, p, (gait.x, gait.y, gait.z, gait.heading), dt);
        }
        // what jumped since the last frame blended out, the moves' layer with the rest
        settle_figure(scene, &mut self.player, &gait, dt);
        // (on foot: how far he is drawn from where he is, and where on the screen)
        if let Some(r) = scene.get(self.player.root).map(|n| (n.pos, n.rot)).filter(|_| board.is_none()) {
            let head = self.player.head.map_or(r.0, |h| world_point(scene, h, self.player.root, V3::zeros()));
            self.drift.add(r, (v3(p.x, p.y, p.z), p.heading), head, sim.view);
        }
        // (where his hands are now: the rope he takes up, the bale between them)
        let hands_at = self.hands_now(scene);
        if carrying {
            self.hang_bale(scene, p.speed);
        }
        hands_at
    }
}

/// A figure as drawn this frame, for the tests of how movement looks (`app/tests/feel.rs`).
#[cfg(test)]
pub(crate) struct Drawn {
    /// the root in the world: where he is drawn and which way he faces
    pub(crate) at: V3,
    pub(crate) turn: UnitQuaternion<f32>,
    /// each joint's turn in its parent
    pub(crate) joints: Vec<(&'static str, UnitQuaternion<f32>)>,
    /// the feet (left, right) and the head, in the world
    pub(crate) feet: [V3; 2],
    pub(crate) head: V3,
    /// the lowest point of the soles of his feet, in the world (`soles`)
    pub(crate) sole: f32,
    /// how far his head is turned from the way his hips face, radians, left positive
    pub(crate) head_yaw: f32,
}

#[cfg(test)]
impl Render {
    /// The player (`None`) or one of the people as drawn this frame.
    pub(crate) fn drawn(&self, scene: &Scene, who: Option<u32>) -> Option<Drawn> {
        let g = match who {
            None => &self.player,
            Some(id) => self.humans.get(&id)?,
        };
        let r = scene.get(g.root)?;
        let q = |h: H| scene.get(h).map_or(UnitQuaternion::identity(), |n| n.rot);
        let mut joints = vec![("pelvis", q(g.body))];
        const SIDE: [[&str; 7]; 2] = [["thigh_l", "shin_l", "upper_l", "fore_l", "foot_l", "toe_l", "clav_l"], ["thigh_r", "shin_r", "upper_r", "fore_r", "foot_r", "toe_r", "clav_r"]];
        for k in 0..2 {
            joints.extend([(SIDE[k][0], q(g.leg[k])), (SIDE[k][1], q(g.shin[k])), (SIDE[k][2], q(g.arm[k])), (SIDE[k][3], q(g.fore[k]))]);
            if let Some(t) = &g.trunk {
                joints.extend([(SIDE[k][4], q(t.foot[k])), (SIDE[k][5], q(t.toe[k])), (SIDE[k][6], q(t.clav[k]))]);
            }
        }
        if let Some(t) = &g.trunk {
            joints.extend(BACK.iter().zip(t.back).map(|(n, h)| (*n, q(h))));
        }
        if let Some(h) = g.head {
            joints.push(("head", q(h)));
        }
        let foot = |k: usize| match &g.trunk {
            Some(t) => world_point(scene, t.foot[k], g.root, V3::zeros()),
            None => world_point(scene, g.shin[k], g.root, v3(0.0, -crate::models::FOOT, 0.0)),
        };
        let head = g.head.map_or(r.pos, |h| world_point(scene, h, g.root, V3::zeros()));
        let sole = soles(scene, g).iter().flatten().map(|s| (r.pos + r.rot * r.scale.component_mul(s)).y).fold(f32::MAX, f32::min);
        let head_yaw = g.head.map_or(0.0, |h| {
            let f = under_root(scene, h, g.root).1 * V3::z();
            f.x.atan2(f.z)
        });
        Some(Drawn { at: r.pos, turn: r.rot, joints, feet: [foot(0), foot(1)], head, sole, head_yaw })
    }
}
