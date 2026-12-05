//! Verbs: what a feature asks of the people, the vehicles and him that are not its own.
//!
//! The rule (docs/MAINTENANCE_REVIEW.md, M34 (j)): a feature reads the town by a question
//! (`sim::Known`), holds what it brought in itself by its `sim::Mine`, and changes anything
//! else by one of these. A verb is in the caller's terms (he is paid, he is kept out of a
//! horse) and hides which fields of which record it takes; a cue of the story's that means the
//! same thing calls the same verb (`sim/cue.rs`). A new one goes here when a feature needs to
//! change what is not its own, and only then: the harness has `sim::Rig`.
use super::*;

impl Sim {
    // ---- him
    /// Money into his pocket, or out of it (`n` below nothing).
    pub(crate) fn pay(&mut self, n: i64) {
        self.player.cash += n;
    }

    /// His health made whole.
    pub(crate) fn mend(&mut self) {
        self.player.hp = 100.0;
    }

    /// Whom he is drawn as from now, and nothing else of him changed (the Genie's bag; a scene
    /// that changes who is played, with his things put by, is `play_as`).
    pub(crate) fn played_as(&mut self, look: Option<CastId>) {
        self.player.look = look;
    }

    /// He is kept out of something solid that is a feature's and no wall of the map's (a horse,
    /// a sheep): stood at this point, on the ground he was on.
    pub(crate) fn nudge_him(&mut self, x: f32, z: f32) {
        self.player.x = x;
        self.player.z = z;
    }

    /// He is booked on the spot for an offence of `pts` (what it would be for anybody): it goes
    /// on his name with the police, weighed as anything of his is, and nobody comes after him
    /// for it, now or for what is already on his name: no chase, no arrest. What it came to.
    pub(crate) fn booked(&mut self, pts: f32) -> f32 {
        if self.player.dead || self.asked.stand_down || self.asked.no_police {
            return 0.0;
        }
        let w = self.weighed(pts);
        self.heat.points += w;
        w
    }

    /// He is turned to face a heading.
    pub(crate) fn face_him(&mut self, h: f32) {
        self.player.heading = h;
    }

    /// He crouches, or stands up out of it.
    pub(crate) fn crouch(&mut self, on: bool) {
        self.player.moves.crouch = on;
    }

    /// Whatever he had to shoot with is spent: not a round left for anything (the simulation's
    /// half of the fights' `bare_hands`).
    pub(crate) fn disarm(&mut self) {
        self.player.ammo = [0; 4];
    }

    /// He is put on his feet at a point facing a heading, out of whatever he was in or on (left
    /// with nobody at its wheel), his fall and his getting on ended, the camera looking the way
    /// he does and the town there made (a room he is shut in; a scene's `HimCue::Teleport`
    /// brakes what he left, stills him and turns the camera to face him).
    pub(crate) fn stand_him(&mut self, x: f32, z: f32, h: f32) {
        if let Some(i) = self.player_car() {
            self.cars[i].driver = Driver::None;
        }
        let p = &mut self.player;
        p.car = None;
        p.rag = None;
        p.board = None;
        p.x = x;
        p.z = z;
        p.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        p.heading = h;
        self.cam.yaw = h;
        self.make_town_at(x, z);
    }

    /// He is on his feet at a point facing a heading, whatever fall he was in over: his mark
    /// in a ring a scene has made for him. Nothing else of him is changed (what he may be sat
    /// in is the caller's to have asked).
    pub(crate) fn on_his_mark(&mut self, x: f32, z: f32, h: f32) {
        let p = &mut self.player;
        p.x = x;
        p.z = z;
        p.y = footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y;
        p.heading = h;
        p.rag = None;
    }

    /// He is sat in a vehicle that somebody else drives, where he is: nothing else of him moves.
    pub(crate) fn ride_in(&mut self, car: u32) {
        self.player.car = Some(car);
    }

    /// He is out of what he was sat in and on his feet at a point, stood still.
    pub(crate) fn alight(&mut self, x: f32, z: f32) {
        let p = &mut self.player;
        p.car = None;
        p.x = x;
        p.z = z;
        p.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        p.speed = 0.0;
    }

    /// He is had out of the seat he drives from by somebody, at once: out of the vehicle as he
    /// would get out of it, with none of the getting out.
    pub(crate) fn haul_him_out(&mut self) {
        self.exit_car();
        self.player.board = None;
    }

    // ---- the town
    /// The town is made at a point at once, and what its tiles hold let in (what is parked
    /// there, what lies about), before something is put there or looked at: not waited for
    /// tile by tile as it is when he comes to it.
    pub(crate) fn make_town_at(&mut self, x: f32, z: f32) {
        self.world.ensure(x, z, 10_000);
        self.absorb_fresh_cells();
    }

    /// A tethered horse's place in the town is solid while the horse stands at it and not
    /// while it is away (`there`): the box the town put round the tether at (`x`, `z`) in
    /// that tile, if it put one, comes and goes with the horse. The box is the tile's its middle
    /// is in (`graph::keep_own`), which is the next one for a horse over its tile's edge (the
    /// camp at Raven Gill's cob west of it: put back in the tile that built the horse, it was
    /// never asked for there, and he walked into the horse).
    pub(crate) fn tether_box(&mut self, tile: (i32, i32), x: f32, z: f32, there: bool) {
        // (only a horse the town put there has one: not the second cob bought at the yard)
        if !self.world.cells.get(&tile).is_some_and(|c| c.horses.iter().any(|s| s.x == x && s.z == z)) {
            return;
        }
        let Some(cell) = self.world.cells.get_mut(&crate::grid::cell_of(x, z)) else { return };
        let its = |c: &Collider| ((c.min_x + c.max_x) * 0.5 - x).abs() < 0.01 && ((c.min_z + c.max_z) * 0.5 - z).abs() < 0.01 && (c.max_x - c.min_x - 1.8).abs() < 0.01;
        let has = cell.colliders.iter().any(its);
        if has && !there {
            cell.colliders.retain(|c| !its(c));
        } else if !has && there {
            cell.colliders.push(Collider { min_x: x - 0.9, max_x: x + 0.9, min_z: z - 0.9, max_z: z + 0.9, h: ground_y(x, z) + 1.8, los: false });
        }
    }

    // ---- who is about
    /// These people are out of the town at once.
    pub(crate) fn clear_people(&mut self, ids: &[u32]) {
        self.humans.retain(|h| !ids.contains(&h.id));
    }

    // ---- a vehicle
    /// These vehicles are out of the town at once, whoever is in them.
    pub(crate) fn clear_cars(&mut self, ids: &[u32]) {
        self.cars.retain(|c| !ids.contains(&c.id));
    }

    /// Room is made to stand something at a point: whatever stands within 5.5 m of it either
    /// way with nobody in it is taken away at once (and any vehicle already marked to go with
    /// it), what he owns left be or (`his_too`) not.
    pub(crate) fn make_room(&mut self, x: f32, z: f32, his_too: bool) {
        for c in self.cars.iter_mut() {
            if c.driver == Driver::None && (his_too || c.own == 0) && (c.x - x).abs() < 5.5 && (c.z - z).abs() < 5.5 {
                c.dead = true;
            }
        }
        self.cars.retain(|c| !c.dead);
    }

    /// A vehicle is made as good as it ever was, if still about.
    pub(crate) fn mend_car(&mut self, id: u32) {
        if let Some(c) = self.car_mut(id) {
            c.hp = c.kind.spec().hp;
        }
    }
}
