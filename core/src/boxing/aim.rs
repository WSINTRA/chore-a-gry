//! The fist goes to the man (task F4 of `harness/tasks/fight.md`): where the other man's chin
//! and lower ribs are in the thrower's own space, from where each stands, his size and how his
//! own fighting pose holds his trunk and head (`Aim`), and where a punch's hand ends for it
//! (`reach`): on him, a fist's radius short of his surface, and no further than the arm goes.
//! A pose only: who is hit, when and how hard are `contact`'s and `fight.rs`'s, and are not
//! asked here. Nothing of the simulation or the renderer: `fight.rs` says where the two men
//! stand (`Stood`), `boxing::pose_aimed` bends the punch.
//!
//! The body here is the one the renderer draws, worked out again from the same numbers (the
//! back's four pieces and how a lean is shared up them: `render/people.rs`, `pose_trunk`,
//! `pose_head`, `leg_angles`; the joints: `models.rs`); a test beside the probe
//! (`render/animq.rs`) holds the two together.
use super::BoxPose;
use crate::math::{v3, V3};
use crate::models::{ELBOW, FOOT, HAND, HIP_Y, KNEE, NECK, SHOULDER_X, SHOULDER_Y};
use nalgebra::{UnitQuaternion, Vector3};

/// A man's head as a ball, for where a fist meets it: its middle from the neck's joint, in the
/// head's own frame, and its radius (metres at full size); his trunk as a rod from the hips to
/// the top of the back, this thick, with his lower ribs this far up it; and a fist as a ball
/// about the middle of the palm. (The probe measures against the same: `render/animq.rs`.)
pub(crate) const HEAD_MID: (f32, f32, f32) = (0.0, 0.12, 0.012);
pub(crate) const HEAD_R: f32 = 0.105;
/// His own head to the hand of his guard: how far up from the foot of the neck it goes, and
/// how near its middle line a hand may come, metres (the harness has a head of 8.5 cm and a
/// wrist of 3, `harness/animq/measure.mjs`; and the neck worked out here is up to 5 cm from
/// the one drawn when he is leant right in).
const HEAD_UP: f32 = 0.16;
const HAND_OFF: f32 = 0.17;
pub(crate) const TRUNK_R: f32 = 0.12;
pub(crate) const RIBS_UP: f32 = 0.55;
pub(crate) const FIST_R: f32 = 0.045;
/// How far below the level of the fist coming at it his chin is, on that ball (the slope of
/// the way from the ball's middle to the chin).
const CHIN_DOWN: f32 = 0.35;

/// The arm from the shoulder to the middle of the palm, not quite locked.
pub(crate) const ARM: f32 = (ELBOW + HAND) * 0.985;
/// The most a man leans in behind a punch to reach with it, radians, and how far a radian of
/// lean carries his shoulder, metres (about: the shoulder's height over the hips).
const LEAN_IN: f32 = 0.42;
/// Still this short of him with the whole lean, metres, he leans in all the same; this short,
/// half as far.
const SHORT: (f32, f32) = (0.06, 0.18);
/// How far out the shoulder worked out here may be, leant and turned right in behind a punch,
/// from the one drawn, metres: the hand is asked for that much past the arm's reach from it,
/// and the arm drawn goes as far as it has (it was stopping short of a man it could touch).
pub(crate) const SHOULDER_OUT: f32 = 0.03;
const LEAN_CARRIES: f32 = 0.4;

/// The back's four pieces where they turn (the figure's own space, at rest), how a lean, a
/// twist and a tip are shared up them after the pelvis has taken its part of the lean, and the
/// hunch each carries: as `render/people.rs` has them (`BACK_LEAN`, `BACK_YAW`, `BACK_TIP`,
/// `PELVIS_LEAN`, `HUNCH`, `HUNCH_SHOULDERS`) and the figures are built (`assets/hwm.py`).
const BACK_AT: [(f32, f32, f32); 4] = [(0.0, 0.98, -0.025), (0.0, 1.08, -0.03), (0.0, 1.18, -0.035), (0.0, 1.29, -0.04)];
const BACK_LEAN: f32 = 0.15;
const BACK_YAW: [f32; 4] = [0.2, 0.25, 0.3, 0.25];
const BACK_TIP: f32 = 0.25;
const PELVIS_LEAN: f32 = 0.4;
const HUNCH: [f32; 4] = [0.0, 0.03, 0.05, 0.09];
const HUNCH_SHOULDERS: f32 = 0.10;

