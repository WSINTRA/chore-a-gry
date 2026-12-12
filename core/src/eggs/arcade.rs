//! Behind the pub, the third in a row: a fighting game of the arcades breaks in. Win three fair
//! fights on the trot in pubs' yards (a scene's fights and the Fair Field's are none of it: the
//! Fair Field's neither count nor break the run, a lost one in a yard does) and, once the third
//! has been settled and the ring has gone, the yard's light flickers, lightning comes down close
//! by with a crack of thunder and a white flash, and two strangers in fighting gis are stood
//! there: Ben (red, the showboat) and Why You? (white, deadly serious). The picture goes side
//! on, two big bars slam in at the top with the names, ROUND 1, FIGHT!, and the two of them take
//! him apart: his punches land and they feel them (the fight's own hit reactions), but their
//! bars barely move, and when one does go down a little its man stands back, smug, and it fills
//! up again. Neither can be put down. One of them throws a ball of light, the other spins a
//! kick and at the end comes up off the ground under his chin, and he is on the floor: K.O.,
//! PERFECT!, CONTINUE? and a count from nine that runs out. Another flash: they are gone, and he
//! gets up off the yard's floor. Nothing else is taken from him.
//!
//! Nothing tells the player any of it is there. The run is the town's to know (`Streak`, kept
//! with the world: it is heard in the middle of a step, `Event::BoutSettled`), and not saved; the
//! set piece is the feature's own (`Arcade`), held by the eggs (`eggs.rs`), drawn by
//! `render/eggs/arcade.rs` and the page's panel `arcade` (`main.js`). The two are the fight's own
//! hostile fighters (so that his blows land on them as on anybody and are no crime), stood by
//! the set piece whenever it has them do something of its own; their heads are kept clear and
//! his is kept off the floor until the end, which is the set piece's, not the fight's.
use crate::boxing::{Fighter, Style};
use crate::feature::{Page, StoryView};
use crate::footing::{self, Asker, Hint};
use crate::look::{CastId, Look};
use crate::ragdoll::fall::FallKind;
use crate::sim::{Cue, Event, Floored, Fx, HKind, Human, Known, Mine, Sim, TownCue, Whom};

/// Pub fights won on the trot that bring them.
pub(crate) const WINS: u8 = 3;
/// Seconds of each part: the light flickering before the strike; the bars, the names and the
/// call before the fight; the fight; on the floor under K.O. and PERFECT!; the count; after the
/// second strike, until the page is itself again.
pub(crate) const FLICKER: f32 = 1.8;
pub(crate) const INTRO: f32 = 5.0;
pub(crate) const FIGHT: f32 = 15.0;
pub(crate) const DOWN: f32 = 3.6;
pub(crate) const COUNT: f32 = 10.0;
pub(crate) const GONE: f32 = 3.0;
/// How far in front of him they are stood, and apart.
const STAND: (f32, f32) = (3.0, 0.85);
/// How far the camera stands off the line between him and them, how high, and when he is down.
const SIDE: (f32, f32) = (7.0, 1.7);
const SIDE_DOWN: (f32, f32) = (5.2, 1.9);
/// Where the stage may go (it is moved under the strike's flash, him with it): no further than
/// this from where he stood, metres; the ground clear for this far either side of the lane,
/// nothing over head height within `CROWN` of it (a tree's crown, an eave), and on the
/// camera's side nothing above `SIGHT` between it and them.
const STAGE_MOVE: f32 = 12.0;
const STAGE_WIDE: f32 = 0.9;
const CROWN: f32 = 3.5;
const SIGHT: f32 = 1.1;
/// The passers-by kept off it while it goes on: this far round the middle of the stage.
const CLEAR_R: f32 = 15.0;
/// How near (middle to middle) one of them may come to him, or to each other: never in one
/// another. And how far off him the other stands while one does a move of his own (out of its
/// way and of the picture's).
const GAP: f32 = 0.7;
const STAND_OFF: f32 = 2.2;
/// What his blows take off a bar (barely anything), and the bar under which its man has had
/// enough of being touched and stands back to fill it again, for this long.
const NICK: f32 = 0.025;
const SMUG_UNDER: f32 = 0.9;
const SMUG: f32 = 1.5;
/// What their punches, the ball and the kick take off his bar; it goes no lower than `FLOOR`
/// until the end.
const PUNCHED: f32 = 0.07;
const BLASTED: f32 = 0.22;
const FLOOR: f32 = 0.12;
/// The stage: how far along the lane from its middle anybody may go, how far off it he may go
/// before he is eased back and how hard (m/s a second for each metre over), and how far off it
/// the two are let go.
const STAGE: (f32, f32, f32, f32) = (3.8, 0.6, 20.0, 0.35);
/// The ball of light: how fast it goes, how long it lasts, how near it must pass to hit him;
/// and how far off him Ben stands back to throw it (so that it is seen to fly).
const BALL: (f32, f32, f32) = (6.0, 2.0, 0.75);
const THROW_FROM: f32 = 3.0;
/// The heads kept clear while it goes on, theirs and his (the end is the set piece's): each frame
/// a man's daze is set this far under nothing. `boxing` puts a man down when his reaches 1, adding
/// each blow's (well under 1) to it, and reads it nowhere else under a half; so no one blow, nor
/// two in a frame, puts anybody down.
const DAZE_HELD: f32 = -3.0;

/// The two, in order: Ben, Why You?.
pub(crate) const BEN: usize = 0;
pub(crate) const WHY: usize = 1;
/// Their names in `story/cast.txt`, and as the bars have them.
pub(crate) const WHO: [&str; 2] = ["ben", "whyyou"];
const NAMES: [&str; 2] = ["Ben", "Why You?"];

/// The run of pub fights won (the town's: kept with the world, `sim::Parts`).
#[derive(Default)]
pub(crate) struct Streak {
    /// Won on the trot in pubs' yards since the last loss there (or since they last came).
    pub(crate) wins: u8,
    /// The third has been settled: the set piece is to begin.
    pub(crate) due: bool,
}

