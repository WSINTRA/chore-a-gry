//! What may be known of the simulation from outside it: the questions.
//!
//! The story's director reads the town through this and nothing else (`Cued` is a `Known` to
//! read, and `Cued::cue` to change): it cannot name a field of `Sim`, so what the simulation
//! keeps and how (which list, in what order, at which index) is the simulation's to change.
//! The features, which are handed the simulation itself while their state is still kept in
//! it, ask the same questions (the trait is in scope with `sim::*`): one set, said once, so
//! that "who is that" or "where is he" is the same answer for a scene and for a feature. A
//! question is about the town in the asker's terms (him, a person, a vehicle, the picture),
//! never a field handed over: a new one goes in the group it belongs to.
//!
//! The answers are the simulation's own records to read (`Human`, `Car`, `Prop`: who or what
//! it is, where, how it stands), found by id, never by a place in a list; of him, a copy of
//! what an onlooker could say (`Him`), not the player's workings.
use super::*;

/// Him, as anyone watching could describe him: a copy, taken when asked.
#[derive(Clone, Copy, Debug)]
pub struct Him {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32,
    pub(crate) heading: f32,
    /// His pace over the ground, metres a second.
    pub(crate) speed: f32,
    pub(crate) dead: bool,
    /// Off his feet: knocked down, thrown.
    pub(crate) down: bool,
    /// The vehicle he is sat in or on, by id (`Mount::seated`: `Known::mount` says how).
    pub(crate) car: Option<u32>,
    /// Getting into or out of a vehicle.
    pub(crate) boarding: bool,
    /// A bale in his arms.
    pub(crate) carry: bool,
    /// Whom he is played as (`None`: Ladjo).
    pub(crate) look: Option<CastId>,
    /// The gesture he is held in (`gesture.rs`; 0 none).
    pub(crate) gesture: u8,
    /// How long he has been in it, seconds.
    pub(crate) gesture_t: f32,
    pub(crate) cash: i64,
}

/// The camera the picture is taken from.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub(crate) pos: V3,
    pub(crate) target: V3,
    /// Vertical field of view, radians.
    pub(crate) fov: f32,
}

/// The simulation, to read. See the module.
pub trait Known {
    // ---- him
    /// Where he is and how he stands.
    fn him(&self) -> Him;
    /// What he is on, and how (`Mount`: `seated`, `drives`, `steers`).
    fn mount(&self) -> Mount;
    /// The vehicle he is sat in or on.
    fn his_car(&self) -> Option<&Car>;
    /// How black the screen is for his going down, 0 to 1.
    fn down_fade(&self) -> f32;

    // ---- who and what is about
    /// Everybody about, in the order they came.
    fn people(&self) -> &[Human];
    /// This one, if still about.
    fn person(&self, id: u32) -> Option<&Human>;
    /// Every vehicle about, in the order they came.
    fn cars(&self) -> &[Car];
    /// This one, if still about.
    fn car(&self, id: u32) -> Option<&Car>;
    /// The loose things about: bales, cones, bins, what a scene put down.
    fn props(&self) -> &[Prop];

    // ---- the picture
    /// Play's own camera.
    fn shot(&self) -> Shot;
    /// Play's field of view as a multiple of the usual (his moves widen it).
    fn fov_scale(&self) -> f32;
    /// Whether something at a point, `r` metres about, may be in the picture as last drawn.
    fn in_sight(&self, x: f32, z: f32, r: f32) -> bool;

    // ---- the town
    /// What is solid: walls, fences, what a ray or a body stops at (the map's own questions).
    fn world(&self) -> &World;
    /// How hard the police are after him, 0 none.
    fn wanted(&self) -> u8;
    /// Whether a scene has him shielded: no hurt, no arrest (`TownCue::Hold`).
    fn shielded(&self) -> bool;
    /// Whether any stretch of road is kept clear for a scene (`TownCue::Shut`).
    fn any_closed(&self) -> bool;
    /// Whether a point is in a stretch a scene keeps clear (of traps too, for `trap`).
    fn in_closed_to(&self, x: f32, z: f32, trap: bool) -> bool;
    /// The same of the road from one junction to the next, as the traffic names them.
    fn closed_between_to(&self, a: i32, b: i32, trap: bool) -> bool;