type Q = UnitQuaternion<f32>;

fn rx(a: f32) -> Q {
    UnitQuaternion::from_axis_angle(&Vector3::x_axis(), a)
}
fn ry(a: f32) -> Q {
    UnitQuaternion::from_axis_angle(&Vector3::y_axis(), a)
}
fn rz(a: f32) -> Q {
    UnitQuaternion::from_axis_angle(&Vector3::z_axis(), a)
}
fn p3(p: (f32, f32, f32)) -> V3 {
    v3(p.0, p.1, p.2)
}

/// How a man's trunk is held: chest forward, turned (left shoulder back positive), tipped to
/// his left, radians; and how much of the forward hunch he carries (`Look::hunch`).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Trunk {
    pub(crate) lean: f32,
    pub(crate) twist: f32,
    pub(crate) side: f32,
    pub(crate) hunch: f32,
}

impl Trunk {
    /// The top of the back as a frame in the figure's own space (where it is, how it is
    /// turned), with the point of the figure at rest that sits at its origin.
    fn chest(&self) -> ((V3, Q), V3) {
        let hip = v3(0.0, HIP_Y, 0.0);
        let qp = rx(self.lean * PELVIS_LEAN);
        let mut f = (hip - qp * hip, qp);
        let mut below = V3::zeros();
        for k in 0..4 {
            let at = p3(BACK_AT[k]);
            let q = rx(self.lean * BACK_LEAN + HUNCH[k] * self.hunch) * ry(self.twist * BACK_YAW[k]) * rz(-self.side * BACK_TIP);
            f = (f.0 + f.1 * (at - below), f.1 * q);
            below = at;
        }
        (f, below)
    }

    /// Where a point of the chest at rest (`p`, the figure's own space) is with the trunk so.
    fn on_chest(&self, p: V3) -> V3 {
        let (f, at) = self.chest();
        f.0 + f.1 * (p - at)
    }

    /// The foot of the neck in the figure's own space: the head goes where it does.
    pub(crate) fn neck(&self) -> V3 {
        self.on_chest(p3(NECK))
    }

    /// A hand of his guard kept off his own head (the figure's own space): the head as a rod
    /// up from the foot of the neck, `HEAD_UP` long, and no hand (its goal is where the wrist
    /// is drawn) within `HAND_OFF` of it; one that is, is put out to that, the way it already
    /// lies from it (forward, if it is in the middle of it). A punch that folds him over his
    /// hips brings his head down onto the hand the book holds by his chin.
    pub(crate) fn off_his_head(&self, hand: V3) -> V3 {
        let neck = self.neck();
        let on = neck + v3(0.0, (hand.y - neck.y).clamp(0.0, HEAD_UP), 0.0);
        let out = hand - on;
        let d = out.norm();
        if d >= HAND_OFF {
            hand
        } else if d < 1e-3 {
            hand + v3(0.0, 0.0, HAND_OFF)
        } else {
            hand + out / d * (HAND_OFF - d)
        }
    }

    /// The shoulder (0 his left, 1 his right) in the figure's own space.
    pub(crate) fn shoulder(&self, k: usize) -> V3 {
        let sx = if k == 0 { 1.0 } else { -1.0 };
        // (the collarbones bring the shoulders round with the hunch)
        self.on_chest(v3(sx * SHOULDER_X, SHOULDER_Y, SHOULDER_X * HUNCH_SHOULDERS * self.hunch))
    }
}

