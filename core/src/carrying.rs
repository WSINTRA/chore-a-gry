//! What the townsfolk carry and push (`sim/carry.rs`: the simulation's own) in the app shell:
//! the harness's handle on it, `folkwalk` and the `gear_*` snapshot fields.
use crate::feature::{Cx, Feature, StoryView};
use crate::footing::{self, Asker, Hint};
use crate::sim::{FolkId, HKind, Human, Known, Look, Sim, gear_at};
use crate::roads::on_carriageway;

/// The harness's side of it (harness/docs/game.md): `folkwalk` sends one of the townsfolk
/// walking at the player, and the snapshot tells how near what she carries comes to him and to
/// anybody else, and whether she took it into the road.
#[derive(Default)]
pub(crate) struct Carrying {
    /// The one sent walking, and where to.
    walker: Option<(u32, (f32, f32))>,
    /// How near she has come to it.
    nearest: f32,
    /// Whether she (or what she carries) has been on a carriageway on her way there.
    road: bool,
    /// The deepest anything carried has gone into anybody since the last `folkwalk`.
    worst: f32,
    /// Frames before that counts: the one put down has had a step to find her feet.
    settle: u8,
}

const SNAPSHOT_KEYS: &[&str] = &["gear_gap", "gear_overlap", "gear_rock", "gear_speed", "gear_wait", "gear_to", "gear_road"];

/// Is somebody, or what they carry, on a carriageway?
fn on_road(w: &Human) -> bool {
    on_carriageway(w.x, w.z) || gear_at(w.look, w.x, w.z, w.heading).is_some_and(|c| c.discs().iter().any(|d| on_carriageway(d.0, d.1)))
}

impl Feature for Carrying {
    fn name(&self) -> &'static str {
        "carry"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["folkwalk"]
    }

    /// `folkwalk <name|0-5> <ahead> <right> <to ahead> <to right>`: one of the townsfolk put down
    /// `ahead` m in front of the player and `right` m to his right (by his heading), walking to a
    /// point given the same way, and then on her own way.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let what = args.first().copied().unwrap_or("mum");
        let k = FolkId::by_name(what).unwrap_or(FolkId::Mum);
        let a: Vec<f32> = args.iter().skip(1).filter_map(|v| v.parse().ok()).collect();
        let g = |i: usize, d: f32| a.get(i).copied().unwrap_or(d);
        let s = &mut *cx.sim;
        let (h, px, pz) = (s.him().heading, s.him().x, s.him().z);
        let at = |ahead: f32, right: f32| (px + h.sin() * ahead - h.cos() * right, pz + h.cos() * ahead + h.sin() * right);
        let (from, to) = (at(g(0, 8.0), g(1, 0.0)), at(g(2, -6.0), g(3, 0.0)));
        let i = s.spawn_human(HKind::Ped, from.0, from.1);
        let w = &mut s.rig().people[i];
        w.look = Look::Folk(k, 3);
        w.heading = (to.0 - from.0).atan2(to.1 - from.1);
        w.y = footing::at(from.0, from.1, Asker::Walker, Hint::NONE).y;
        w.node = None;
        (w.tx, w.tz) = to;
        self.walker = Some((w.id, to));
        self.nearest = (to.0 - from.0).hypot(to.1 - from.1);
        self.road = false;
        self.worst = 0.0;
        self.settle = 2;
    }

    fn frame(&mut self, cx: &mut Cx) {
        let s = &*cx.sim;
        if self.settle > 0 {
            self.settle -= 1;
        } else {
            self.worst = self.worst.max(s.gear_overlap(s.him().x, s.him().z, 40.0));
        }
        let Some((id, to)) = self.walker else { return };
        match s.people().iter().find(|h| h.id == id) {
            Some(w) => {
                // (on the way there: from then on she is on her own way, which crosses roads)
                if self.nearest > 1.5 {
                    self.road |= on_road(w);
                }
                self.nearest = self.nearest.min((w.x - to.0).hypot(w.z - to.1));
            }
            None => self.walker = None,
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        let w = self.walker.and_then(|(id, _)| sim.people().iter().find(|h| h.id == id));
        let (speed, wait, rock) = w.map_or((-1.0, 0.0, 0.0), |w| (w.speed, w.give.wait, w.give.rock));
        let to = if w.is_some() { self.nearest } else { -1.0 };
        format!(
            ",\"gear_gap\":{:.3},\"gear_overlap\":{:.3},\"gear_rock\":{:.2},\"gear_speed\":{:.2},\"gear_wait\":{:.2},\"gear_to\":{:.2},\"gear_road\":{}",
            sim.gear_gap(),
            self.worst,
            rock,
            speed,
            wait,
            to,
            self.road
        )
    }
}
