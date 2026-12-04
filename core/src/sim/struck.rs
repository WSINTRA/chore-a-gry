//! Struck by hand: what a blow, a shove or a step does to the body of whoever takes it, him or
//! anybody about. `fight.rs` says who is hit, how hard and what follows (who has had enough,
//! who is counted over, what is a crime); these are the simulation's workings of the body it
//! asks for: the speed a blow carries a man along the ground at, the fall it puts him in, the
//! fright of somebody who was never in it.
use super::*;
use crate::ragdoll::fall::{Fall, FallKind};

/// Who takes it: him, or somebody about (by id).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Whom {
    Him,
    Man(u32),
}

/// A blow that puts somebody on the floor.
pub(crate) struct Floored {
    /// The way it sends him over the ground (a unit vector).
    pub(crate) way: (f32, f32),
    /// How long he stays down, seconds.
    pub(crate) secs: f32,
    /// How he goes down (`ragdoll/fall.rs`).
    pub(crate) fell: FallKind,
    /// How far his hips must end up from where they are, at the least, to lie clear of whoever
    /// put him there (below nothing: far enough already).
    pub(crate) clear: f32,
}

impl Sim {
    /// Somebody is carried along the ground at this speed more, each way, dying away as any
    /// knock does: a blow that rocks him back, a shove, his own step in behind a punch.
    pub(crate) fn shove(&mut self, who: Whom, vx: f32, vz: f32) {
        match who {
            Whom::Him => {
                self.player.kx += vx;
                self.player.kz += vz;
            }
            Whom::Man(id) => {
                if let Some(h) = self.humans.iter_mut().find(|h| h.id == id) {
                    h.kx += vx;
                    h.kz += vz;
                }
            }
        }
    }

    /// Somebody is put on the floor by a blow: backwards off his feet, not up into the air,
    /// into the fall the blow gives him and down for as long as it says. As anybody knocked
    /// down is (`knock_human`, `knock_player`): not the dead, not him sat in something or
    /// shielded by a scene; one down already goes on from where he lies, into this fall.
    pub(crate) fn floor(&mut self, who: Whom, by: Floored) {
        let (dx, dz) = by.way;
        match who {
            Whom::Him => {
                let p = &mut self.player;
                p.kx = dx * 2.2;
                p.kz = dz * 2.2;
                p.vy = 0.35;
                let (x, z, heading) = (p.x, p.z, p.heading);
                self.knock_player(by.secs);
                if let Some(rd) = self.player.rag.as_mut() {
                    rd.script = Some(Fall::new(by.fell, x, z, heading, dx, dz, by.clear));
                }
            }
            Whom::Man(id) => {
                let Some(i) = self.humans.iter().position(|h| h.id == id) else { return };
                let h = &mut self.humans[i];
                h.kx = dx * 2.2;
                h.kz = dz * 2.2;
                h.vy = 0.35;
                let (x, z, heading) = (h.x, h.z, h.heading);
                self.knock_human(i, by.secs);
                if let Some(rd) = self.humans[i].rag.as_mut() {
                    rd.script = Some(Fall::new(by.fell, x, z, heading, dx, dz, by.clear));
                }
            }
        }
    }

    /// Somebody who has been hit and wants no more of it runs from where it came from.
    pub(crate) fn bolt(&mut self, id: u32, from: (f32, f32)) {
        if let Some(h) = self.humans.iter_mut().find(|h| h.id == id) {
            h.panic = 9.0;
            h.threat = from;
        }
    }
}
