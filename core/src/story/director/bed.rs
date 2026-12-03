//! Going to bed in the varder and getting up in the morning, as seen (`days.rs` has the night
//! itself: the day moving on). F at the bed (`sleep`): he walks the last step to the foot of the
//! varder's steps, goes up them, draws the doors open, steps in over the sill, and the doors close
//! behind him (the action `bed`, `gesture/varder.rs`); the camera has drawn back to the wagon. A
//! short beat of the night: the lamp is lit behind the glass of the doors and the back window
//! (the evening's light going on towards night if it is not dark yet), then it goes out, and the
//! dip to black (`dip.rs`) under which the night passes. In the morning (`wake_at_varder`) the
//! doors open and he comes out and down the steps, stops and stretches (`rise`), and play is his.
//! Space skips either. And the varder as the town shows it (`varder_show`): the doors, him
//! inside, the lamp lit in its windows once the evening has come in the days before the fair,
//! with a small marker at the foot of the steps (`render/varder.rs`).
use crate::footing::{self, Asker, Hint};
use super::*;
use crate::gesture::{BED, RISE};
use crate::varder::{self, Home};

/// The night's beat after the doors have closed: when the lamp is lit and put out, and when the
/// picture dips to black, seconds.
const LAMP_ON: f32 = 0.25;
const LAMP_OUT: f32 = 1.95;
const NIGHT: f32 = 2.25;
/// The hour the light goes on towards while the lamp is lit, from late afternoon on.
const DUSK: (f32, f32) = (15.0, 22.5);
/// How fast he walks the last step to the foot of the steps, m/s; and further than this from it
/// (or in a vehicle) he is put there (`story sleep` where he stands).
const STEP_V: f32 = 1.4;
const FAR: f32 = 6.0;
/// The shafts rest on the grass in front of the steps, either side of them: the half width
/// between them, and where their ends lie (assets/vardo.py); the point he goes round them by.
const SHAFTS: (f32, f32) = (0.34, 5.1);
const IN_FRONT: f32 = 5.3;
/// The marker at the foot of the steps shows within this many metres of it, and not within
/// reach of F there (the prompt is up).
const MARKER_SEEN: f32 = 140.0;
/// Play's camera when he is up: to his side away from the hearth, looking along the front of the
/// wagon and out over the green (behind him it would be in the wagon's box, and come down on his
/// head; on the other side, in the hearth's).
const PLAY_YAW: f32 = PI - 0.15;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// To the foot of the steps (`t` below zero), then up and in (`bed`).
    Up,
    /// The doors shut on him: the lamp, and the dip.
    Night,
    /// Out in the morning (`rise`).
    Wake,
}

#[derive(Clone, Debug)]
pub(super) struct BedRun {
    part: Part,
    t: f32,
    /// On the way to the foot of the steps: where he is, his speed, how long he has walked, and
    /// the point in front of the shafts' ends he goes round by.
    pos: Option<(f32, f32)>,
    via: Option<(f32, f32)>,
    v: f32,
    walked: f32,
    /// The camera as play had it when he turned in, eased from.
    cam0: Option<([f32; 3], [f32; 3])>,
    /// The dip to black has been asked for.
    dipped: bool,
}

impl BedRun {
    fn new(part: Part, t: f32) -> BedRun {
        BedRun { part, t, pos: None, via: None, v: 0.0, walked: 0.0, cam0: None, dipped: false }
    }
}

/// The varder's own state from frame to frame.
#[derive(Default)]
pub(super) struct Bed {
    run: Option<BedRun>,
    /// A scene's `act bed` has left him in the varder (not drawn), until its `act rise`, its
    /// end or a dip.
    pub(super) inside: bool,
    /// What the town showed of the varder this frame (`varder_show`, kept by `update`).
    pub(super) shown: varder::Show,
}

