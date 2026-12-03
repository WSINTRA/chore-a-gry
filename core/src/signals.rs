//! The traffic signals and level crossings in the shell: the `crossing` command and the
//! snapshot fields. What they show, and when, is `roads::signals`, re-exported here.
pub use crate::roads::signals::*;
use crate::roads::{self, dist};
use crate::sim::Known;

// ---------------------------------------------------------------------------------------------
// The harness's handle on them

const SNAPSHOT_KEYS: &[&str] = &["signal", "signal_dist", "crossing", "crossing_dist", "crossing_boom", "crossings_closed_cars"];

/// The signals and level crossings in the shell (`feature.rs`): the `crossing` command and the
/// snapshot fields (harness/docs/game.md).
pub(crate) struct Lights;

impl crate::feature::Feature for Lights {
    fn name(&self) -> &'static str {
        "lights"
    }
    fn commands(&self) -> &'static [&'static str] {
        &["crossing"]
    }
    /// `crossing [seconds]`: the level crossing nearest the player (within 2 km) goes through a
    /// closing as for a train, its booms held down that long (25 s); `crossing open` opens it.
    fn command(&mut self, cx: &mut crate::feature::Cx, line: &str, args: &[&str]) {
        let s = &mut *cx.sim;
        let Some((k, _)) = nearest_crossing([s.him().x, s.him().z], 2000.0) else {
            crate::js::error(&format!("no level crossing within 2 km: \"{line}\""));
            return;
        };
        if args.first() == Some(&"open") {
            s.closings.open(k);
        } else {
            let hold = args.first().and_then(|a| a.parse::<f32>().ok()).unwrap_or(25.0);
            s.closings.close(k, s.time, hold);
        }
    }
    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }
    /// `signal`: what the head nearest the player shows (within 80 m; "" if none) and how far it
    /// is; `crossing`: the nearest level crossing's phase within 400 m (`open`, `amber`,
    /// `lights`, `moving`, `down`; "" if none), how far, how far down its booms are; and
    /// `crossings_closed_cars`: the cars stood still within 40 m of it while it is closed.
    fn snapshot(&self, sim: &crate::sim::Sim, _story: &dyn crate::feature::StoryView) -> String {
        let p = [sim.him().x, sim.him().z];
        let n = roads::net();
        let (sig, sd) = nearest_head(p, 80.0).map_or(("", -1.0), |h| (aspect(n, h.node, h.group, sim.time).key(), dist(h.q, p)));
        let (cr, cd, boom, stood) = nearest_crossing(p, 400.0).map_or(("", -1.0, 0.0, 0), |(k, d)| {
            let ph = sim.closings.phase(k, sim.time);
            let at = crossings()[k].at;
            let stood = if ph.closed { sim.cars().iter().filter(|c| c.driver == crate::sim::Driver::Ai && c.speed() < 0.3 && dist([c.x, c.z], at) < 40.0).count() } else { 0 };
            (ph.key(), d, ph.boom, stood)
        });
        format!(",\"signal\":\"{sig}\",\"signal_dist\":{sd:.1},\"crossing\":\"{cr}\",\"crossing_dist\":{cd:.1},\"crossing_boom\":{boom:.2},\"crossings_closed_cars\":{stood}")
    }
}

