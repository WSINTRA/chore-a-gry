//! The harness's show of a trotting match's animations without a match (harness/docs/trot.md,
//! scenario `race-anim`): a second trap kept abreast of his own, driven by a townsman, going as
//! he goes (his keys and, in the match's trot, his pace and his break: `sim::TrapHeld`), so that
//! both drivers' bodies can be seen at each pace (`render/drive.rs`, the rule `drive`); and two
//! townsmen stood facing each other, each made to play one of the match's gestures from its
//! start at the same moment (`gesture/matchday.rs`), with a camera on them.
//!
//! Nothing here runs until a harness command asks: its state is kept with the world (`sim::Parts`)
//! because its step hands his trap's pace to the other before the cars are moved.
use crate::feature::{Cx, Feature, StoryView};
use crate::footing::{self, Asker, Hint};
use crate::gesture::{Perform, APART, GESTURES};
use crate::math::v3;
use crate::sim::{BoxAct, Car, CarKind, Driver, HKind, Held, Human, Input, Known, Mine, Phase, Shot, Sim, Step, TrapHeld};

/// The show's state.
#[derive(Default)]
pub(crate) struct TrotShow {
    /// The trap kept abreast of his, metres to his right (to his left under 0), and what its
    /// driver does on the box (a gesture and its seconds; 0 none).
    pair: Option<(Mine<Car>, f32)>,
    box_act: (u8, f32),
    /// The two men, the gesture each plays and the seconds since they started; whether a camera
    /// is on them (its bearing from the first man's left, degrees, metres off, its height).
    men: Option<Men>,
}

struct Men {
    who: [Mine<Human>; 2],
    gesture: [u8; 2],
    t: f32,
    cam: Option<(f32, f32, f32)>,
}

/// To read.
fn of(s: &dyn Known) -> Option<&TrotShow> {
    s.parts().get::<TrotShow>()
}

/// To change.
fn mine(s: &mut Sim) -> &mut TrotShow {
    s.parts.own()
}

/// Its step (`app::systems::STEPS`): after the match's (`trotting.rs`), which fills his trap's
/// held pace, and before the cars are moved.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Player, |s, _: &Input, dt| step(s, dt))];

fn step(s: &mut Sim, dt: f32) {
    let Some(show) = of(s) else { return };
    let (pair, men) = (show.pair, show.men.as_ref().map(|m| (m.who, m.gesture, m.t + dt)));
    if let Some((car, right)) = pair {
        keep_abreast(s, car, right, dt);
    }
    if let Some((who, gesture, t)) = men {
        for k in 0..2 {
            let look = feet(s, who[1 - k]).map(|(x, y, z)| [x, y + 1.6, z]);
            s.acting.set_perf(who[k].id(), Perform { gesture: gesture[k], gesture_t: t, look, ..Default::default() });
        }
        if let Some(m) = mine(s).men.as_mut() {
            m.t = t;
        }
    }
}

/// Where somebody brought in stands (his feet).
fn feet(s: &dyn Known, m: Mine<Human>) -> Option<(f32, f32, f32)> {
    s.people().iter().find(|h| h.id == m.id()).map(|h| (h.x, h.y, h.z))
}

