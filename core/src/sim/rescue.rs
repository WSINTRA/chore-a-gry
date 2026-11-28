//! The safety net under the ground. Vehicles, horses and traps, sheep and the people of the
//! town are drawn on `world::ground_y` wherever they are, the ground the tiles draw
//! (`roads/tests_height.rs`); what has a height of its own (the player on foot, a car's level
//! on a bridge) is put back on top if it is ever found more than half a
//! metre under the land, and the rescue is counted and named in the snapshot
//! (`ground_rescues`, `ground_rescue`) so that a harness run that needed one fails its
//! `expect ground_rescues == 0`.
use super::*;

/// How far under the land something may be before it is put back on top (a foot sinks a
/// little into a slope between frames).
const SLACK: f32 = 0.5;

#[derive(Default)]
pub struct Rescues {
    pub(crate) count: u32,
    /// The last: what, where, and how far under.
    pub(crate) last: String,
}

impl Sim {
    pub(super) fn keep_above_ground(&mut self) {
        // (the land, not `ground_y`: on a viaduct's road that answers the deck, and the people
        // under its arches are rightly below it)
        let land = |x: f32, z: f32| crate::roads::ground::land(x, z);
        let mut found: Vec<(String, f32, f32, f32)> = vec![];
        let p = &mut self.player;
        if p.car.is_none() && p.rag.is_none() && !p.dead {
            let g = land(p.x, p.z);
            if p.y < g - SLACK {
                found.push(("the player".into(), p.x, p.z, g - p.y));
                p.y = g;
                p.vy = p.vy.max(0.0);
            }
        }
        // a vehicle stands on the ground or on a bridge's deck (`footing`'s `Asker::Wheel`): only the level
        // can be wrong, up on a deck that is not there
        for c in self.cars.iter_mut().filter(|c| c.upper && footing::at(c.x, c.z, Asker::Wheel, Hint::on(footing::Level::Upper)).level == footing::Level::Ground) {
            found.push((format!("car {} (on a deck that is not there)", c.id), c.x, c.z, 0.0));
            c.upper = false;
        }
        for (what, x, z, by) in found {
            self.rescues.count += 1;
            self.rescues.last = format!("{what} at ({x:.0}, {z:.0}), {by:.2} m under");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The player found under the moor at Cold Keld is put back on top, and it is counted.
    #[test]
    fn whoever_is_found_under_the_ground_is_put_back_on_top() {
        let mut s = Sim::new(7);
        let (x, z) = (-2338.0, 458.0);
        s.stand(x, z, 0.0);
        s.keep_above_ground();
        assert_eq!(s.rescues.count, 0, "nothing to do: {}", s.rescues.last);
        s.player.y -= 3.0;
        s.keep_above_ground();
        assert_eq!(s.rescues.count, 1);
        assert!((s.player.y - crate::roads::ground::land(x, z)).abs() < 1e-3);
        assert!(s.rescues.last.contains("the player"), "{}", s.rescues.last);
    }
}