impl Director {
    /// He turns in (`sleep`): to the foot of the steps, up and in, the night's beat, the dip.
    pub(super) fn turn_in(&mut self) {
        if varder::home().is_none() {
            self.dip_to(None, true);
            return;
        }
        self.bed.run = Some(BedRun::new(Part::Up, -1.0));
    }

    /// Whether he is going to bed or getting up (the days wait meanwhile).
    pub(super) fn in_bed(&self) -> bool {
        self.bed.run.is_some()
    }

    /// The morning (or whenever he wakes there): he comes out of the varder, down its steps, and
    /// stretches; then play is his. For anything that has put him to bed under a dip of its own
    /// (the clock's dozing off) as well as the night (`days.rs` `night`): call it at black.
    pub(crate) fn wake_at_varder(&mut self, sim: &mut Sim) {
        self.bed.inside = false;
        let Some(h) = varder::home() else { return };
        let (x, z) = h.plan(varder::FOOT_DOWN, 0.0);
        teleport(sim, x, z, Home::OUT);
        // (play's camera behind him, looking out over the green, for when it is his)
        sim.cam.yaw = PLAY_YAW;
        sim.player.perf = crate::gesture::Perform { gesture: RISE, gesture_t: 0.0, ..Default::default() };
        self.acted = true;
        self.bed.run = Some(BedRun::new(Part::Wake, 0.0));
    }

    /// At black after the night's dip: the going to bed is over; he is at the foot of the steps
    /// (where a scene following on from the night finds him, `night`).
    pub(super) fn bed_end(&mut self, sim: &mut Sim) {
        if self.bed.run.take().is_some() || self.bed.inside {
            self.bed.inside = false;
            if let Some(h) = varder::home() {
                let (x, z) = h.plan(varder::FOOT_DOWN, 0.0);
                teleport(sim, x, z, Home::OUT);
            }
        }
        if matches!(sim.player.perf.gesture, BED | RISE) {
            sim.player.perf = Default::default();
        }
    }

    /// Whatever of it is under way stops (a scene begins or ends, the story is stopped): he is
    /// drawn again where he stands.
    pub(super) fn bed_clear(&mut self, sim: &mut Sim) {
        if self.bed.run.take().is_some() && matches!(sim.player.perf.gesture, BED | RISE) {
            sim.player.perf = Default::default();
        }
        self.bed.inside = false;
    }