/// The run so far.
pub(crate) fn streak(s: &dyn Known) -> u8 {
    s.parts().get::<Streak>().map_or(0, |st| st.wins)
}

/// To write: this file's, the feature's and the tests'.
pub(crate) fn mine(s: &mut Sim) -> &mut Streak {
    s.parts.own()
}

/// A fair fight settled (`app::systems::HEARS`): one won in a yard adds to the run, one lost
/// there ends it; the Fair Field's are none of it (a scene's are never told).
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    if let Event::BoutSettled { won, yard: true } = *ev {
        let st = mine(s);
        if won {
            st.wins += 1;
            if st.wins >= WINS {
                st.wins = 0;
                st.due = true;
            }
        } else {
            st.wins = 0;
        }
    }
}

/// Where the set piece is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Phase {
    #[default]
    Idle,
    Flicker,
    Intro,
    Fight,
    Down,
    Count,
    Gone,
}

impl Phase {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Phase::Idle => "idle",
            Phase::Flicker => "flicker",
            Phase::Intro => "intro",
            Phase::Fight => "fight",
            Phase::Down => "down",
            Phase::Count => "count",
            Phase::Gone => "gone",
        }
    }

    fn len(self) -> f32 {
        match self {
            Phase::Idle => f32::INFINITY,
            Phase::Flicker => FLICKER,
            Phase::Intro => INTRO,
            Phase::Fight => FIGHT,
            Phase::Down => DOWN,
            Phase::Count => COUNT,
            Phase::Gone => GONE,
        }
    }

    fn next(self) -> Phase {
        match self {
            Phase::Idle => Phase::Idle,
            Phase::Flicker => Phase::Intro,
            Phase::Intro => Phase::Fight,
            Phase::Fight => Phase::Down,
            Phase::Down => Phase::Count,
            Phase::Count => Phase::Gone,
            Phase::Gone => Phase::Idle,
        }
    }
}

/// Their moves (each its own look and timing, `render/eggs/arcade.rs`): Ben's ball of light
/// thrown from both hands ("Howay ball!"); Why You?'s kick spun on one foot ("Whirlygig!") and
/// his fist up from under, off the ground ("Up the bank!"), the last of the fight.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Special {
    Ball,
    Spin,
    Rise,
}

impl Special {
    /// The man whose it is, his line, and how long it takes.
    fn of(self) -> (usize, &'static str, f32) {
        match self {
            Special::Ball => (BEN, "ball", 1.3),
            Special::Spin => (WHY, "whirlygig", 1.3),
            Special::Rise => (WHY, "bank", 1.5),
        }
    }
}

/// The fight's turns of their own: seconds into it, and which.
const SCRIPT: [(f32, Special); 4] = [(3.0, Special::Ball), (7.0, Special::Spin), (10.5, Special::Ball), (FIGHT - 1.5, Special::Rise)];

/// How one of them is drawn over his figure (`render/eggs/arcade.rs`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    /// Winding up the ball between his hands (0..1), then thrown (1).
    Throw(f32),
    /// Spun round on one foot, the other leg out: how far round, radians.
    Spin(f32),
    /// Up off the ground, a fist over his head: how far up, 0..1.
    Rise(f32),
}

/// What the set piece hands the renderer each frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Show {
    /// The lightning: where it came down, which strike it is, and seconds since.
    pub bolt: Option<([f32; 3], u32, f32)>,
    /// The ball of light, where it is.
    pub ball: Option<[f32; 3]>,
    /// The yard's light flickering: where, and how lit now (0..1).
    pub lamp: Option<([f32; 3], f32)>,
    /// The two, by id, and what each is doing of the set piece's own.
    pub men: Vec<(u32, Act)>,
}

#[derive(Clone, Copy, Debug)]
struct Ball {
    at: [f32; 3],
    v: (f32, f32),
    t: f32,
}

/// The set piece (the eggs' own: `Eggs::arcade`).
#[derive(Default)]
pub(crate) struct Arcade {
    pub(crate) phase: Phase,
    /// Seconds into the part it is in, and the game's time last seen.
    t: f32,
    last_t: f32,
    /// Where it happens (where he stood), and the way he looked.
    at: (f32, f32),
    face: f32,
    men: [Option<Mine<Human>>; 2],
    /// The bars: his, Ben's, Why You?'s (0..1).
    pub(crate) bars: [f32; 3],
    /// Seconds left of each man standing back, smug, his bar filling.
    smug: [f32; 2],
    /// The fight's counts of his blows landed and theirs taken, last seen.
    seen: (u32, u32),
    /// The next of `SCRIPT`, and the one under way (its seconds in, and whether it has had its
    /// moment).
    next: usize,
    special: Option<(Special, f32, bool)>,
    ball: Option<Ball>,
    /// Lightning strikes so far, where the last came down and when (`t` of the set piece's own
    /// clock: `clock`).
    strikes: u32,
    bolt: Option<([f32; 3], f32)>,
    clock: f32,
    /// The camera: the line of the fight from him to them as they squared up (a fighting game's
    /// lane they fight along, fixed at the strike), which side of it the camera keeps to (the
    /// one with room), the middle of the fight then, and where the camera is (eased).
    axis: (f32, f32),
    side: f32,
    home: (f32, f32),
    cam: Option<([f32; 3], [f32; 3])>,
    /// Lines asked for this time (bits).
    said: u32,
    /// Times it has come (for the harness).
    pub(crate) played: u32,
    /// The page has been told it is on (and so must be told when it is not).
    told: bool,
}

/// The barks scene's lines: who, key.
const LINES: [(usize, &str); 8] = [(BEN, "howay"), (WHY, "three"), (BEN, "is-that-it"), (BEN, "ball"), (WHY, "whirlygig"), (WHY, "bank"), (BEN, "next-week"), (WHY, "hyem")];

impl Arcade {
    /// It is on.
    pub(crate) fn on(&self) -> bool {
        self.phase != Phase::Idle
    }

    /// How many of the two are stood about now.
    pub(crate) fn men(&self, sim: &Sim) -> usize {
        self.men.iter().flatten().filter(|m| sim.person(m.id()).is_some_and(|h| !h.remove)).count()
    }