/// The other trap kept level with his, `right` metres to his side: his keys (Shift, Space, the
/// reins), his pace (and a match's held pace, his break with it), steered to the place beside him.
fn keep_abreast(s: &mut Sim, car: Mine<Car>, right: f32, dt: f32) {
    let Some(me) = s.his_car().filter(|c| c.is_trap()) else { return };
    let (mh, mv, id, push, hb, th) = (me.h, me.fwd(), me.id, me.push, me.hb, me.throttle);
    let (tx, tz) = me.local(right, 0.0);
    let (ax, az) = me.local(right, 6.0 + mv.max(0.0) * 0.6);
    let held = s.parts().get::<TrapHeld>().and_then(|t| t.by.iter().find(|b| b.id == id)).copied();
    let act = of(s).map_or((0, 0.0), |o| o.box_act);
    let Some(c) = s.mine(car) else { return };
    let pid = c.id;
    let (fx, fz) = (mh.sin(), mh.cos());
    let behind = (tx - c.x) * fx + (tz - c.z) * fz;
    let err = crate::math::wrap_angle((ax - c.x).atan2(az - c.z) - c.h);
    let pace = (mv + behind * 0.8).max(0.0);
    c.steer = (err * 2.2).clamp(-1.0, 1.0);
    c.push = push;
    c.hb = hb || (mv < 0.3 && pace < 0.3);
    c.throttle = if th > 0.0 || pace > 0.4 { 1.0 } else if c.fwd() > 0.4 { -1.0 } else { 0.0 };
    c.pace = pace.max(0.2);
    if let Some(h) = held {
        s.trap_held().by.push(Held { id: pid, pace: (h.pace + behind * 0.8).max(0.0), ..h });
    }
    let show = mine(s);
    if show.box_act.0 != 0 {
        show.box_act.1 += dt;
    }
    let by = &mut s.box_acts().by;
    by.retain(|a| a.id != pid);
    if act.0 != 0 {
        by.push(BoxAct { id: pid, gesture: act.0, t: act.1 });
    }
}

/// The shell's side of it.
#[derive(Default)]
pub(crate) struct Show;

const SNAPSHOT_KEYS: &[&str] = &["drive", "drive_pair", "pair_gap", "men_t"];