    /// Each frame with no scene playing while he goes to bed or gets up (instead of the days'
    /// own: nothing is offered meanwhile).
    pub(super) fn bed_tick(&mut self, sim: &mut Sim, dt: f32) {
        let Some(mut b) = self.bed.run.take() else { return };
        let Some(h) = varder::home() else { return };
        self.control = true;
        self.days.at = None;
        sim.cue(Cue::Prompt(""));
        self.acted = true;
        let foot = h.plan(varder::FOOT_UP, 0.0);
        if b.cam0.is_none() {
            b.cam0 = Some(([sim.cam.pos.x, sim.cam.pos.y, sim.cam.pos.z], [sim.cam.target.x, sim.cam.target.y, sim.cam.target.z]));
        }
        // Space: to the dip at once going to bed; play at once getting up
        if self.skip_key {
            match b.part {
                Part::Up | Part::Night if !b.dipped => {
                    if b.t < 0.0 {
                        teleport(sim, foot.0, foot.1, Home::UP);
                    }
                    b.part = Part::Night;
                    b.t = NIGHT;
                }
                Part::Wake => {
                    self.wake_done(sim);
                    return;
                }
                _ => {}
            }
        }
        match b.part {
            Part::Up if b.t < 0.0 => self.walk_to_foot(sim, &mut b, foot, dt),
            Part::Up => {
                b.t += dt;
                if b.t >= crate::gesture::once(BED).unwrap_or(3.0) {
                    b.part = Part::Night;
                    b.t = 0.0;
                }
            }
            Part::Night => {
                b.t += dt;
                // (the light going on towards night while the lamp is lit, from late afternoon)
                if (LAMP_ON..LAMP_OUT).contains(&b.t) && self.hour >= DUSK.0 && self.hour < DUSK.1 {
                    let left = (LAMP_OUT - b.t).max(dt);
                    let dh = (DUSK.1 - self.hour) * (dt / left).min(1.0);
                    self.out.push(Out::Clock(dh));
                }
                if b.t >= NIGHT && !b.dipped {
                    b.dipped = true;
                    self.dip_to(None, true);
                }
            }
            Part::Wake => {
                b.t += dt;
                if b.t >= crate::gesture::once(RISE).unwrap_or(3.0) {
                    self.wake_done(sim);
                    return;
                }
            }
        }
        // his body: the walk up, or the action under way (held at its end, shut in, for the night)
        if b.t >= 0.0 {
            let (g, len) = if b.part == Part::Wake { (RISE, crate::gesture::once(RISE).unwrap_or(3.0)) } else { (BED, crate::gesture::once(BED).unwrap_or(3.0)) };
            let p = &mut sim.player;
            let (sx, sz) = if g == RISE { h.plan(varder::FOOT_DOWN, 0.0) } else { foot };
            p.x = sx;
            p.z = sz;
            p.y = footing::at(sx, sz, Asker::Walker, Hint::NONE).y;
            p.vy = 0.0;
            p.heading = if g == RISE { Home::OUT } else { Home::UP };
            p.speed = 0.0;
            p.moves.vx = 0.0;
            p.moves.vz = 0.0;
            p.moves.state = crate::sim::moves::Move::Ground;
            p.perf = crate::gesture::Perform { gesture: g, gesture_t: if b.part == Part::Night { len } else { b.t.min(len) }, ..Default::default() };
        }
        self.camera = Some(self.bed_camera(sim, &h, &b));
        self.bed.run = Some(b);
    }

    /// The last steps to the foot of the steps, slowing into it, and the turn to them. The
    /// steps stand between the shafts, which rest on the grass in front of them: from beside the
    /// wagon he goes round their ends (`IN_FRONT`) and up between them.
    fn walk_to_foot(&mut self, sim: &mut Sim, b: &mut BedRun, foot: (f32, f32), dt: f32) {
        let Some(h) = varder::home() else { return };
        let p = &mut sim.player;
        if p.car.is_some() || p.board.is_some() || (p.x - foot.0).hypot(p.z - foot.1) > FAR {
            teleport(sim, foot.0, foot.1, Home::UP);
            b.t = 0.0;
            return;
        }
        if b.pos.is_none() {
            // (where he is in the wagon's own plan: beside the shafts, or between them)
            let (mx, my) = (p.x - h.ox, h.oz - p.z);
            let between = my.abs() < SHAFTS.0 && mx > varder::TREADS[3].0;
            if !between && mx < SHAFTS.1 {
                b.via = Some(h.plan(IN_FRONT, 0.0));
            }
        }
        p.moves.vx = 0.0;
        p.moves.vz = 0.0;
        b.walked += dt;
        let (x, z) = *b.pos.get_or_insert((p.x, p.z));
        let to = b.via.unwrap_or(foot);
        let (dx, dz) = (to.0 - x, to.1 - z);
        let d = dx.hypot(dz);
        if b.via.is_some() && d < 0.2 {
            // (round the shafts' ends: on in between them)
            b.via = None;
        }
        if d > 0.03 && b.walked < 8.0 {
            let want = if b.via.is_some() { STEP_V } else { STEP_V.min(0.3 + d * 1.8) };
            b.v += (want - b.v).clamp(-4.0 * dt, 3.0 * dt);
            let step = (b.v * dt).min(d);
            let (nx, nz) = (x + dx / d * step, z + dz / d * step);
            b.pos = Some((nx, nz));
            let face = if b.via.is_some() { dx.atan2(dz) } else { lerp_angle(Home::UP, dx.atan2(dz), crate::math::smooth(d, 0.15, 0.6)) };
            p.heading = lerp_angle(p.heading, face, (7.0 * dt).min(1.0));
            p.speed = b.v;
            p.phase += b.v * dt * gait_rate(b.v);
            (p.x, p.z) = (nx, nz);
        } else {
            (p.x, p.z) = foot;
            b.pos = Some(foot);
            p.speed = 0.0;
            p.heading = lerp_angle(p.heading, Home::UP, (6.0 * dt).min(1.0));
            if wrap(Home::UP - p.heading).abs() < 0.07 {
                p.heading = Home::UP;
                b.t = 0.0;
            }
        }
        p.y = footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y;
        p.vy = 0.0;
    }