    /// Begins it where he stands (harness: `eggs arcade fire`; in play, the run's third).
    pub(crate) fn begin(&mut self, sim: &mut Sim) {
        self.end(sim);
        let p = sim.him();
        *self = Arcade { played: self.played + 1, phase: Phase::Flicker, at: (p.x, p.z), face: p.heading, last_t: sim.time, bars: [1.0; 3], side: 1.0, ..Arcade::default() };
        sim.show(Fx::Sound { name: "thunder", vol: 0.35 });
    }

    /// Ends it now, whatever part it is in: the two gone, the fight's hold on them let go.
    pub(crate) fn end(&mut self, sim: &mut Sim) {
        for m in self.men.iter_mut() {
            if let Some(who) = m.take() {
                crate::fight::mine(sim).set_fighter(who.id(), None);
                sim.send_off(who);
            }
        }
        self.phase = Phase::Idle;
        self.special = None;
        self.ball = None;
        Self::let_go(sim);
    }

    /// The heads held clear, theirs and his, from the strike to the end of the fight (the end is
    /// the set piece's): `DAZE_HELD`, and neither of them out of it or leaving.
    fn hold_heads(&self, sim: &mut Sim) {
        let b = crate::fight::mine(sim);
        b.me.daze = DAZE_HELD;
        for who in self.men.iter().flatten() {
            if let Some(f) = b.fighter_mut(who.id()) {
                f.daze = DAZE_HELD;
                f.out = false;
                f.leave = false;
            }
        }
    }

    /// His head as the fight's own again (it was held clear: `DAZE_HELD`).
    fn let_go(sim: &mut Sim) {
        let b = crate::fight::mine(sim);
        b.me.daze = b.me.daze.max(0.0);
    }

    /// Every frame (`Eggs::after_story`).
    pub(crate) fn tick(&mut self, sim: &mut Sim, story: &dyn StoryView) {
        let dt = (sim.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = sim.time;
        self.clock += dt;
        if !self.on() {
            if std::mem::take(&mut mine(sim).due) {
                // (only on foot, out of a scene and with nobody after him: else the run is spent)
                let p = sim.him();
                if p.car.is_none() && !p.dead && !p.down && !story.active() && sim.wanted() == 0 && !sim.shielded() {
                    self.begin(sim);
                }
            }
            return;
        }
        // a scene, his death or a car takes it away
        if sim.him().dead || story.active() || (sim.him().car.is_some() && self.phase != Phase::Gone) {
            self.end(sim);
            return;
        }
        self.t += dt;
        if self.t >= self.phase.len() {
            self.t -= self.phase.len();
            self.phase = self.phase.next();
            self.enter(sim);
            if !self.on() {
                return;
            }
        }
        if matches!(self.phase, Phase::Intro | Phase::Fight) {
            crate::fight::mine(sim).unreported();
            self.hold_heads(sim);
        }
        if matches!(self.phase, Phase::Intro | Phase::Fight | Phase::Down | Phase::Count) {
            self.clear_round(sim, false);
        }
        match self.phase {
            Phase::Intro => self.intro(sim),
            Phase::Fight => self.fight(sim, dt),
            Phase::Down | Phase::Count => self.over(sim),
            _ => {}
        }
        self.fly(sim, dt);
        self.camera(sim, dt);
    }

    /// Into a new part.
    fn enter(&mut self, sim: &mut Sim) {
        match self.phase {
            Phase::Intro => self.strike(sim),
            Phase::Fight => {
                self.seen = (crate::fight::of(sim).landed, crate::fight::of(sim).taken);
                for k in 0..2 {
                    self.stand(sim, k, false, 0);
                }
            }
            Phase::Down => {
                Self::let_go(sim);
                // (the fight's hold on them let go: they are the set piece's, stood over him)
                for k in 0..2 {
                    if let Some(who) = self.men[k] {
                        crate::fight::mine(sim).set_fighter(who.id(), None);
                    }
                }
                self.special = None;
                self.ball = None;
                self.bars[0] = 0.0;
                self.bars[1] = 1.0;
                self.bars[2] = 1.0;
                sim.show(Fx::Sound { name: "ko", vol: 1.0 });
            }
            Phase::Gone => {
                let at = self.middle(sim);
                self.strike_at(sim, at);
                for m in self.men.iter_mut() {
                    if let Some(who) = m.take() {
                        sim.send_off(who);
                    }
                }
            }
            _ => {}
        }
    }

    /// The lightning, the thunder, the flash: the two are stood there. Under the flash the
    /// fight's stage is set: a clear lane near where he stood (`stage`), him on its end facing
    /// along it, and the passers-by off it.
    fn strike(&mut self, sim: &mut Sim) {
        let (px, pz, a, side) = match Self::stage(sim, self.at, self.face) {
            Some(st) => st,
            None => {
                // (nowhere clear: where he stands, in front of him, or to a side or behind
                // where there is room, out of every wall)
                let (px, pz) = self.at;
                let h = self.face;
                let spot = [0.0f32, 1.57, -1.57, 3.14].into_iter().map(|turn| h + turn).find(|a| {
                    let (fx, fz) = (a.sin(), a.cos());
                    [-1.0f32, 1.0].iter().all(|s| {
                        let (x, z) = (px + fx * STAND.0 + fz * STAND.1 * s, pz + fz * STAND.0 - fx * STAND.1 * s);
                        !sim.world().inside_solid(x, z, -0.4)
                    })
                });
                (px, pz, spot.unwrap_or(h), 0.0)
            }
        };
        if (px - self.at.0).hypot(pz - self.at.1) > 0.05 {
            sim.stand_him(px, pz, a);
        } else {
            sim.face_him(a);
        }
        (self.at, self.face) = ((px, pz), a);
        let (fx, fz) = (a.sin(), a.cos());
        for k in 0..2 {
            let s = if k == BEN { 1.0 } else { -1.0 };
            let (x, z) = (px + fx * STAND.0 + fz * STAND.1 * s, pz + fz * STAND.0 - fx * STAND.1 * s);
            let who = sim.bring_person(HKind::Ped, x, z);
            if let Some(m) = sim.mine(who) {
                m.look = Look::Cast(if k == BEN { CastId::Ben } else { CastId::WhyYou });
                m.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                m.heading = (px - x).atan2(pz - z);
                m.actor = true;
            }
            // the fight's own men from the first (his blows on them are no crime), held still
            // by the set piece until the bell
            let mut f = Fighter::hostile(if k == BEN { Style::BigLad } else { Style::Boxer });
            f.name = NAMES[k];
            crate::fight::mine(sim).set_fighter(who.id(), Some(Box::new(f)));
            self.men[k] = Some(who);
        }
        let at = self.middle(sim);
        self.strike_at(sim, [at[0] + fx * 1.2, at[1], at[2] + fz * 1.2]);
        // the camera's side: the one with more room to stand back in
        self.axis = (fx, fz);
        let (mx, mz) = ((px + at[0]) * 0.5, (pz + at[2]) * 0.5);
        // (the side with more open ground: a fan of points out to twice its distance, along the
        // lane both ways too, nothing on them above the knee)
        let room = |side: f32| {
            let (nx, nz) = (fz * side, -fx * side);
            let mut n = 0;
            for i in 1..=6 {
                for a in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
                    let d = SIDE.0 * 2.0 * i as f32 / 6.0;
                    if Self::open(sim, mx + nx * d + fx * a * d, mz + nz * d + fz * a * d) {
                        n += 1;
                    }
                }
            }
            n
        };
        self.side = if side != 0.0 { side } else if room(-1.0) > room(1.0) { -1.0 } else { 1.0 };
        self.home = (mx, mz);
        // nobody comes to watch, and whoever is about is gone in the flash
        crate::fight::with(sim, |b, s| b.unwatched(s));
        self.clear_round(sim, true);
    }

