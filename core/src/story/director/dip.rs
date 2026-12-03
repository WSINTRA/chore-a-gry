//! A dip to black between one moment of the story and the next: the hour never changes in front
//! of him. A scene that follows on at another time of day, or somewhere else (`start <mark>
//! teleport`), begins under one: the picture fades out, the hour is set, the last scene's people,
//! vehicles and props and whatever a job left about go, the new scene's are put out at once (and
//! he is moved if the scene says), and it fades in. A dip waits for a recorded take still playing
//! (the last scene's last line) before it fades, and starts as black as the picture already is (a
//! cut scene that ended on a fade out). A stage's `clock` outside a cut scene waits for the next
//! cut scene or dip; an hour or more gets a dip of its own (after any conversation it was said
//! in). A cut scene changes the hour as it likes: it frames its own picture. A scene played as
//! somebody else (`play`), or as Ladjo again after one, begins under one too.
use super::*;

/// Seconds of fading out, held black, fading in.
const OUT: f32 = 1.0;
const HOLD: f32 = 0.7;
const IN: f32 = 1.2;

/// A scene following on within this many hours of the game's own leaves the hour as it is.
const SAME_HOUR: f32 = 0.25;

/// A `clock` of more than this many hours has a dip of its own; less waits for the next.
const CLOCK_DIP: f32 = 1.0;

/// The longest a dip waits for a take still playing, seconds.
const TAKE_WAIT: f32 = 12.0;

#[derive(Clone, Debug)]
pub(super) struct Dip {
    t: f32,
    black: bool,
    /// The scene that begins at black.
    scene: Option<String>,
    /// Hours the clock moves on at black.
    clock: f32,
    /// Seconds waited for a take to finish before fading.
    waited: f32,
    /// The night: he has gone to bed in the varder (`days.rs`).
    sleep: bool,
}

/// Hours between two times of day, either way round the clock.
pub(super) fn hours_apart(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(24.0);
    d.min(24.0 - d)
}

impl Director {
    /// The last scene is done and `id` follows on: at once where he is, or under a dip when the
    /// hour or the place is to change.
    pub(super) fn follow_on(&mut self, sim: &mut Cued, id: &str) {
        let Some(sc) = story().scene(id) else { return };
        let teleport = matches!(sc.start, Some(Start::Teleport(_)));
        let later = sc.hour.is_some_and(|h| self.hour >= 0.0 && hours_apart(self.hour, h) > SAME_HOUR);
        // (PLAY-AS HOOK: and when the player is to be somebody else: never in front of him)
        let other = look_of(sc.me()) != sim.player.look;
        if teleport || later || other || self.clock != 0.0 {
            self.dip = Some(Dip { t: OUT * self.fade_shown.clamp(0.0, 1.0), black: false, scene: Some(id.to_string()), clock: 0.0, waited: 0.0, sleep: false });
        } else {
            self.start(sim, id, false);
        }
    }

    /// A dip of the days' own (`days.rs`): to an errand at a later hour, or the night.
    pub(super) fn dip_to(&mut self, scene: Option<String>, sleep: bool) {
        self.dip = Some(Dip { t: 0.0, black: false, scene, clock: 0.0, waited: 0.0, sleep });
    }

    /// A dip that is not the story's: a feature's (`ride_on.rs`, through `StoryView::dip`),
    /// which does its own work at black. The clock moves on `hours` there, unless a scene with
    /// an hour of its own is on (the story holds the day for it). False, and nothing done, when
    /// a dip is under way or a cut scene or a conversation has the controls.
    pub(crate) fn dip_for(&mut self, hours: f32) -> bool {
        if self.dip.is_some() || self.control || matches!(self.run.as_ref().map(|r| &r.phase), Some(Phase::Cut(_))) {
            return false;
        }
        let held = self.run.as_ref().is_some_and(|r| story().scenes[r.sc].hour.is_some());
        self.dip = Some(Dip { t: 0.0, black: false, scene: None, clock: if held { 0.0 } else { hours.max(0.0) }, waited: 0.0, sleep: false });
        true
    }

    /// A dip is under way (none: `None`), and whether the picture has gone black.
    pub(crate) fn dip_black(&self) -> Option<bool> {
        self.dip.as_ref().map(|d| d.black)
    }