/// How far a fighter's hips are let down by his bent knees and his feet apart (`BoxPose::crouch`,
/// `stance`), metres at full size: his figure's own space is that much lower than his feet
/// (`render/people.rs`, `leg_angles`: the thigh forward by the crouch's angle and the knee
/// bent twice as much, the lead thigh forward and the rear back with the stance).
pub(crate) fn drop(crouch: f32, stance: f32) -> f32 {
    let a = (1.0 - crouch / 0.9).clamp(0.3, 1.0).acos();
    let leg = |off: f32| {
        let (th, kn) = (a + stance * off, 2.0 * a + stance * 0.08);
        KNEE * th.cos() + FOOT * (kn - th).cos()
    };
    (HIP_Y - leg(0.2).max(leg(-0.16))).max(0.0)
}

/// A man as a punch needs him: where his feet are in the world and which way he faces, his
/// size, how his trunk is held, his knees and feet (`BoxPose::crouch`, `stance`) and how his
/// head is turned on his trunk.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stood {
    pub(crate) at: V3,
    pub(crate) heading: f32,
    pub(crate) size: f32,
    pub(crate) trunk: Trunk,
    pub(crate) crouch: f32,
    pub(crate) stance: f32,
    head: Q,
}

impl Stood {
    /// Somebody at `at` facing `heading`, of this size and hunch, in the fighting pose `pose`
    /// (none: stood as he is, hands down).
    pub(crate) fn new(at: V3, heading: f32, size: f32, hunch: f32, pose: Option<&BoxPose>) -> Stood {
        let Some(p) = pose else {
            return Stood { at, heading, size, trunk: Trunk { hunch, ..Trunk::default() }, crouch: 0.0, stance: 0.0, head: Q::identity() };
        };
        let trunk = Trunk { lean: p.lean, twist: p.twist, side: p.side, hunch };
        // (the head hangs from the chest but is kept level and steady over it: all but a fifth
        // of the lean and the twist are taken out again; it goes with the chin tucked and with
        // a blow taken: `render/people.rs`, `pose_head`)
        let head = rx(p.lean) * ry(p.twist) * rz(-p.side) * ry(p.head.0 + p.snap.0 - 0.8 * p.twist) * rx(-p.head.1 - p.snap.1 - 0.8 * p.lean) * rz(p.snap.2);
        Stood { at, heading, size, trunk, crouch: p.crouch, stance: p.stance, head }
    }

    /// Him with his knees and feet as they were when he stood as `was`: a blow has his head
    /// and shoulders at once, his legs a moment later.
    pub(crate) fn on_the_knees_of(self, was: &Stood) -> Stood {
        Stood { crouch: was.crouch, stance: was.stance, ..self }
    }

    /// A point of his own space (feet at the origin, before his knees let him down) in the world.
    fn world(&self, p: V3) -> V3 {
        self.at + ry(self.heading) * ((p - v3(0.0, drop(self.crouch, self.stance), 0.0)) * self.size)
    }

    /// The middle of his head, in the world.
    pub(crate) fn head_mid(&self) -> V3 {
        self.world(self.trunk.on_chest(p3(NECK)) + self.head * p3(HEAD_MID))
    }

    /// The middle of his trunk at the lower ribs, in the world.
    pub(crate) fn ribs_mid(&self) -> V3 {
        let hip = v3(0.0, HIP_Y, 0.0);
        self.world(hip + (self.trunk.on_chest(p3(BACK_AT[3])) - hip) * RIBS_UP)
    }

    /// His trunk as a rod `TRUNK_R` thick, from his hips to where its round top comes to the
    /// foot of his neck (not round his chin), in the world.
    pub(crate) fn rod(&self) -> (V3, V3) {
        let (hip, neck) = (v3(0.0, HIP_Y, 0.0), self.trunk.neck());
        let top = neck - (neck - hip).normalize() * TRUNK_R;
        (self.world(hip), self.world(top))
    }

    /// A shoulder (0 his left, 1 his right), in the world.
    #[cfg(test)]
    pub(crate) fn shoulder(&self, k: usize) -> V3 {
        self.world(self.trunk.shoulder(k))
    }
}