    /// Where the stage goes: him at a point, facing along the lane (they stand at its other
    /// end), and the camera's side of it. The nearest to where he stood (no further than
    /// `STAGE_MOVE`) whose lane is clear (`stage_clear`), his own spot and the way he faces
    /// first; none if nowhere is.
    fn stage(sim: &mut Sim, at: (f32, f32), face: f32) -> Option<(f32, f32, f32, f32)> {
        let gy = footing::at(at.0, at.1, Asker::Walker, Hint::NONE).y;
        // (the pub's ring of stakes and rope, drawn where the bout was and no wall of the map's)
        let ring = crate::fight::with(sim, |b, s| b.ring_at(s));
        let sim = &*sim;
        let rings = [0.0f32, 1.5, 3.0, 4.5, 6.0, 7.5, STAGE_MOVE];
        for r in rings {
            let n = if r == 0.0 { 1 } else { 12 };
            for i in 0..n {
                let b = face + i as f32 * std::f32::consts::TAU / n as f32;
                let (x, z) = (at.0 + b.sin() * r, at.1 + b.cos() * r);
                if sim.world().inside_solid(x, z, -0.4) {
                    continue;
                }
                for j in 0..8 {
                    let a = face + j as f32 * std::f32::consts::FRAC_PI_4;
                    for side in [1.0f32, -1.0] {
                        if Self::stage_clear(sim, (x, z), a, side, gy, ring) {
                            return Some((x, z, a, side));
                        }
                    }
                }
            }
        }
        None
    }

    /// A stage with him at `at` facing `a` and the camera on `side` would be clear: the lane all
    /// along and `STAGE_WIDE` either side of it level with `gy`, nothing in the way on it, and
    /// nothing over head height within `CROWN` (no tree's crown, no eave), nor across a pub's
    /// `ring` of rope; on the camera's side nothing above `SIGHT` (nor that rope) between it and
    /// them, and room for it to stand, under open sky.
    fn stage_clear(sim: &Sim, at: (f32, f32), a: f32, side: f32, gy: f32, ring: Option<(f32, f32)>) -> bool {
        let rope = crate::fight::RING + 0.6;
        let on_rope = |x: f32, z: f32| ring.is_some_and(|(rx, rz)| ((x - rx).hypot(z - rz) - rope).abs() < 0.7);
        let w = sim.world();
        let ground = |x: f32, z: f32| footing::at(x, z, Asker::Walker, Hint::NONE).y;
        let (ux, uz) = (a.sin(), a.cos());
        let (nx, nz) = (uz * side, -ux * side);
        let (cx, cz) = (at.0 + ux * STAND.0 * 0.5, at.1 + uz * STAND.0 * 0.5);
        let steps = ((STAGE.0 + 0.6) / 0.6).ceil() as i32;
        for i in -steps..=steps {
            let along = i as f32 * 0.6;
            for o in [-STAGE_WIDE, 0.0, STAGE_WIDE] {
                let (x, z) = (cx + ux * along + uz * o, cz + uz * along - ux * o);
                let g = ground(x, z);
                if (g - gy).abs() > 0.8 || on_rope(x, z) || w.blocked(x, z, 0.45) || w.max_height(x, z, CROWN) > g + 2.3 {
                    return false;
                }
            }
        }
        // (nor the lane inside the ring and out of it at once: across its rope)
        if let Some((rx, rz)) = ring {
            let inside = |x: f32, z: f32| (x - rx).hypot(z - rz) < rope;
            let (a0, a1) = ((cx - ux * (STAGE.0 + 0.6), cz - uz * (STAGE.0 + 0.6)), (cx + ux * (STAGE.0 + 0.6), cz + uz * (STAGE.0 + 0.6)));
            if inside(a0.0, a0.1) != inside(a1.0, a1.1) {
                return false;
            }
        }
        for i in 1..=7 {
            let d = SIDE.0 * i as f32 / 7.0;
            for along in [-2.0f32, 0.0, 2.0] {
                let (x, z) = (cx + nx * d + ux * along, cz + nz * d + uz * along);
                if on_rope(x, z) || w.max_height(x, z, 0.3) > ground(x, z) + SIGHT {
                    return false;
                }
            }
        }
        let (x, z) = (cx + nx * SIDE.0, cz + nz * SIDE.0);
        Self::open(sim, x, z) && w.max_height(x, z, CROWN) < ground(x, z) + 2.3
    }