    /// Each frame: the dip under way, or one for a `clock` that has been waiting.
    pub(super) fn dip_tick(&mut self, sim: &mut Cued, dt: f32) {
        if self.dip.is_none() && self.clock.abs() >= CLOCK_DIP {
            // (not over a conversation or a cut scene: after it)
            let busy = matches!(self.run.as_ref().map(|r| &r.phase), Some(Phase::Cut(_))) || matches!(self.run.as_ref().map(|r| &r.phase), Some(Phase::Talk(t)) if t.control);
            if !busy {
                let clock = std::mem::take(&mut self.clock);
                self.dip = Some(Dip { t: 0.0, black: false, scene: None, clock, waited: 0.0, sleep: false });
            }
        }
        let Some(mut d) = self.dip.take() else { return };
        if d.t == 0.0 && self.voice.1 >= 0.0 && d.waited < TAKE_WAIT {
            // (the last line is still being said: let it finish)
            d.waited += dt;
            self.dip = Some(d);
            return;
        }
        d.t += dt;
        if !d.black && d.t >= OUT {
            d.black = true;
            self.at_black(sim, &d);
        }
        if d.t < OUT + HOLD + IN {
            // (a jump at black, `story start`, has cancelled it)
            if self.dip.is_none() {
                self.dip = Some(d);
            }
        }
    }

    /// The picture is black: the day moves on, what was left about goes, the next scene begins.
    fn at_black(&mut self, sim: &mut Cued, d: &Dip) {
        let clock = d.clock + std::mem::take(&mut self.clock);
        if clock != 0.0 {
            self.out.push(Out::Clock(clock));
        }
        self.clear_left(sim);
        if d.sleep {
            // (going to bed is over: he is at the foot of the varder's steps, `bed.rs`)
            self.bed_end(sim);
            self.night(sim);
            self.settle = true;
            return;
        }
        match &d.scene {
            Some(id) => {
                self.start_at(sim, id, false, true);
            }
            None => self.flush(sim),
        }
        self.settle = true;
    }

    /// Everything finished scenes and jobs left standing about goes now, seen or not (the
    /// picture is changing anyway).
    pub(super) fn clear_left(&mut self, sim: &mut Cued) {
        for (k, id, _) in std::mem::take(&mut self.leftovers) {
            clear(sim, k, id);
        }
        sim.cue(Cue::Job(JobCue::Clear));
        // (and nothing is still on fire hours later: a motor set alight in the last scene's
        // chase has burnt out and been towed; burnt-out wrecks left at the kerb stay)
        sim.cue(Cue::Town(TownCue::Tow));
    }

    /// How black the picture is (0 to 1).
    pub(super) fn dip_fade(&self) -> f32 {
        match &self.dip {
            None => 0.0,
            Some(d) if d.t < OUT => d.t / OUT,
            Some(d) if d.t < OUT + HOLD => 1.0,
            Some(d) => (1.0 - (d.t - OUT - HOLD) / IN).clamp(0.0, 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hours apart either way round the clock, never more than twelve.
    #[test]
    fn hours_apart_go_the_short_way_round_the_clock() {
        assert_eq!(hours_apart(23.0, 1.0), 2.0);
        assert_eq!(hours_apart(1.0, 23.0), 2.0);
        assert_eq!(hours_apart(7.0, 19.0), 12.0);
        assert_eq!(hours_apart(9.5, 9.5), 0.0);
        for k in 0..96 {
            let (a, b) = (k as f32 * 0.25, (k * 7 % 96) as f32 * 0.25);
            let h = hours_apart(a, b);
            assert!((0.0..=12.0).contains(&h) && h == hours_apart(b, a));
        }
    }

    /// A dip fades out, holds black, and fades in: none before it, all black at the hold, the
    /// fade never outside 0 to 1, never lighter going out nor darker coming back.
    #[test]
    fn a_dip_fades_out_holds_black_and_fades_in() {
        let mut d = Director::default();
        assert_eq!(d.dip_fade(), 0.0);
        d.dip_to(Some("days-tue".into()), false);
        assert!(d.dip.as_ref().is_some_and(|x| x.scene.as_deref() == Some("days-tue") && !x.sleep && !x.black));
        let mut last = 0.0;
        let mut k = 0;
        while k as f32 * 0.05 < OUT + HOLD + IN + 0.5 {
            let t = k as f32 * 0.05;
            d.dip.as_mut().unwrap().t = t;
            let f = d.dip_fade();
            assert!((0.0..=1.0).contains(&f));
            if t <= OUT + HOLD {
                assert!(f >= last - 1e-6, "lighter while going out at {t}");
            } else {
                assert!(f <= last + 1e-6, "darker while coming back at {t}");
            }
            if t >= OUT && t <= OUT + HOLD - 1e-3 {
                assert_eq!(f, 1.0, "not black at {t}");
            }
            last = f;
            k += 1;
        }
        assert_eq!(last, 0.0);
        d.dip_to(None, true);
        assert!(d.dip.as_ref().is_some_and(|x| x.sleep && x.scene.is_none()));
    }
}
