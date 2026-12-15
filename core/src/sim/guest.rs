//! Him as a driver's guest: sat beside whoever drives a trap, and set down from it.
//!
//! `ride.rs` says when (the rules of riding along are its own: when the driver pulls up, what
//! ends a ride, what is said and counted); these are the simulation's workings of him and of
//! the trap that it asks for: his seat, his climbing down (`Board`), his being thrown
//! (`Ragdoll`), the mark on the trap that he is its guest (`Car::guest`, which the traffic and
//! `Sim::mount` read) and its driver taking the reins again.
use super::*;
use crate::ragdoll::Ragdoll;

/// Getting off any faster than this (m/s) throws him: a tumble in the road.
pub(crate) const THROWN: f32 = 4.0;

impl Sim {
    /// He is up and sat beside the driver of a trap (by its place in the list, as
    /// `Event::SatBeside` says it), where it stands: its guest. Answers its number and where
    /// it is.
    pub(crate) fn sit_beside(&mut self, i: usize) -> (u32, f32, f32) {
        let c = &mut self.cars[i];
        let (id, x, z, h) = (c.id, c.x, c.z, c.h);
        c.guest = Some(Guest::default());
        let p = &mut self.player;
        p.car = Some(id);
        p.board = None;
        p.x = x;
        p.z = z;
        p.heading = h;
        p.speed = 0.0;
        (id, x, z)
    }

    /// The driver of a trap is to pull up and let his guest down (asked, or wanting rid of him).
    pub(crate) fn ask_down(&mut self, car: u32) {
        if let Some(c) = self.car_mut(car) {
            c.guest = Some(Guest { down: true });
        }
    }

    /// He is a trap's guest no longer and gets off it, if he is still sat on it: slowly he
    /// climbs down at the nearside step; faster than `THROWN` he goes off the side with the
    /// trap's way on him, thrown into the road (hurt only at a canter). A trap that has gone
    /// from under him he is simply out of.
    pub(crate) fn set_down(&mut self, car: u32) {
        if let Some(c) = self.car_mut(car) {
            c.guest = None;
        }
        if self.player.car != Some(car) {
            return;
        }
        let Some(i) = self.car_index(car) else {
            self.player.car = None;
            return;
        };
        let c = &self.cars[i];
        let (kind, id, vx, vz, h, sp) = (c.kind, c.id, c.vx, c.vz, c.h, c.speed());
        self.player.car = None;
        self.player.heading = h;
        let door = door_local(kind, -1.0);
        let seat = passenger_local(kind);
        if sp > THROWN {
            let (mut x, mut z) = self.cars[i].local(door.0 - 0.3, door.1);
            self.world.collide_circle(&mut x, &mut z, 0.4);
            let level = self.cars[i].upper.into();
            let p = &mut self.player;
            (p.x, p.z) = (x, z);
            p.y = footing::at(x, z, Asker::Walker, Hint::on(level)).y;
            (p.kx, p.kz) = (vx * 0.6, vz * 0.6);
            p.speed = 0.0;
            p.board = None;
            p.rag = Some(Box::new(Ragdoll::new(p.x, p.y + 0.6, p.z, h, v3(vx * 0.7, 1.2, vz * 0.7), &mut self.rngs.fx)));
            self.show(Fx::Sound { name: "creak", vol: 0.8 });
            if sp > TRAP_TROT + 1.5 {
                self.hurt_player((sp - TRAP_TROT) * 3.0);
            }
            return;
        }
        let mut path = [(seat.0, seat.1); 4];
        path[1] = (door.0 - 0.12, door.1);
        let len = (path[1].0 - path[0].0).hypot(path[1].1 - path[0].1);
        self.player.board = Some(Board { car: id, leaving: true, t: 0.0, total: 0.0, path, n: 2, len, side: -1.0, how: How::Beside, latch: false, spin: 0.0 });
        let (x, z) = self.cars[i].local(seat.0, seat.1);
        let p = &mut self.player;
        (p.x, p.z) = (x, z);
        (p.kx, p.kz) = (0.0, 0.0);
        p.speed = 0.0;
        self.show(Fx::Sound { name: "creak", vol: 0.7 });
    }

    /// Something else took him out of the seat beside a trap's driver (a cut, a jump, a
    /// knock-down): it has no guest, and its driver, if it is stood with nobody driving and fit
    /// to go, takes the reins again and drives on.
    pub(crate) fn reins_again(&mut self, car: u32) {
        let Some(c) = self.car_mut(car) else { return };
        c.guest = None;
        if c.driver == Driver::None && c.ai.is_some() && !c.broken() && !c.wreck {
            c.driver = Driver::Ai;
            c.hb = false;
        }
    }
}
