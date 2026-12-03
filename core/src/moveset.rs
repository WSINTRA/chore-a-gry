//! His moves (`sim/moves.rs`: sprint, jump, roll, the simulation's own) in the app shell: the
//! harness's handle on them, `rush`, `way` and the moves' snapshot fields.
use crate::feature::{Cx, Feature, StoryView};
use crate::sim::Sim;

/// The moveset in the app shell (`feature::Feature`).
/// (`goto wall` and `goto open` are the shell's `goto`, which asks `Sim::wall_stand` and
/// `Sim::open_stand` here; the keys and the HUD's breath are the shell's input and HUD.)
#[derive(Default)]
pub(crate) struct Moveset {
    /// The last `way` asked for, as the snapshot's `way`.
    way: String,
}

/// The snapshot fields of `Sim::moves_snapshot` (harness/docs/moves.md).
const SNAPSHOT_KEYS: &[&str] = &["move", "stamina", "blown", "air_h", "jump_peak", "land", "on", "dodge", "roll_dist", "roll_side", "fov", "ahead", "way"];

impl Feature for Moveset {
    fn name(&self) -> &'static str {
        "moves"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["rush", "way"]
    }

    fn command(&mut self, cx: &mut Cx, line: &str, args: &[&str]) {
        let a: Vec<f32> = args.iter().filter_map(|v| v.parse().ok()).collect();
        if line.split_whitespace().next() == Some("way") {
            // `way <x0> <z0> <x1> <z1> [r]`: the snapshot's `way` is the points, `x,z;x,z;...`
            // ("none" when there is no way within reach)
            self.way = match (a.len() >= 4).then(|| cx.sim.clear_way((a[0], a[1]), (a[2], a[3]), a.get(4).copied().unwrap_or(0.45))).flatten() {
                Some(pts) => pts.iter().map(|p| format!("{:.1},{:.1}", p.0, p.1)).collect::<Vec<_>>().join(";"),
                None => "none".into(),
            };
            return;
        }
        cx.sim.rush(a.first().copied().unwrap_or(18.0), a.get(1).copied().unwrap_or(12.0));
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        format!("{},\"way\":\"{}\"", sim.moves_snapshot(), self.way)
    }
}