    // ---- what the features keep with the world
    /// The features' own things (`sim::Parts`): each read by its own file, which alone can
    /// name its type, and asked there (`record::of`).
    fn parts(&self) -> &parts::Parts;

    // ---- what the features still keep in the simulation: read whole, and each goes from
    // here when its feature's state leaves `Sim` (M34)
    /// The job he is on.
    fn job(&self) -> Option<&crate::jobs::Job>;
    /// His work: what he has done, the boards, his name with those who give it.
    fn jobs(&self) -> &crate::jobs::Jobs;
    /// Where to stand at the nearest job board to him.
    fn nearest_board(&self) -> (f32, f32);
    /// The fights: who is squared up to whom, a fair fight under way and its result.
    fn boxing(&self) -> &crate::fight::Boxing;
    /// Whether the police came and whoever was fighting him walked off.
    fn police_broke_it_up(&self) -> bool;
    /// Mallone's organisation.
    fn gang(&self) -> &crate::gang::Gang;
    /// The horses on the greens and in the pastures.
    fn horses(&self) -> &[crate::animals::Horse];
}

impl Known for Sim {
    fn him(&self) -> Him {
        let p = &self.player;
        Him { x: p.x, y: p.y, z: p.z, heading: p.heading, speed: p.speed, dead: p.dead, down: p.rag.is_some(), car: p.car, boarding: p.board.is_some(), carry: p.carry, look: p.look, gesture: p.perf.gesture, gesture_t: p.perf.gesture_t, cash: p.cash }
    }
    fn mount(&self) -> Mount {
        Sim::mount(self)
    }
    fn his_car(&self) -> Option<&Car> {
        self.player_car().map(|i| &self.cars[i])
    }
    fn down_fade(&self) -> f32 {
        Sim::down_fade(self)
    }

    fn people(&self) -> &[Human] {
        &self.humans
    }
    fn person(&self, id: u32) -> Option<&Human> {
        self.humans.iter().find(|h| h.id == id)
    }
    fn cars(&self) -> &[Car] {
        &self.cars
    }
    fn car(&self, id: u32) -> Option<&Car> {
        self.cars.iter().find(|c| c.id == id)
    }
    fn props(&self) -> &[Prop] {
        &self.props
    }

    fn shot(&self) -> Shot {
        Shot { pos: self.cam.pos, target: self.cam.target, fov: self.cam.fov }
    }
    fn fov_scale(&self) -> f32 {
        moves::fov_scale(&self.player)
    }
    fn in_sight(&self, x: f32, z: f32, r: f32) -> bool {
        Sim::in_sight(self, x, z, r)
    }

    fn world(&self) -> &World {
        &self.world
    }
    fn wanted(&self) -> u8 {
        self.heat.level
    }
    fn shielded(&self) -> bool {
        self.asked.shield
    }
    fn any_closed(&self) -> bool {
        !self.closed.is_empty()
    }
    fn in_closed_to(&self, x: f32, z: f32, trap: bool) -> bool {
        Sim::in_closed_to(self, x, z, trap)
    }
    fn closed_between_to(&self, a: i32, b: i32, trap: bool) -> bool {
        Sim::closed_between_to(self, a, b, trap)
    }

    fn parts(&self) -> &parts::Parts {
        &self.parts
    }

    fn job(&self) -> Option<&crate::jobs::Job> {
        self.jobs.active.as_ref()
    }
    fn jobs(&self) -> &crate::jobs::Jobs {
        &self.jobs
    }
    fn nearest_board(&self) -> (f32, f32) {
        Sim::nearest_board(self)
    }
    fn boxing(&self) -> &crate::fight::Boxing {
        &self.boxing
    }
    fn police_broke_it_up(&self) -> bool {
        Sim::police_broke_it_up(self)
    }
    fn gang(&self) -> &crate::gang::Gang {
        &self.gang
    }
    fn horses(&self) -> &[crate::animals::Horse] {
        &self.horses
    }
}