impl Feature for Show {
    fn name(&self) -> &'static str {
        "trotshow"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["trotshow"]
    }

    /// `trotshow pair [right]`: a trap beside his, `right` metres to his right (3.2; under 0 his
    /// left), its driver a townsman, kept level with him and going as he goes; `trotshow pair
    /// act <gesture>`: its driver makes a gesture on the box (`winarm`, `losenod`); `trotshow
    /// pair off`. `trotshow men <gesture> <gesture> [ahead]`: two townsmen stood facing each
    /// other `gesture::APART` apart, across his way `ahead` metres in front of him (4), the
    /// first on his left, each playing his gesture from its start together; `trotshow men again`
    /// plays them again; `trotshow men cam <deg> <dist> <height>` a camera on them (0 square on
    /// from his side, 90 over the second man's shoulder at the first), `cam off`; `trotshow men off`.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let s = &mut *cx.sim;
        let num = |i: usize, d: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
        let gesture = |w: &str| GESTURES.iter().position(|g| *g == w).map(|i| i as u8);
        match args {
            ["pair", "off"] => {
                if let Some((car, _)) = mine(s).pair.take() {
                    s.box_acts().by.retain(|a| a.id != car.id());
                    s.send_off(car);
                }
            }
            ["pair", "act", g] => mine(s).box_act = (gesture(g).unwrap_or(0), 0.0),
            ["pair", ..] => {
                let Some((x, z, h)) = s.his_car().filter(|c| c.is_trap()).map(|c| (c.local(num(1, 3.2), 0.0), c.h)).map(|((x, z), h)| (x, z, h)) else {
                    crate::js::error("trotshow pair: he is not on a trap");
                    return;
                };
                if let Some((old, _)) = mine(s).pair.take() {
                    s.send_off(old);
                }
                let car = s.bring_car(CarKind::Trap, x, z, h, 3);
                if let Some(c) = s.mine(car) {
                    c.driver = Driver::Ai;
                    c.pristine = false;
                }
                mine(s).pair = Some((car, num(1, 3.2)));
            }
            ["men", "off"] => {
                if let Some(m) = mine(s).men.take() {
                    for w in m.who {
                        s.acting.set_perf(w.id(), Perform::default());
                        s.send_off(w);
                    }
                }
            }
            ["men", "again"] => {
                if let Some(m) = mine(s).men.as_mut() {
                    m.t = 0.0;
                }
            }
            ["men", "cam", "off"] => {
                if let Some(m) = mine(s).men.as_mut() {
                    m.cam = None;
                }
            }
            ["men", "cam", ..] => {
                if let Some(m) = mine(s).men.as_mut() {
                    m.cam = Some((num(2, 0.0), num(3, 3.0), num(4, 1.4)));
                }
            }
            ["men", a, b, ..] => {
                let (Some(ga), Some(gb)) = (gesture(a), gesture(b)) else {
                    crate::js::error(&format!("trotshow men: no gesture {a} or {b} ({})", GESTURES.join(" ")));
                    return;
                };
                if let Some(m) = mine(s).men.take() {
                    for w in m.who {
                        s.acting.set_perf(w.id(), Perform::default());
                        s.send_off(w);
                    }
                }
                let me = s.him();
                let (fx, fz) = (me.heading.sin(), me.heading.cos());
                let (rx, rz) = (-fz, fx);
                let ahead = num(3, 4.0);
                let (cx_, cz_) = (me.x + fx * ahead, me.z + fz * ahead);
                let mut who = vec![];
                for (k, side) in [-0.5f32, 0.5].into_iter().enumerate() {
                    let (x, z) = (cx_ + rx * side * APART, cz_ + rz * side * APART);
                    let m = s.bring_person(HKind::Ped, x, z);
                    if let Some(h) = s.mine(m) {
                        h.actor = true;
                        // (two men to tell apart: an old lad and a workman)
                        h.look = HKind::Ped.wear([4, 7][k]);
                        // (each facing the other: the first, on his left, faces his right)
                        h.heading = if k == 0 { rx.atan2(rz) } else { (-rx).atan2(-rz) };
                        h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                    }
                    who.push(m);
                }
                mine(s).men = Some(Men { who: [who[0], who[1]], gesture: [ga, gb], t: 0.0, cam: None });
            }
            _ => crate::js::error("trotshow pair [right] | pair act <gesture> | pair off | men <gesture> <gesture> [ahead] | men again | men cam <deg> <dist> <height> | men cam off | men off"),
        }
    }

    /// The camera on the two men, if asked for.
    fn frame(&mut self, cx: &mut Cx) {
        let s = &mut *cx.sim;
        let Some((who, (deg, dist, height))) = of(s).and_then(|o| o.men.as_ref()).and_then(|m| m.cam.map(|c| (m.who, c))) else { return };
        let (Some(a), Some(b)) = (feet(s, who[0]), feet(s, who[1])) else { return };
        let mid = v3((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, (a.2 + b.2) * 0.5);
        // (bearing 0: square on to the line between them, from the side he stands)
        let along = (b.0 - a.0).atan2(b.2 - a.2);
        let bearing = along - std::f32::consts::FRAC_PI_2 + deg.to_radians();
        let pos = mid + v3(bearing.sin() * dist, height, bearing.cos() * dist);
        s.frame(Shot { pos, target: mid + v3(0.0, 1.15, 0.0), ..s.shot() });
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        let effort = |c: Option<&Car>| c.filter(|c| c.is_trap()).map_or("", |c| crate::render::drive::effort(c).name());
        let show = of(sim);
        let pair = show.and_then(|o| o.pair).and_then(|(m, _)| sim.car(m.id()));
        let gap = match (sim.his_car(), pair) {
            (Some(me), Some(p)) => (p.x - me.x) * me.h.sin() + (p.z - me.z) * me.h.cos(),
            _ => 0.0,
        };
        format!(
            ",\"drive\":\"{}\",\"drive_pair\":\"{}\",\"pair_gap\":{:.1},\"men_t\":{:.1}",
            effort(sim.his_car()),
            effort(pair),
            gap,
            show.and_then(|o| o.men.as_ref()).map_or(0.0, |m| m.t),
        )
    }
}