    /// Up and out: he is at the foot of the steps facing the green, the doors shut, and play is
    /// his (play's own camera behind him).
    fn wake_done(&mut self, sim: &mut Sim) {
        self.bed.run = None;
        if let Some(h) = varder::home() {
            let (x, z) = h.plan(varder::FOOT_DOWN, 0.0);
            let (p, y) = (&mut sim.player, footing::at(x, z, Asker::Walker, Hint::NONE).y);
            (p.x, p.z, p.y, p.heading, p.speed) = (x, z, y, Home::OUT, 0.0);
            sim.cam.yaw = PLAY_YAW;
        }
        sim.player.perf = Default::default();
        self.camera = None;
        self.control = false;
    }

    /// The camera: from play's own drawn back onto the front of the varder, from the hearth's
    /// side, a little further back over the night; in the morning the same, coming in a little,
    /// and at the end eased onto play's own behind him.
    fn bed_camera(&self, sim: &Sim, h: &Home, b: &BedRun) -> ([f32; 3], [f32; 3], f32) {
        let shot = |k: f32| {
            let e = h.at(7.0 + 1.6 * k, 2.7 + 1.5 * k, 2.55 + 0.5 * k);
            let t = h.at(2.1, 0.1, 1.6 + 0.1 * k);
            ([e.x, e.y, e.z], [t.x, t.y, t.z])
        };
        let mix = |a: ([f32; 3], [f32; 3]), b: ([f32; 3], [f32; 3]), k: f32| {
            let m = |p: [f32; 3], q: [f32; 3]| [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k, p[2] + (q[2] - p[2]) * k];
            (m(a.0, b.0), m(a.1, b.1))
        };
        let (eye, at) = match b.part {
            Part::Up => {
                let since = if b.t < 0.0 { b.walked } else { b.walked + b.t };
                let k = ease(since / 1.4);
                mix(b.cam0.unwrap_or_else(|| shot(0.0)), shot(0.0), k)
            }
            Part::Night => shot(ease(b.t / NIGHT)),
            Part::Wake => {
                let len = crate::gesture::once(RISE).unwrap_or(3.0);
                let s = shot(1.0 - 0.8 * ease((b.t - 0.7) / 2.0));
                let play = ([sim.cam.pos.x, sim.cam.pos.y, sim.cam.pos.z], [sim.cam.target.x, sim.cam.target.y, sim.cam.target.z]);
                mix(s, play, ease((b.t - (len - 0.9)) / 0.9))
            }
        };
        (eye, at, GAME_FOV)
    }

    /// What the town shows of the varder this frame (`render/varder.rs`): its doors as he goes in
    /// or out (by the action he is doing, wherever it is played: a stage's `act`, a cut scene's
    /// gesture, the night), him inside, the lamp, and the marker at the foot of its steps.
    pub(crate) fn varder_show(&self, sim: &Sim) -> varder::Show {
        let p = &sim.player.perf;
        let door = crate::gesture::varder_door(p.gesture, p.gesture_t).unwrap_or(0.0);
        let hidden = self.bed.inside || (matches!(p.gesture, BED | RISE) && crate::gesture::in_varder(p.gesture, p.gesture_t));
        // the lamp: lit once the evening has come in the days before the fair, and for the
        // night's beat whatever the hour; out at night once he has gone to bed, and by day
        let evening = self.hour >= 17.0 || (0.0..4.0).contains(&self.hour);
        let days = self.days_on();
        let lamp = match self.bed.run.as_ref() {
            Some(b) if b.part == Part::Night => (LAMP_ON..LAMP_OUT).contains(&b.t),
            Some(b) if b.part == Part::Wake => false,
            _ => days && evening && self.dip.is_none(),
        };
        let marker = varder::home().map(|h| h.plan(varder::FOOT_UP, 0.0)).filter(|m| {
            let d = (m.0 - sim.player.x).hypot(m.1 - sim.player.z);
            days && evening && self.run.is_none() && self.dip.is_none() && self.bed.run.is_none() && self.days.at != Some(Offer::Bed) && d < MARKER_SEEN
        });
        varder::Show { door, hidden, lamp, marker }
    }