/// Where a punch is thrown: the other man's chin and the front of his lower ribs in the
/// thrower's own space before his knees let him down (his feet at the origin, +x his left, +z
/// ahead, metres at his own size), how much of the punch goes there (1 a man it can reach;
/// falling to 0 for one out of its reach or off to a side, whom it will miss: it keeps the
/// book's line), and the thrower's own hunch (his shoulders are where it puts them).
#[derive(Clone, Copy, Debug)]
pub struct Aim {
    pub(crate) head: V3,
    pub(crate) ribs: V3,
    pub(crate) w: f32,
    pub(crate) hunch: f32,
    /// His body as it is drawn now (after the punch's moment too, when `head` and `ribs` stay
    /// where it met him), in the same space: his trunk as a rod from the hips to the neck, the
    /// middle of his head, and his size against the thrower's (the rule `apart`: `Body`).
    pub(crate) body: Body,
    /// His body as it was where the punch met him (or will): what a punch's end and a shove's
    /// hands are kept out of, so that they do not chase a man it has knocked back.
    pub(crate) met: Body,
}

/// The other man's body in the thrower's own space, for keeping out of it (the rule `apart`).
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub(crate) rod: (V3, V3),
    pub(crate) mid: V3,
    pub(crate) k: f32,
}

impl Body {
    /// `him` in the space of `me` (see `Aim`).
    pub(crate) fn of(me: &Stood, him: &Stood) -> Body {
        let mine = |p: V3| ry(-me.heading) * (p - me.at) / me.size;
        let (p, q) = him.rod();
        Body { rod: (mine(p), mine(q)), mid: mine(him.head_mid()), k: him.size / me.size }
    }

    /// How far `c` is inside him, as a ball of radius `r` (metres; negative: clear of him by
    /// that much), and the way out of him from the part of him it is in.
    pub(crate) fn inside(&self, c: V3, r: f32) -> (f32, V3) {
        let (p, q) = self.rod;
        let pq = q - p;
        let t = ((c - p).dot(&pq) / pq.norm_squared().max(1e-6)).clamp(0.0, 1.0);
        let n = p + pq * t;
        let out = |from: V3, d: V3| d.try_normalize(1e-4).unwrap_or_else(|| v3(-from.x, 0.0, -from.z).try_normalize(1e-4).unwrap_or(v3(0.0, 0.0, -1.0)));
        let trunk = (TRUNK_R * self.k + r - (c - n).norm(), out(n, c - n));
        let head = (HEAD_R * self.k + r - (c - self.mid).norm(), out(self.mid, c - self.mid));
        if trunk.0 >= head.0 { trunk } else { head }
    }

    /// `c` put out of him, a ball of radius `r`, the shortest way (twice over: out of the trunk
    /// may be into the head).
    pub(crate) fn out_of(&self, mut c: V3, r: f32) -> V3 {
        for _ in 0..2 {
            let (d, way) = self.inside(c, r);
            if d > 0.0 {
                c += way * d;
            }
        }
        c
    }

    /// The front of his chest, at the height of his armpits, on the side the thrower stands.
    pub(crate) fn chest(&self) -> V3 {
        let (p, q) = self.rod;
        let c = p + (q - p) * 0.78;
        let flat = v3(-c.x, 0.0, -c.z);
        c + flat / flat.norm().max(1e-3) * (TRUNK_R * self.k)
    }
}

/// The middle of a man's own head in his figure's own space, with his trunk held as `trunk`
/// (the head kept near upright over the neck: `Stood::new`).
pub(crate) fn own_head(trunk: Trunk) -> V3 {
    trunk.neck() + p3(HEAD_MID)
}

impl Aim {
    /// `him` as `me` has him in front of his fists (`w`: how much of the punch goes to him).
    pub(crate) fn of(me: &Stood, him: &Stood, w: f32) -> Aim {
        let mine = |p: V3| ry(-me.heading) * (p - me.at) / me.size;
        let k = him.size / me.size;
        // his chin: on the ball of his head, on the side the fist comes from and below it
        let mid = mine(him.head_mid());
        let from = v3(0.0, SHOULDER_Y, 0.1) - mid;
        let dir = from / from.norm().max(1e-3) - v3(0.0, CHIN_DOWN, 0.0);
        let head = mid + dir / dir.norm().max(1e-3) * (HEAD_R * k);
        // his ribs' front: his surface on the side the thrower stands
        let mid = mine(him.ribs_mid());
        let flat = v3(-mid.x, 0.0, -mid.z);
        let ribs = mid + flat / flat.norm().max(1e-3) * (TRUNK_R * k);
        Aim { head, ribs, w: w.clamp(0.0, 1.0), hunch: me.trunk.hunch, body: Body::of(me, him), met: Body::of(me, him) }
    }

