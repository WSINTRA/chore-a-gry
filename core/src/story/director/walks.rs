//! Tests' helper: every staged walk of the story (a cut's `move`) looked at on the town as built,
//! from where that cast member stands when the cut begins, or where their last `move` in it
//! sent them, to its mark. The walker of a cut steps straight at the mark (`cut.rs`,
//! `move_actors`): a walk with something solid across its line treads on the spot against it.
//! The test `every_staged_walk_has_a_clear_way` holds the count of these to its list, and the
//! story pipeline prints them (`story::tests::story_pipeline`).
use super::*;

/// What is wrong with a staged walk.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Fault {
    /// Something solid lies across the straight line to the mark; a way round it exists.
    Blocked,
    /// No way to the mark at all (`Sim::clear_way`): the mark is inside something, or shut off.
    Unroutable,
}

/// A staged walk with a fault: the scene's file and the `move`'s line, who, to which mark, and
/// what is in the way.
#[derive(Clone, Debug)]
pub(crate) struct Walk {
    pub(crate) file: String,
    pub(crate) line: usize,
    pub(crate) cast: String,
    pub(crate) mark: String,
    pub(crate) fault: Fault,
    pub(crate) by: String,
}

impl std::fmt::Display for Walk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let what = match self.fault {
            Fault::Blocked => "blocked",
            Fault::Unroutable => "unroutable",
        };
        write!(f, "{}:{} {} to {}: {what}{}", self.file, self.line, self.cast, self.mark, if self.by.is_empty() { String::new() } else { format!(" ({})", self.by) })
    }
}

/// A walker's half width (as `move_actors` pushes them out of solids).
const R: f32 = 0.3;

/// The first solid thing on the straight line from `a` to `b`, for a walker, but within half a
/// metre of either end (one may stand hard up against a wall, and a mark may be in a doorway).
fn across(sim: &Sim, a: (f32, f32), b: (f32, f32)) -> Option<(f32, f32)> {
    let d = (b.0 - a.0).hypot(b.1 - a.1);
    let n = (d / 0.2).ceil() as usize;
    (1..n).map(|k| k as f32 * d / n as f32).filter(|s| *s > 0.5 && *s < d - 0.5).map(|s| (a.0 + (b.0 - a.0) * s / d, a.1 + (b.1 - a.1) * s / d)).find(|p| sim.world().blocked(p.0, p.1, R))
}

/// Every staged walk of these scenes (all, if empty) that is blocked or has no way.
pub(crate) fn staged_walks(only: &[&str]) -> Vec<Walk> {
    let mut out = vec![];
    for sc in story().scenes.iter().filter(|s| only.is_empty() || only.contains(&s.id.as_str())) {
        for st in &sc.stages {
            let Verb::Cut { cut } = &st.verb else { continue };
            let Some(c) = sc.cut(cut) else { continue };
            if !c.events.iter().any(|e| matches!(e.ev, Ev::Move { .. })) {
                continue;
            }
            let mut sim = Sim::new(20261);
            let mut d = Director::default();
            if !d.jump(&mut sim.cued(), &sc.id, Some(&st.id), false) {
                continue;
            }
            d.update(&mut sim.cued(), 1.0 / 60.0);
            let mut at: BTreeMap<String, (f32, f32)> = BTreeMap::new();
            for e in &c.events {
                let Ev::Move { cast, mark, .. } = &e.ev else { continue };
                let Some(to) = d.mark(mark).map(|m| (m.0, m.1)) else { continue };
                let Some(from) = at.get(cast).copied().or_else(|| d.actor_pos(&sim, cast).map(|p| (p.0, p.1))) else { continue };
                at.insert(cast.clone(), to);
                if (to.0 - from.0).hypot(to.1 - from.1) < 0.6 {
                    continue;
                }
                sim.make_town_at(from.0, from.1);
                sim.make_town_at(to.0, to.1);
                let walk = |fault, by: String| Walk { file: sc.file.clone(), line: e.line, cast: cast.clone(), mark: mark.clone(), fault, by };
                let way = sim.clear_way(from, to, R);
                if way.as_ref().is_none_or(|w| w.last().is_none_or(|p| (p.0 - to.0).hypot(p.1 - to.1) > 0.5)) {
                    out.push(walk(Fault::Unroutable, sim.world().solids_near(to.0, to.1, R).join("; ")));
                } else if let Some(p) = across(&sim, from, to) {
                    out.push(walk(Fault::Blocked, sim.world().solids_near(p.0, p.1, R).first().cloned().unwrap_or_default()));
                }
            }
        }
    }
    out
}