    /// The passers-by off the stage: the town's people within `CLEAR_R` of its middle (not the
    /// two, nobody's own, nobody in a fight), all of them (under the strike's flash) or those
    /// out of sight.
    fn clear_round(&self, sim: &mut Sim, all: bool) {
        let (cx, cz) = self.home;
        let ours: Vec<u32> = self.men.iter().flatten().map(|m| m.id()).collect();
        let fight = crate::fight::of(sim);
        let off: Vec<u32> = sim
            .people()
            .iter()
            .filter(|h| h.kind == HKind::Ped && !h.actor && !ours.contains(&h.id) && fight.fighter(h.id).is_none() && (h.x - cx).hypot(h.z - cz) < CLEAR_R && (all || !sim.in_sight(h.x, h.z, 1.0)))
            .map(|h| h.id)
            .collect();
        if !off.is_empty() {
            sim.cued().cue(Cue::Town(TownCue::PeopleGone(&off)));
        }
    }

    /// A fighting game's stage: the fight kept to the lane they squared up along, so it stays
    /// side on to the picture and they do not go circling off into a hedge. The two are the set
    /// piece's own and are held on it (free along it, a little either side of it); he is eased
    /// back to it (a knock's carry, `Sim::shove`) when he gets off it or too far along it.
    fn on_the_stage(&self, sim: &mut Sim, dt: f32) {
        let ((ux, uz), (sx, sz)) = (self.axis, self.home);
        let place = |x: f32, z: f32| ((x - sx) * ux + (z - sz) * uz, (x - sx) * uz - (z - sz) * ux);
        let over = |v: f32, most: f32| (v.abs() - most).clamp(0.0, 2.0) * v.signum();
        let (along, off) = place(sim.him().x, sim.him().z);
        let (a, o) = (over(along, STAGE.0), over(off, STAGE.1));
        if a != 0.0 || o != 0.0 {
            let k = -STAGE.2 * dt;
            sim.shove(Whom::Him, (ux * a + uz * o) * k, (uz * a - ux * o) * k);
        }
        for who in self.men.iter().flatten() {
            let Some(m) = sim.mine(*who) else { continue };
            let (along, off) = place(m.x, m.z);
            let (a, o) = (over(along, STAGE.0), over(off, STAGE.3));
            if a != 0.0 || o != 0.0 {
                let (x, z) = (m.x - ux * a - uz * o, m.z - uz * a + ux * o);
                m.x = x;
                m.z = z;
                m.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
            }
        }
        // and nobody in anybody: each of the two kept `GAP` off him, and off each other (the
        // one after the first stepped back), out along the line between them
        let him = (sim.him().x, sim.him().z);
        let first = self.men[0].and_then(|m| sim.person(m.id())).map(|h| (h.x, h.z));
        for (k, who) in self.men.iter().enumerate() {
            let Some(who) = who else { continue };
            let others: Vec<(f32, f32)> = if k == 1 { [Some(him), first].into_iter().flatten().collect() } else { vec![him] };
            let Some(m) = sim.person(who.id()) else { continue };
            let (mut x, mut z) = (m.x, m.z);
            for (ox, oz) in others {
                let (dx, dz) = (x - ox, z - oz);
                let d = dx.hypot(dz);
                if d < GAP {
                    // (right on top: out along the lane, away from the middle)
                    let (wx, wz) = if d > 0.01 { (dx / d, dz / d) } else { let s = if (x - sx) * ux + (z - sz) * uz >= 0.0 { 1.0 } else { -1.0 }; (ux * s, uz * s) };
                    (x, z) = (ox + wx * GAP, oz + wz * GAP);
                }
            }
            if (x, z) != (m.x, m.z) && !sim.world().inside_solid(x, z, 0.0) {
                if let Some(m) = sim.mine(*who) {
                    m.x = x;
                    m.z = z;
                    m.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                }
            }
        }
    }

    /// Open ground at a point: nothing solid on it, nor anything above the knee within a step.
    fn open(sim: &Sim, x: f32, z: f32) -> bool {
        let w = sim.world();
        !w.blocked(x, z, 0.6) && w.max_height(x, z, 0.7) < footing::at(x, z, Asker::Walker, Hint::NONE).y + 0.6
    }

    /// Lightning down at a point: the flash and the crack of it.
    fn strike_at(&mut self, sim: &mut Sim, at: [f32; 3]) {
        self.strikes += 1;
        self.bolt = Some((at, self.clock));
        sim.show(Fx::Sound { name: "thunder", vol: 1.3 });
        sim.shake(0.5);
    }

    /// Between the two of them, on the ground (or where he stood if they have gone).
    fn middle(&self, sim: &Sim) -> [f32; 3] {
        let ps: Vec<&Human> = self.men.iter().flatten().filter_map(|m| sim.person(m.id())).collect();
        let (x, z) = if ps.is_empty() { self.at } else { (ps.iter().map(|h| h.x).sum::<f32>() / ps.len() as f32, ps.iter().map(|h| h.z).sum::<f32>() / ps.len() as f32) };
        [x, footing::at(x, z, Asker::Walker, Hint::NONE).y, z]
    }

    /// Asks for one of the lines (once a time).
    fn say(&mut self, sim: &mut Sim, k: usize) {
        if self.said & (1 << k) == 0 {
            self.said |= 1 << k;
            let (who, key) = LINES[k];
            sim.cued().cue(Cue::Bark(WHO[who], key));
        }
    }

    /// Stands man `k` still for the set piece (`hold`), with a gesture, or lets the fight have him.
    fn stand(&mut self, sim: &mut Sim, k: usize, hold: bool, gesture: u8) {
        let (px, pz) = (sim.him().x, sim.him().z);
        let Some(m) = self.men[k].and_then(|who| sim.mine(who)) else { return };
        m.actor = hold;
        m.gesture = gesture;
        if hold {
            m.speed = 0.0;
            m.heading = crate::math::lerp_angle(m.heading, (px - m.x).atan2(pz - m.z), 0.2);
        }
    }

