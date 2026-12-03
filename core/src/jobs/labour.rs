//! A day's labouring on the building site (`JobKind::Labour`; `harness/tasks/building-site/`
//! NB11): taken from the board at the site office (`site_board`), on one of the site's dumpers.
//! Blocks are loaded on the site's road by the compound and run to three of the plots where
//! the blockwork is going up, in any order, against the clock. The load is the skip's: a knock
//! shakes it (the job's condition, as the hot tarmac's), and the tip lever worked with it
//! aboard puts it on the ground and loses the job. If the dumper is wrecked with the load on,
//! the rest goes by hand: the plots still to do are reached on foot, on the same clock.
//!
//! Where the board, the loading and the plots are is the map's (`town::site_spots`).
use super::*;
use crate::town::site_spots as spots;

/// The ids of the site's board: its marker's and its prop's (`Sim::board_put`).
pub(super) const BOARD_IDS: (u32, u32) = (12_900_001, 12_900_002);
/// How far over a loaded skip may go before the load is on the ground (0 down, 1 right over).
const TIPPED: f32 = 0.25;
/// A dumper standing this near the loading is the job's.
const TO_HAND: f32 = 130.0;

/// The building site's work board, at its office.
pub(super) fn site_board() -> Option<Board> {
    let (at, face) = spots::board()?;
    let name = net().layout.places.iter().find(|p| p.kind == "newbuild").map_or_else(|| "The building site".to_string(), |p| p.name.clone());
    Some(Board { x: at[0], z: at[1], camp: false, face: (face[0], face[1]), kind: None, name, site: true })
}

/// Blocks by dumper from the compound to three plots against the clock.
pub(super) fn job_labour(j: &mut Job, origin: (f32, f32), seed: u32, tier: usize, bonus: f32) -> Option<()> {
    let load = spots::loading()?;
    let all = spots::drops();
    if all.len() < 3 {
        return None;
    }
    // three plots in a row out from the gate, which three by the seed
    let first = seed as usize % (all.len() - 2);
    let drops = &all[first..first + 3];
    let mut path = 0.0;
    let mut at = (load[0], load[1]);
    let mut ts = vec![];
    for d in drops {
        path += road_dist(at, (d[0], d[1]));
        at = (d[0], d[1]);
        ts.push(Target::at(d[0], d[1], 6.0, Mode::Drive).dwell(1.5));
    }
    j.place = net().layout.places.iter().find(|p| p.kind == "newbuild").map_or_else(String::new, |p| p.name.clone());
    j.dist = path;
    j.stages.push(Stage::new("Get up on the dumper", vec![Target::at(origin.0, origin.1, 0.0, Mode::Enter)]));
    j.stages.push(Stage::new("Load up with blocks on the road by the compound", vec![Target::at(load[0], load[1], 6.0, Mode::Drive).dwell(2.0)]));
    let mut st = Stage::new("Blocks to the three plots against the clock, without tipping the load", ts);
    st.timer = Some(45.0 + path / 3.0 - 2.0 * tier.min(3) as f32);
    j.stages.push(st);
    j.cond = Some(100.0);
    j.cond_label = "Load";
    j.cond_rate = 2.6;
    j.cond_min = 35.0;
    j.cond_from = 2;
    j.pay = ((20.0 + path / 12.0) * bonus) as i64;
    j.rep = 6;
    Some(())
}