    /// The same, with his body as he stands `now` (the punch's points as they were).
    pub(crate) fn now(self, me: &Stood, now: &Stood) -> Aim {
        Aim { body: Body::of(me, now), ..self }
    }
}

/// How much further forward a man leans to get a fist to `target` (his figure's own space)
/// from the shoulder `k` of a trunk held as `trunk`: nothing if the arm reaches, no more than
/// a man leans in behind a punch, and less than that for a man it would still not reach.
pub(crate) fn lean_in(target: V3, trunk: Trunk, k: usize) -> f32 {
    let mut more = 0.0f32;
    for _ in 0..3 {
        let short = (target - Trunk { lean: trunk.lean + more, ..trunk }.shoulder(k)).norm() - FIST_R - ARM;
        more = (more + short / LEAN_CARRIES).clamp(0.0, LEAN_IN);
    }
    // (a man it would still not reach is not thrown at with the whole of his weight: half the
    // lean for one well short)
    let short = (target - Trunk { lean: trunk.lean + more, ..trunk }.shoulder(k)).norm() - FIST_R - ARM - SHOULDER_OUT;
    more * (1.0 - 0.5 * crate::math::smooth01(((short - SHORT.0) / (SHORT.1 - SHORT.0)).clamp(0.0, 1.0)))
}

