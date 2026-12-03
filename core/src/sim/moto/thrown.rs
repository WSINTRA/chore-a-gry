//! Coming off a scrambler the hard way: the knocks that throw whoever is on one, him thrown
//! over the bars, a rider had off his. `scramblers.rs` says when and what follows (who the lad
//! on foot is, who is riled, what is counted); these are the simulation's workings of the bike
//! and of him that it asks for.
use super::super::*;

/// A rider had off his bike: who he was drawn as, and where the bike was and how it was going
/// as he left it.
pub(crate) struct Unseated {
    pub(crate) look: Look,
    /// The bike's number.
    pub(crate) bike: u32,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) h: f32,
    pub(crate) vx: f32,
    pub(crate) vz: f32,
}

impl Sim {
    /// This step's knocks are taken from every vehicle (`Car::knock`, nothing once read), and
    /// the bikes knocked hard enough to throw whoever is on them (`THROW`) answered: each by
    /// its place in the list, with how hard.
    pub(crate) fn take_knocks(&mut self) -> Vec<(usize, f32)> {
        let mut hard = vec![];
        for (i, c) in self.cars.iter_mut().enumerate() {
            let k = std::mem::take(&mut c.knock);
            if c.is_moto() && !(k < super::THROW) {
                hard.push((i, k));
            }
        }
        hard
    }

    /// He comes off the bike he is riding (by its place in the list), knocked this hard: over
    /// the bars into a heap, hurt by it, the bike down on its side. Not while a scene has him
    /// shielded: whether he was thrown.
    pub(crate) fn throw_him(&mut self, i: usize, knock: f32) -> bool {
        if self.asked.shield {
            return false;
        }
        let c = &mut self.cars[i];
        let (x, z, h, vx, vz) = (c.x, c.z, c.h, c.vx, c.vz);
        c.driver = Driver::None;
        c.throttle = 0.0;
        c.steer = 0.0;
        c.push = false;
        c.down = c.down.max(0.01);
        let p = &mut self.player;
        p.car = None;
        p.board = None;
        p.x = x + h.sin() * 0.9;
        p.z = z + h.cos() * 0.9;
        self.world.collide_circle(&mut self.player.x, &mut self.player.z, 0.4);
        let p = &mut self.player;
        p.y = footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y;
        p.heading = h;
        p.kx = vx * 0.75;
        p.kz = vz * 0.75;
        p.vy = 2.0 + knock * 0.12;
        p.speed = 0.0;
        self.show(Fx::Sound { name: "thud", vol: 1.0 });
        self.cam.shake = self.cam.shake.max(0.3);
        self.knock_player(1.4 + knock * 0.04);
        self.hurt_player(((knock - super::THROW) * 2.2).min(45.0));
        true
    }

    /// Whoever rides a bike (by its place in the list) is off it, if somebody does: it is left
    /// stood with nobody on it and its brake on, or (`thrown`, and going) on its way down onto
    /// its side. Answers who he was and how the bike was going, for whoever puts him on his
    /// feet.
    pub(crate) fn unseat_rider(&mut self, i: usize, thrown: bool) -> Option<Unseated> {
        let c = &mut self.cars[i];
        let look = c.rider.take()?;
        let off = Unseated { look, bike: c.id, x: c.x, z: c.z, h: c.h, vx: c.vx, vz: c.vz };
        c.driver = Driver::None;
        c.ai = None;
        c.throttle = 0.0;
        c.steer = 0.0;
        c.push = false;
        c.hb = true;
        if thrown && c.speed() > 2.0 {
            c.down = c.down.max(0.01);
        }
        Some(off)
    }
}