    fn intro(&mut self, sim: &mut Sim) {
        // Ben shows off (an arm up), Why You? stands with his arms folded
        self.stand(sim, BEN, true, crate::gesture::WINARM);
        self.stand(sim, WHY, true, 2);
        if self.t > 0.2 {
            self.say(sim, 0);
        }
        if self.t > 2.6 {
            self.say(sim, 1);
        }
    }

    fn fight(&mut self, sim: &mut Sim, dt: f32) {
        self.on_the_stage(sim, dt);
        // his blows: barely anything off the bar of the man he is squared up to; theirs on him
        let (landed, taken, target) = (crate::fight::of(sim).landed, crate::fight::of(sim).taken, crate::fight::of(sim).target);
        let hit = landed.saturating_sub(self.seen.0);
        let got = taken.saturating_sub(self.seen.1);
        self.seen = (landed, taken);
        if hit > 0 {
            if let Some(k) = (0..2).find(|k| self.men[*k].is_some_and(|m| m.id() == target)) {
                self.bars[1 + k] = (self.bars[1 + k] - NICK * hit as f32).max(0.0);
            }
        }
        if got > 0 {
            sim.show(Fx::Sound { name: "arcadehit", vol: 0.8 });
            self.bars[0] = (self.bars[0] - PUNCHED * got as f32).max(FLOOR);
        }
        // a bar gone down a little: its man stands back, smug, and it fills again
        for k in 0..2 {
            let busy = self.special.is_some_and(|s| s.0.of().0 == k);
            if self.smug[k] <= 0.0 && self.bars[1 + k] < SMUG_UNDER && !busy {
                self.smug[k] = SMUG;
                if k == BEN {
                    self.say(sim, 2);
                }
            }
            if self.smug[k] > 0.0 {
                self.smug[k] -= dt;
                self.bars[1 + k] = (self.bars[1 + k] + dt * 0.2 / SMUG).min(1.0);
                if self.smug[k] <= 0.0 {
                    self.bars[1 + k] = 1.0;
                    self.stand(sim, k, false, 0);
                } else {
                    self.stand(sim, k, true, if k == BEN { crate::gesture::CHEER } else { 2 });
                }
            }
        }
        // their moves, in turn
        if self.special.is_none() && self.next < SCRIPT.len() && self.t >= SCRIPT[self.next].0 {
            let mv = SCRIPT[self.next].1;
            self.next += 1;
            let (k, _, _) = mv.of();
            self.smug[k] = 0.0;
            self.special = Some((mv, 0.0, false));
            self.say(sim, match mv {
                Special::Ball => 3,
                Special::Spin => 4,
                Special::Rise => 5,
            });
        }
        if let Some((mv, t, done)) = self.special {
            let (k, _, len) = mv.of();
            let t = t + dt;
            self.stand_off(sim, 1 - k, dt);
            let done = self.special_step(sim, mv, k, t, done, dt);
            self.special = Some((mv, t, done));
            if t >= len {
                self.special = None;
                self.stand(sim, k, false, 0);
                if self.smug[1 - k] <= 0.0 {
                    self.stand(sim, 1 - k, false, 0);
                }
                if mv == Special::Rise {
                    // (whatever came of it, that is the end of the fight)
                    if !sim.him().down {
                        self.floor_him(sim, k);
                    }
                    self.t = self.phase.len();
                }
            }
        }
    }

    /// Man `k` stands off while the other does a move of his own: held, and stepped back along
    /// the line from him to `STAND_OFF`, out of its way and of the picture's.
    fn stand_off(&mut self, sim: &mut Sim, k: usize, dt: f32) {
        self.stand(sim, k, true, 0);
        let (px, pz) = (sim.him().x, sim.him().z);
        let Some(who) = self.men[k] else { return };
        let Some(m) = sim.person(who.id()) else { return };
        let (dx, dz) = (m.x - px, m.z - pz);
        let d = dx.hypot(dz).max(0.01);
        if d < STAND_OFF {
            let step = (STAND_OFF - d).min(3.0 * dt);
            let (x, z) = (m.x + dx / d * step, m.z + dz / d * step);
            if !sim.world().inside_solid(x, z, 0.0) {
                if let Some(m) = sim.mine(who) {
                    m.x = x;
                    m.z = z;
                    m.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                }
            }
        }
    }