    /// What the town shows of the varder, as it was worked out this frame (`update`).
    pub(crate) fn varder_shown(&self) -> varder::Show {
        self.bed.shown
    }

    /// Keeps this frame's (`update`, at its end).
    pub(super) fn keep_varder_show(&mut self, sim: &Sim) {
        self.bed.shown = self.varder_show(sim);
    }

    /// The snapshot's fields of it (a JSON fragment starting with a comma).
    pub(super) fn bed_snapshot(&self) -> String {
        let s = self.bed.shown;
        let part = match self.bed.run.as_ref().map(|b| b.part) {
            Some(Part::Up) => "up",
            Some(Part::Night) => "night",
            Some(Part::Wake) => "wake",
            None => "",
        };
        format!(",\"story_bed\":\"{}\",\"story_door\":{:.2},\"story_inside\":{},\"story_lamp\":{},\"story_bed_marker\":{}", part, s.door, s.hidden, s.lamp, s.marker.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days_on() -> (Director, Sim) {
        let mut sim = Sim::new(20271);
        let mut d = Director::default();
        d.hour = 18.0;
        d.set_day(&mut sim, "mon");
        d.hour = 18.0;
        (d, sim)
    }

    fn frames(d: &mut Director, sim: &mut Sim, secs: f32, mut f: impl FnMut(&Director, &Sim)) {
        let dt = 1.0 / 60.0;
        for _ in 0..(secs / dt) as usize {
            sim.step(&Input::default(), dt);
            d.update(sim, dt);
            f(d, sim);
        }
    }

    /// Turning in: he walks to the foot of the steps and goes up them and in, the doors open
    /// and close behind him and he is not drawn inside, the lamp is lit and goes out, the night
    /// passes under the dip; in the morning he comes out (the doors open and shut again) and
    /// down, and play is his at the foot of the steps, the next day at seven. The controls are
    /// the story's all the while, and the lamp and its marker are the evening's.
    #[test]
    fn he_goes_up_into_the_varder_for_the_night_and_comes_out_in_the_morning() {
        let (mut d, mut sim) = days_on();
        let h = varder::home().unwrap();
        // the evening: the lamp lit, the marker out at the foot of the steps from across the green
        let (fx, fz) = h.plan(varder::FOOT_UP, 0.0);
        teleport(&mut sim, fx + 20.0, fz, 0.0);
        frames(&mut d, &mut sim, 0.2, |_, _| {});
        let s = d.varder_show(&sim);
        assert!(s.lamp && s.marker.is_some() && s.door == 0.0 && !s.hidden, "{s:?}");
        // by day, none of it
        d.hour = 11.0;
        let s = d.varder_show(&sim);
        assert!(!s.lamp && s.marker.is_none(), "{s:?}");
        d.hour = 18.0;
        // F by the steps
        teleport(&mut sim, fx + 1.2, fz + 0.9, 1.0);
        frames(&mut d, &mut sim, 0.2, |_, _| {});
        assert_eq!(d.days.at, Some(Offer::Bed), "{}", d.snapshot());
        assert!(d.varder_show(&sim).marker.is_none(), "the marker over the prompt");
        d.sleep();
        let (mut opened, mut hid, mut lit, mut dark, mut black) = (0.0f32, false, false, false, false);
        frames(&mut d, &mut sim, 11.0, |d, sim| {
            let s = d.varder_show(sim);
            opened = opened.max(s.door);
            hid |= s.hidden;
            lit |= s.lamp && s.hidden;
            dark |= lit && !s.lamp;
            black |= d.dip_fade() >= 0.99;
            if d.dip_fade() < 0.99 && d.in_bed() {
                assert!(d.control, "the controls are not the story's while he turns in");
            }
        });
        assert!(opened > varder::OPEN * 0.95 && hid && lit && dark && black, "opened {opened} hid {hid} lit {lit} out {dark} black {black}");
        assert_eq!(field(&d, "story_day"), "tue");
        assert!((d.hour - 7.0).abs() < 1e-3, "woke at {}", d.hour);
        // the morning: out, the doors open and shut again, and play his at the foot of the steps
        let (mut out, mut opened, mut shut) = (false, 0.0f32, false);
        frames(&mut d, &mut sim, 6.0, |d, sim| {
            let s = d.varder_show(sim);
            out |= opened > 0.0 && !s.hidden;
            opened = opened.max(s.door);
            shut |= out && opened > 1.0 && s.door < 1e-3;
        });
        assert!(out && opened > 1.0 && shut, "out {out} opened {opened} shut {shut}");
        assert!(!d.in_bed() && !d.control && d.camera.is_none(), "{}", d.snapshot());
        let (dx, dz) = h.plan(varder::FOOT_DOWN, 0.0);
        assert!((sim.player.x - dx).hypot(sim.player.z - dz) < 0.3 && (sim.player.heading - Home::OUT).abs() < 0.1);
        assert_eq!(sim.player.perf.gesture, 0);
        assert!(!d.varder_show(&sim).lamp);
        assert!(field(&d, "story_door").starts_with("0.00") && field(&d, "story_inside") == "false");
    }

    /// Space skips: going to bed, to the dip at once; getting up, to play at once (at the foot of
    /// the steps, the doors shut, him drawn).
    #[test]
    fn space_skips_going_to_bed_and_getting_up() {
        let (mut d, mut sim) = days_on();
        let h = varder::home().unwrap();
        let (fx, fz) = h.plan(varder::FOOT_UP, 0.0);
        teleport(&mut sim, fx + 1.0, fz, 1.0);
        d.sleep();
        frames(&mut d, &mut sim, 0.5, |_, _| {});
        d.skip_key = true;
        let dt = 1.0 / 60.0;
        sim.step(&Input::default(), dt);
        d.update(&mut sim, dt);
        d.skip_key = false;
        assert!(d.dip.is_some(), "no dip on Space");
        frames(&mut d, &mut sim, 3.0, |_, _| {});
        assert_eq!(field(&d, "story_day"), "tue");
        frames(&mut d, &mut sim, 1.0, |_, _| {});
        assert!(d.in_bed(), "not getting up");
        d.skip_key = true;
        d.update(&mut sim, dt);
        assert!(!d.in_bed() && !d.varder_show(&sim).hidden && d.varder_show(&sim).door == 0.0);
    }

    /// The marker and the lamp are the days': none before 04 has begun them.
    #[test]
    fn no_lamp_before_the_days() {
        let mut sim = Sim::new(20272);
        let mut d = Director::default();
        d.hour = 20.0;
        let s = d.varder_show(&sim);
        assert!(!s.lamp && s.marker.is_none());
        sim.player.perf.gesture = crate::gesture::PEER;
        assert_eq!(d.varder_show(&sim).door, 0.0);
    }

    fn field(d: &Director, k: &str) -> String {
        let s = d.snapshot();
        let key = format!("\"{k}\":");
        let at = s.find(&key).map(|i| i + key.len()).unwrap_or(0);
        s[at..].trim_start_matches('"').split(['"', ',']).next().unwrap_or("").to_string()
    }
}