/// Where a punch's hand ends (the middle of the palm, the figure's own space): with nobody to
/// throw it at, the book's goal; else on the line from the `shoulder` to the `aim` point, a
/// fist's radius short of it (on his surface, not inside it), and never further than the
/// `arm` reaches.
pub(crate) fn reach(goal_book: V3, aim: Option<V3>, shoulder: V3, arm: f32) -> V3 {
    let Some(aim) = aim else { return goal_book };
    let to = aim - shoulder;
    let d = to.norm();
    if d < 1e-3 {
        return goal_book;
    }
    shoulder + to / d * (d - FIST_R).clamp(0.0, arm)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn stood(z: f32, size: f32) -> Stood {
        Stood::new(v3(0.0, 0.0, z), PI, size, 0.5, None)
    }

    /// The big lad and a short man are each hit where their own chin is: the aim's head is as
    /// much higher for the taller as he is taller, and a punch ends a fist short of each.
    #[test]
    fn the_big_lad_and_a_short_man_are_each_hit_where_their_own_chin_is() {
        let me = Stood::new(V3::zeros(), 0.0, 1.0, 1.0, None);
        let (short, big) = (stood(1.0, 0.92), stood(1.0, 1.08));
        let (a, b) = (Aim::of(&me, &short, 1.0), Aim::of(&me, &big, 1.0));
        for (aim, him) in [(a, &short), (b, &big)] {
            // on the ball of his own head, its lower front, whatever his height
            let mid = him.head_mid();
            assert!(((aim.head - mid).norm() - HEAD_R * him.size).abs() < 1e-4, "on his head");
            assert!(aim.head.y < mid.y - 0.02 && aim.head.z < mid.z - 0.06, "its lower front: {:?} of {mid:?}", aim.head);
            assert!((mid.y - (NECK.1 + HEAD_MID.1) * him.size).abs() < 0.03, "at his own height: {}", mid.y);
            let sh = Trunk { hunch: 1.0, ..Trunk::default() }.shoulder(0);
            let hand = reach(v3(0.03, 1.46, 0.98), Some(aim.head), sh, 2.0);
            assert!(((aim.head - hand).norm() - FIST_R).abs() < 1e-4, "a fist's radius short of his chin");
            assert!((hand - sh).norm() < (aim.head - sh).norm(), "on the near side of it");
            assert!((hand - mid).norm() > HEAD_R * him.size + FIST_R - 0.012, "not inside his head: {}", (hand - mid).norm());
        }
        assert!(b.head.y - a.head.y > 0.2, "the big lad's chin is higher: {} against {}", b.head.y, a.head.y);
        assert!(b.ribs.y - a.ribs.y > 0.1 && (0.95..1.25).contains(&a.ribs.y), "and his ribs: {} against {}", b.ribs.y, a.ribs.y);
        // he faces the thrower a metre off: the front of his ribs is nearer than his middle
        assert!(a.ribs.x.abs() < 0.02 && (1.0 - a.ribs.z - TRUNK_R * 0.92).abs() < 0.06, "the front of his ribs: {:?}", a.ribs);
        // a taller thrower has the same man lower in his own space
        let tall = Stood::new(V3::zeros(), 0.0, 1.08, 1.0, None);
        assert!(Aim::of(&tall, &short, 1.0).head.y < a.head.y - 0.1);
    }

    /// A man who slips has moved his head, one who ducks has lowered it.
    #[test]
    fn a_man_who_slips_or_ducks_has_moved_his_head() {
        let me = Stood::new(V3::zeros(), 0.0, 1.0, 1.0, None);
        let mut him = stood(1.0, 1.0);
        let up = Aim::of(&me, &him, 1.0).head;
        // (to his left is the thrower's right: -x)
        him.trunk.side = 0.36;
        let slipped = Aim::of(&me, &him, 1.0).head;
        assert!(slipped.x < up.x - 0.1, "slipped to his left: {slipped:?} from {up:?}");
        him.trunk.side = 0.0;
        him.crouch = 0.3;
        him.trunk.lean = 0.4;
        let ducked = Aim::of(&me, &him, 1.0).head;
        assert!(ducked.y < up.y - 0.2 && ducked.z < up.z - 0.1, "ducked: {ducked:?} from {up:?}");
        assert!(drop(0.035, 1.0) > 0.02 && drop(0.035, 1.0) < 0.09 && drop(0.0, 0.0) < 1e-4);
    }

    /// With nobody to throw at the hand goes where the book says; an aim point out of the
    /// arm's reach is reached for and no more; and a man leans in for what the arm cannot
    /// reach, as far as a man leans.
    #[test]
    fn a_punch_goes_no_further_than_the_arm_and_the_lean_behind_it() {
        let book = v3(0.03, 1.46, 0.98);
        let t = Trunk { hunch: 1.0, ..Trunk::default() };
        let sh = t.shoulder(0);
        assert_eq!(reach(book, None, sh, ARM), book);
        let far = v3(0.0, 1.5, 2.0);
        let hand = reach(book, Some(far), sh, ARM);
        assert!(((hand - sh).norm() - ARM).abs() < 1e-4, "the arm's length and no more");
        assert!((far - hand).normalize().dot(&(far - sh).normalize()) > 0.999, "along the line to him");
        // near enough: no lean; a little too far: just enough; far too far: the most
        assert_eq!(lean_in(sh + v3(0.0, 0.0, 0.5), t, 0), 0.0);
        let near = sh + v3(0.0, 0.05, ARM + FIST_R + 0.06);
        let more = lean_in(near, t, 0);
        assert!(more > 0.05 && more < LEAN_IN, "leans in {more}");
        let reached = (near - Trunk { lean: more, ..t }.shoulder(0)).norm() - FIST_R - ARM;
        assert!(reached.abs() < 0.02, "and then reaches it: {reached}");
        assert_eq!(lean_in(far, t, 0), LEAN_IN * 0.5, "half of it for one he cannot reach");
        // a lean carries the shoulder forward, a twist takes the left one back
        assert!(Trunk { lean: 0.3, ..t }.shoulder(0).z > sh.z + 0.08);
        assert!(Trunk { twist: 0.5, ..t }.shoulder(0).z < sh.z - 0.05);
    }
}