impl Sim {
    /// The job's dumper: the one he is on, or the nearest of the site's standing with nobody on
    /// it; with none to hand, one is stood on the road where the blocks are loaded.
    pub(super) fn labour_begin(&mut self, job: &mut Job) {
        let Some(load) = spots::loading() else { return };
        let pid = self.mount().drives();
        let (px, pz) = (self.player.x, self.player.z);
        let ok = |c: &&crate::sim::Car| c.kind == CarKind::Dumper && !c.wreck && c.burn < 0.0;
        let mine = self.cars.iter().filter(ok).filter(|c| Some(c.id) == pid || (c.driver == Driver::None && (c.x - load[0]).hypot(c.z - load[1]) < TO_HAND)).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz))).map(|c| c.id);
        let id = mine.unwrap_or_else(|| {
            // (facing on down the road, towards the plots)
            let h = job.stages.get(2).and_then(|s| s.targets.first()).map_or(0.0, |t| (t.x - load[0]).atan2(t.z - load[1]));
            crate::plant::park_dumper(self, load[0], load[1], h)
        });
        if let Some(c) = self.car_mut(id) {
            c.job = true;
            c.pristine = false;
        }
        job.car = Some(id);
    }

    /// Each step of the job, before its vehicle is looked at: how many plots are done; the
    /// dumper wrecked or gone with the load on (the rest goes by hand); the skip tipped with
    /// the load aboard (the reason the job is lost).
    pub(super) fn labour_tick(&mut self, job: &mut Job) -> Option<String> {
        if job.kind != JobKind::Labour || job.stage < 2 {
            return None;
        }
        job.items = job.stages[2].targets.iter().filter(|t| t.done).count() as u32;
        let id = job.car?;
        match self.car_index(id).map(|i| &self.cars[i]) {
            Some(c) if !c.wreck && c.burn < 0.0 => (c.tip > TIPPED).then(|| "Half the load is on the road".to_string()),
            _ => {
                job.car = None;
                for t in job.stages[2].targets.iter_mut() {
                    t.mode = Mode::Foot;
                    t.stop = false;
                }
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::dumper;

    fn run(s: &mut Sim, secs: f32) {
        for _ in 0..(secs * 30.0) as usize {
            s.step(&Input::default(), 1.0 / 30.0);
        }
    }

    /// A game with the job taken at the site's board and him up on its dumper.
    fn on_the_job() -> (Sim, u32) {
        let b = boards().iter().find(|b| b.site).expect("the site's board");
        let mut s = Sim::new(21);
        s.hour = 10.0;
        s.spawn_t = 1.0e9;
        s.stand(b.stand().0, b.stand().1, 0.0);
        s.cars.clear();
        s.humans.clear();
        assert!(s.job_start(JobKind::Labour, 1, Some((b.x, b.z))));
        let id = s.jobs.active.as_ref().unwrap().car.expect("a dumper for the job");
        let i = s.car_index(id).unwrap();
        assert_eq!(s.cars[i].kind, CarKind::Dumper);
        s.seat_player(i);
        s.player.car = Some(id);
        run(&mut s, 0.3);
        assert_eq!(s.jobs.active.as_ref().unwrap().stage, 1, "up on the dumper");
        (s, id)
    }

    /// The dumper put on the job's nearest target, stopped, until that target is done.
    fn pull_up(s: &mut Sim, id: u32) {
        let before = s.jobs.active.as_ref().map(|j| (j.stage, j.cur().map_or(0, |st| st.targets.iter().filter(|t| !t.done).count())));
        s.job_goto();
        let i = s.car_index(id).unwrap();
        (s.cars[i].vx, s.cars[i].vz, s.cars[i].hb) = (0.0, 0.0, true);
        for _ in 0..40 {
            run(s, 0.2);
            let now = s.jobs.active.as_ref().map(|j| (j.stage, j.cur().map_or(0, |st| st.targets.iter().filter(|t| !t.done).count())));
            if now != before {
                return;
            }
        }
        panic!("the dumper pulled up and nothing came of it: {}", s.jobs_snapshot());
    }

    /// The board stands at the site office, clear of everything, and offers the labouring and
    /// nothing else; nobody's name is on it.
    #[test]
    fn the_sites_board_offers_a_days_labouring() {
        let k = boards().iter().position(|b| b.site).expect("the site's board");
        let b = &boards()[k];
        assert!(crate::town::site_spots::on_site(b.x, b.z) && !b.camp);
        assert_eq!(board_kinds(k, 0), vec![JobKind::Labour]);
        assert!(regular(k).is_none() && regular_at((b.x, b.z)).is_none());
        let c = cell_of(b.x, b.z);
        let mut w = World::default();
        for dj in -1..=1 {
            for di in -1..=1 {
                w.cells.insert((c.0 + di, c.1 + dj), crate::town::gen_cell(c.0 + di, c.1 + dj).0);
            }
        }
        for (x0, z0) in [(b.x, b.z), b.stand()] {
            let (mut x, mut z) = (x0, z0);
            w.collide_circle(&mut x, &mut z, 0.4);
            assert!((x - x0).hypot(z - z0) < 0.05, "the site's board at {x0:.1}, {z0:.1} is in something");
        }
        let j = build_job(JobKind::Labour, 1, (b.x, b.z), 0).unwrap();
        assert_eq!((j.kind.title(), j.stages.len(), j.stages[2].targets.len()), ("A day's labouring, cash in hand", 3, 3));
        // a clock a dumper at two thirds of its pace beats, with the stops
        assert!(j.stages[2].timer.unwrap() > j.dist / (dumper::MAX * 0.67) + 10.0, "{} s for {} m", j.stages[2].timer.unwrap(), j.dist);
    }

    /// Start to finish: on the dumper, loaded on the road by the compound, the three plots,
    /// paid by the state of the load.
    #[test]
    fn a_days_labouring_is_done_by_dumper_and_paid() {
        let (mut s, id) = on_the_job();
        let cash = s.player.cash;
        pull_up(&mut s, id);
        assert_eq!(s.jobs.active.as_ref().unwrap().stage, 2, "loaded");
        for left in [2, 1] {
            pull_up(&mut s, id);
            let j = s.jobs.active.as_ref().unwrap();
            assert_eq!((j.stages[2].targets.iter().filter(|t| !t.done).count(), j.items), (left, 3 - left as u32));
        }
        pull_up(&mut s, id);
        assert_eq!(s.jobs.last, "done:labour");
        assert!(s.player.cash > cash + 20, "paid {}", s.player.cash - cash);
        assert!(!s.cars[s.car_index(id).unwrap()].job);
    }

    /// The skip tipped with the load aboard loses the job; before it is loaded the lever is
    /// his to play with.
    #[test]
    fn tipping_the_load_loses_the_job() {
        let (mut s, id) = on_the_job();
        assert!(crate::plant::tip_lever(&mut s));
        let i = s.car_index(id).unwrap();
        s.cars[i].tip = 1.0;
        run(&mut s, 0.3);
        assert!(s.jobs.active.is_some(), "lost with nothing in the skip");
        s.cars[i].trim &= !dumper::TIPPED;
        s.cars[i].tip = 0.0;
        pull_up(&mut s, id);
        s.cars[i].tip = 0.6;
        run(&mut s, 0.2);
        assert_eq!(s.jobs.last, "failed:labour");
    }

    /// The dumper wrecked with the load on: the job goes on, on foot.
    #[test]
    fn after_a_crash_the_blocks_go_by_hand() {
        let (mut s, id) = on_the_job();
        pull_up(&mut s, id);
        let i = s.car_index(id).unwrap();
        s.cars[i].driver = Driver::None;
        s.player.car = None;
        s.cars[i].wreck = true;
        run(&mut s, 0.2);
        let j = s.jobs.active.as_ref().expect("the job was lost with the dumper");
        assert!(j.car.is_none() && j.stages[2].targets.iter().all(|t| t.mode == Mode::Foot));
        for _ in 0..3 {
            s.job_goto();
            run(&mut s, 2.0);
        }
        assert_eq!(s.jobs.last, "done:labour");
    }
}