    /// One step of a move of theirs, `t` seconds in; says whether it has had its moment.
    fn special_step(&mut self, sim: &mut Sim, mv: Special, k: usize, t: f32, done: bool, dt: f32) -> bool {
        let Some(who) = self.men[k] else { return true };
        let (px, pz) = (sim.him().x, sim.him().z);
        let Some(m) = sim.mine(who) else { return true };
        m.actor = true;
        m.gesture = 0;
        m.speed = 0.0;
        let (mx, my, mz) = (m.x, m.y, m.z);
        let (dx, dz) = (px - mx, pz - mz);
        let d = dx.hypot(dz).max(0.01);
        m.heading = (dx).atan2(dz);
        match mv {
            Special::Ball => {
                // stood back off him while he winds it up, so that it is seen to fly: Ben steps
                // back, and the charge of it holds him off (pushed back along the line, so that
                // there is room even with Ben at the end of the stage)
                if !done && d < THROW_FROM {
                    sim.shove(Whom::Him, dx / d * 14.0 * dt, dz / d * 14.0 * dt);
                    let step = (THROW_FROM - d).min(4.0 * dt);
                    let (nx, nz) = (mx - dx / d * step, mz - dz / d * step);
                    if !sim.world().inside_solid(nx, nz, 0.0) {
                        if let Some(m) = sim.mine(who) {
                            m.x = nx;
                            m.z = nz;
                            m.y = footing::at(nx, nz, Asker::Walker, Hint::NONE).y;
                        }
                    }
                }
                let (mx, mz) = sim.person(who.id()).map_or((mx, mz), |h| (h.x, h.z));
                let (dx, dz) = (px - mx, pz - mz);
                let d = dx.hypot(dz).max(0.01);
                // (thrown once wound up and stood off him, or at the latest a moment later)
                if !done && t >= 0.7 && (d >= THROW_FROM - 0.4 || t >= 0.95) {
                    let at = [mx + dx / d * 0.6, my + 1.2, mz + dz / d * 0.6];
                    self.ball = Some(Ball { at, v: (dx / d * BALL.0, dz / d * BALL.0), t: 0.0 });
                    sim.show(Fx::Sound { name: "blast", vol: 1.0 });
                    return true;
                }
                done
            }
            Special::Spin | Special::Rise => {
                // in at him in a rush (`want` off him, middle to middle: the kick's foot or the
                // fist where he is), or a step back if he is in too close, until its moment;
                // the fist goes on after him until it has landed
                let want = if mv == Special::Spin { 1.0 } else { 0.8 };
                let moment = if mv == Special::Spin { 0.65 } else { 0.45 };
                if !done && (t < moment || mv == Special::Rise) && (d - want).abs() > 0.02 {
                    let gap = d - want;
                    let step = if gap > 0.0 { (gap * (t / 0.3).min(1.0) * 0.5).min(gap) } else { (gap * 0.5).max(-2.0 * dt) };
                    let (nx, nz) = (mx + dx / d * step, mz + dz / d * step);
                    if !sim.world().inside_solid(nx, nz, 0.0) {
                        if let Some(m) = sim.mine(who) {
                            m.x = nx;
                            m.z = nz;
                            m.y = footing::at(nx, nz, Asker::Walker, Hint::NONE).y;
                        }
                    }
                }
                if t >= moment && !done {
                    let reach = if mv == Special::Spin { 1.45 } else { 1.2 };
                    if mv == Special::Rise && d >= reach && !sim.him().down {
                        // (not there yet: after him)
                        return false;
                    }
                    if d < reach && !sim.him().down {
                        if mv == Special::Spin {
                            sim.shove(Whom::Him, dx / d * 5.5, dz / d * 5.5);
                            sim.show(Fx::Hurt);
                            sim.show(Fx::Sound { name: "arcadehit", vol: 1.2 });
                            sim.shake(0.3);
                            self.bars[0] = (self.bars[0] - BLASTED).max(FLOOR);
                        } else {
                            self.floor_him(sim, k);
                        }
                    } else if mv == Special::Spin {
                        sim.show(Fx::Sound { name: "swish", vol: 1.0 });
                    }
                    return true;
                }
                done
            }
        }
    }

    /// The end of the fight: man `k` puts him on the floor, and he stays there until they have
    /// gone (the ragdoll's fall, as any knockdown, `Sim::floor`).
    fn floor_him(&mut self, sim: &mut Sim, k: usize) {
        let (px, pz) = (sim.him().x, sim.him().z);
        let (mx, mz) = self.men[k].and_then(|m| sim.person(m.id())).map_or((px - 1.0, pz), |h| (h.x, h.z));
        let (dx, dz) = (px - mx, pz - mz);
        let d = dx.hypot(dz).max(0.01);
        let secs = (FIGHT - self.t).max(0.0) + DOWN + COUNT + 1.0;
        sim.floor(Whom::Him, Floored { way: (dx / d, dz / d), secs, fell: FallKind::Back, clear: 1.45 - d });
        sim.show(Fx::Hurt);
        sim.show(Fx::Sound { name: "arcadehit", vol: 1.5 });
        sim.show(Fx::Sound { name: "thud", vol: 1.0 });
        sim.shake(0.6);
        self.bars[0] = 0.0;
    }

    /// Down and counted: they stand over him, pleased with themselves.
    fn over(&mut self, sim: &mut Sim) {
        self.stand(sim, BEN, true, crate::gesture::WINARM);
        self.stand(sim, WHY, true, 2);
        if self.phase == Phase::Down && self.t > 0.8 {
            self.say(sim, 6);
        }
        if self.phase == Phase::Count && self.t > 0.2 {
            self.say(sim, 7);
        }
        if self.phase == Phase::Count {
            // a beep each second of the count
            let n = self.t.floor();
            if n != (self.t - 1.0 / 60.0).floor() || self.t < 1.0 / 60.0 {
                sim.show(Fx::Sound { name: "coin", vol: 0.8 });
            }
        }
    }

    /// The ball of light on its way: it hits him if it passes near enough.
    fn fly(&mut self, sim: &mut Sim, dt: f32) {
        let Some(mut b) = self.ball else { return };
        b.t += dt;
        b.at[0] += b.v.0 * dt;
        b.at[2] += b.v.1 * dt;
        let p = sim.him();
        let d = (p.x - b.at[0]).hypot(p.z - b.at[2]);
        if d < BALL.2 && !p.down {
            let l = b.v.0.hypot(b.v.1).max(0.01);
            sim.shove(Whom::Him, b.v.0 / l * 6.5, b.v.1 / l * 6.5);
            sim.show(Fx::Hurt);
            sim.show(Fx::Sound { name: "arcadehit", vol: 1.4 });
            sim.shake(0.4);
            self.bars[0] = (self.bars[0] - BLASTED).max(FLOOR);
            self.ball = None;
            return;
        }
        self.ball = (b.t < BALL.1 && !sim.world().inside_solid(b.at[0], b.at[2], 0.0)).then_some(b);
    }

    /// The picture side on to the two of them and him, from the strike until they have gone:
    /// lower and nearer once he is down.
    fn camera(&mut self, sim: &mut Sim, dt: f32) {
        if matches!(self.phase, Phase::Flicker | Phase::Idle) || (self.phase == Phase::Gone && self.t > 0.4) {
            return;
        }
        let p = sim.him();
        let m = self.middle(sim);
        // A fighting game's stage: the line of the fight as it was squared up is the lane, and
        // the camera keeps to its side of it (chosen with room at the strike), sliding along it
        // with them; when they come its way it backs off, and when they go the other way it
        // does not follow them over whatever is there (a hedge or a wall the town's solids may
        // not know of). It goes up only where something is in its way.
        let (ux, uz) = self.axis;
        let (nx, nz) = (uz * self.side, -ux * self.side);
        let (cx, cz) = ((p.x + m[0]) * 0.5, (p.z + m[2]) * 0.5);
        let gy = footing::at(cx, cz, Asker::Walker, Hint::NONE).y;
        let l = (m[0] - p.x).hypot(m[2] - p.z);
        // (down, from higher and nearer, looking over him at their middles: he is low in the
        // picture, under the cards that come up across its middle, over any rope or post)
        let (off, up, look) = if p.down { (SIDE_DOWN.0, SIDE_DOWN.1, 1.2) } else { (SIDE.0 + 0.25 * (l - STAND.0).max(0.0), SIDE.1, 1.0) };
        let (sx, sz) = self.home;
        let along = (cx - sx) * ux + (cz - sz) * uz;
        let toward = (cx - sx) * nx + (cz - sz) * nz;
        // (as far back as it should be, or as far as the open ground goes, and no nearer than
        // a little way; failing that, up over what is there)
        let want = off + toward.max(0.0);
        let at = |b: f32| (sx + ux * along + nx * b, sz + uz * along + nz * b);
        let near = (toward + 2.5).max(0.0);
        let steps = 8;
        let back = (0..=steps).map(|i| want - (want - near) * i as f32 / steps as f32).find(|b| {
            let (x, z) = at(*b);
            Self::open(sim, x, z)
        });
        let (px, pz) = at(back.unwrap_or(want));
        let w = sim.world();
        let lift = if back.is_some() { 0.0 } else { [1.6f32, 3.0].into_iter().find(|lift| w.max_height(px, pz, 0.9) < footing::at(px, pz, Asker::Walker, Hint::NONE).y + up + lift - 0.3).unwrap_or(3.0) };
        let pos = [px, gy + up + lift, pz];
        let target = [cx, gy + look, cz];
        let k = 1.0 - (-dt * 5.0).exp();
        let (cp, ct) = self.cam.get_or_insert((pos, target));
        for i in 0..3 {
            cp[i] += (pos[i] - cp[i]) * k;
            ct[i] += (target[i] - ct[i]) * k;
        }
        let (cp, ct) = (*cp, *ct);
        let shot = sim.shot().aimed(crate::math::v3(cp[0], cp[1], cp[2]), crate::math::v3(ct[0], ct[1], ct[2]));
        sim.frame(shot);
    }

    /// Ben's ball of light is on its way (for the harness).
    pub(crate) fn ball_flying(&self) -> bool {
        self.ball.is_some()
    }

    /// Which of their moves is under way (its line's key, for the harness), or "".
    pub(crate) fn move_key(&self) -> &'static str {
        self.special.map_or("", |s| s.0.of().1)
    }

    /// What the renderer draws of it.
    pub(crate) fn show(&self) -> Show {
        let mut s = Show::default();
        if !self.on() && self.bolt.is_none_or(|b| self.clock - b.1 > 1.0) {
            return s;
        }
        s.bolt = self.bolt.map(|(at, t)| (at, self.strikes, self.clock - t)).filter(|b| b.2 < 1.0);
        s.ball = self.ball.map(|b| b.at);
        if self.phase == Phase::Flicker {
            // the yard's light going: on, off, a stutter, off
            let t = self.t;
            let lit = ((t * 23.0).sin() * (t * 7.3).cos() > 0.1 && t < FLICKER - 0.35) as u8 as f32;
            let (x, z) = self.at;
            s.lamp = Some(([x, footing::at(x, z, Asker::Walker, Hint::NONE).y + 3.2, z], lit));
        }
        if let Some((mv, t, done)) = self.special {
            if let Some(who) = self.men[mv.of().0] {
                let act = match mv {
                    // (wound up until the ball has gone from his hands)
                    Special::Ball => Act::Throw(if done { 1.0 } else { (t / 0.7).min(0.99) }),
                    Special::Spin => Act::Spin(((t - 0.3).max(0.0) / 0.8).min(1.0) * std::f32::consts::TAU * 1.5),
                    // (up off the ground from the rush's end, the punch landing on the way up,
                    // at the top at 0.6 s and down again by 1 s: a jump, not a hang)
                    Special::Rise => Act::Rise(if t < 0.3 { 0.0 } else { (((t - 0.3) / 0.3).min(1.0) * (1.0 - ((t - 0.6) / 0.4).clamp(0.0, 1.0))).max(0.0) }),
                };
                s.men.push((who.id(), act));
            }
        }
        s
    }

    /// The page's panel (`main.js`, `drawArcade`): while it is on, and once more when it is not.
    pub(crate) fn hud(&mut self, page: &mut Page) {
        if !self.on() {
            if std::mem::take(&mut self.told) {
                page.panel("arcade").raw("on", "false");
            }
            return;
        }
        self.told = true;
        let (ph, t) = (self.phase, self.t);
        let card = match ph {
            Phase::Intro if (3.0..4.2).contains(&t) => "ROUND 1",
            Phase::Intro if t >= 4.2 => "FIGHT!",
            Phase::Fight if t < 0.5 => "FIGHT!",
            Phase::Down if (0.4..1.8).contains(&t) => "K.O.",
            Phase::Down if t >= 1.8 => "PERFECT!",
            _ => "",
        };
        let count = if ph == Phase::Count { (9.0 - t.floor()).max(0.0) as i32 } else { -1 };
        let timer = if ph == Phase::Fight { (99.0 - t.floor()) as i32 } else if ph == Phase::Intro { 99 } else { -1 };
        let bars = matches!(ph, Phase::Intro if t > 0.3) || matches!(ph, Phase::Fight | Phase::Down | Phase::Count);
        page.panel("arcade")
            .raw("on", "true")
            .str("ph", ph.key())
            .raw("strike", &self.strikes.to_string())
            .raw("bars", if bars { "true" } else { "false" })
            .raw("me", &format!("{:.3}", self.bars[0]))
            .raw("ben", &format!("{:.3}", self.bars[1]))
            .raw("why", &format!("{:.3}", self.bars[2]))
            .str("card", card)
            .raw("count", &count.to_string())
            .raw("timer", &timer.to_string());
    }
}

#[cfg(test)]
mod tests;
