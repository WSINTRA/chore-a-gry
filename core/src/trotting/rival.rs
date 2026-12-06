//! The other driver in a match (H12): a man with a cob from the coat table and a way of
//! driving him, under the same gait rules as his (`gait.rs`: the same stride, the same tell, the
//! same break). Fields are mixed (the author's answer to question 10): farmers, tradesmen and
//! Romani men alike, and no kind of man drives any differently from another: his kind is only
//! what the HUD calls him, and there is no trickery in any of them. What differs is the man's
//! style (`Style`) and his cob's bottom, drawn from the match's seed.
use super::course::Course;
use super::gait::{Bottom, Stride, TELL};
use crate::math::hash;
use crate::sim::{Car, Driver, Known, Mine, Sim};

/// Who he is, as the HUD says it. Nothing else of the match depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Farmer,
    Tradesman,
    Romani,
}

impl Kind {
    pub(crate) const ALL: [Kind; 3] = [Kind::Farmer, Kind::Tradesman, Kind::Romani];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Kind::Farmer => "farmer",
            Kind::Tradesman => "tradesman",
            Kind::Romani => "romani",
        }
    }

    /// What the HUD calls him: the same whoever he is (the author, 2026-12-05).
    pub(crate) fn says(self) -> &'static str {
        "A CHALLENGER"
    }

    pub(crate) fn from_key(k: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|c| c.key() == k)
    }
}

/// How he drives a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Style {
    /// Asks a steady stretch of his cob and eases him before the tell.
    Steady,
    /// Goes off hard and rides the tell, and may answer it late and break.
    FrontRunner,
    /// Sits at a lengthened road trot and asks for everything over the last stretch.
    Finisher,
}

impl Style {
    pub(crate) const ALL: [Style; 3] = [Style::Steady, Style::FrontRunner, Style::Finisher];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Style::Steady => "steady",
            Style::FrontRunner => "front",
            Style::Finisher => "finisher",
        }
    }

    pub(crate) fn from_key(k: &str) -> Option<Style> {
        Style::ALL.into_iter().find(|c| c.key() == k)
    }
}

/// Metres from the mark at which a finisher asks for everything.
const KICK: f32 = 350.0;
/// The rival's lane: this far to the right of the course's (nearside) line, metres: the
/// crown side, the two traps side by side.
pub(crate) const OFFSIDE: f32 = 2.8;

/// How a man answers his cob's stride: his style, the strain he eases him at, how late he
/// answers the tell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hands {
    pub(crate) style: Style,
    /// The strain he lets go at (he feels it before the tell when it is under `TELL`).
    pub(crate) ease_at: f32,
    /// Seconds he takes to let go once the tell shows, and to pull a break back.
    pub(crate) late: f32,
    /// Asking for more again, once he has eased.
    pushing: bool,
    /// Seconds the tell has been on him, or the break.
    seen: f32,
}

impl Hands {
    pub(crate) fn new(style: Style, ease_at: f32, late: f32) -> Hands {
        Hands { style, ease_at, late, pushing: true, seen: 0.0 }
    }

    /// A man of this style with his feel and his quickness drawn from `seed`.
    pub(crate) fn drawn(style: Style, seed: u32) -> Hands {
        let r = |salt: u32| (hash(seed as i32, salt as i32, 0x7a11) % 1000) as f32 / 1000.0;
        match style {
            Style::Steady => Hands::new(style, 0.55 + 0.25 * r(1), 0.3 + 0.6 * r(2)),
            Style::FrontRunner => Hands::new(style, 0.95, 0.4 + 0.8 * r(2)),
            Style::Finisher => Hands::new(style, 0.65 + 0.2 * r(1), 0.3 + 0.5 * r(2)),
        }
    }

    /// Shift and Space for him this step, with his cob's stride as it is and `left` metres to
    /// the mark.
    pub(crate) fn reins(&mut self, st: &Stride, left: f32, dt: f32) -> (bool, bool) {
        if st.broken {
            self.seen += dt;
            self.pushing = false;
            return (false, self.seen >= self.late);
        }
        if st.telling() {
            self.seen += dt;
        } else {
            self.seen = 0.0;
        }
        let ease_at = if self.style == Style::Finisher && left > KICK { 2.0 } else { self.ease_at };
        if self.pushing && (st.strain >= ease_at || (st.telling() && self.seen >= self.late)) {
            self.pushing = false;
        } else if !self.pushing && st.strain < ease_at.min(TELL) - 0.15 && !st.telling() {
            self.pushing = true;
        }
        if self.style == Style::Finisher && left > KICK {
            // a lengthened road trot, nothing asked that strains him
            return (st.long < 0.5, false);
        }
        (self.pushing, false)
    }
}

/// The other driver in a match: his trap (his own: brought in by the match), who he is, his
/// cob's bottom and stride, how he drives.
#[derive(Clone, Debug)]
pub(crate) struct Rival {
    pub(crate) car: Mine<Car>,
    pub(crate) bottom: Bottom,
    pub(crate) stride: Stride,
    pub(crate) hands: Hands,
    /// Metres along the course.
    pub(crate) s: f32,
    /// Ground gained in a break: past `gait::OUT`, he is put out.
    pub(crate) gained: f32,
}

/// A rival's cob's bottom by the seed: a little over the middle of the scale (a man who
/// matches his cob keeps him for it: 1.3–1.5, where his own at the start of the summer is 1).
/// Fed and worked as the keep asks, his own comes up to theirs; driven well, he beats them
/// about two times in three (`match_tests`).
pub(crate) fn bottom_of(seed: u32) -> Bottom {
    let r = (hash(seed as i32, 3, 0x7a11) % 1000) as f32 / 1000.0;
    let lasts = 1.3 + 0.2 * r;
    Bottom { lasts, back: lasts }
}

/// His cob's coat and markings, drawn from the coat table by the seed, as the traffic's are.
pub(crate) fn coat_of(seed: u32) -> u32 {
    let key = hash(seed as i32, 5, 0x7a11) & 0x00ff_ffff;
    let coat = crate::coats::pick(key);
    crate::coats::trap_color(coat, crate::coats::Marks::pick(coat, key))
}

/// Brings his trap in, stood at the start on the crown side facing along the course, his
/// driver up and the brake on.
pub(crate) fn bring(s: &mut Sim, c: &Course, seed: u32) -> Mine<Car> {
    let (p, h) = c.at(0.0, OFFSIDE.min(c.room(0.0, 10.0)));
    s.make_town_at(p[0], p[1]);
    let car = s.bring_car(crate::sim::CarKind::Trap, p[0], p[1], h, coat_of(seed));
    if let Some(t) = s.mine(car) {
        t.driver = Driver::Ai;
        t.pristine = false;
        t.hb = true;
    }
    car
}

/// Drives his trap along the course at `pace` (m/s, whatever the gait gives), on the crown
/// side or, where something stands in it ahead, the nearside: steered as the tests steer his,
/// a point ahead on the line; slowed for whatever is in front of him (never into anything).
pub(crate) fn drive(s: &mut Sim, r: &Rival, c: &Course, pace: f32, push: bool, pull: bool) {
    let Some(t) = s.car(r.car.id()) else { return };
    let (x, z, h, v, id) = (t.x, t.z, t.h, t.fwd(), t.id);
    let (fx, fz) = (h.sin(), h.cos());
    // what is in his way ahead: anything within his lane's width, on either side of the
    // road, and how fast it goes his way
    // (the other lane, as far over as the road has room for: on a lane too narrow for two
    // abreast he goes behind)
    let mut side = OFFSIDE.min(c.room(r.s, 30.0));
    let now = c.along([x, z], r.s).1;
    let mut cap = f32::MAX;
    let reach = 8.0 + v.max(0.0) * 1.6;
    for o in s.cars().iter().filter(|o| o.id != id && !o.dead) {
        let (rx, rz) = (o.x - x, o.z - z);
        let ahead = rx * fx + rz * fz;
        if !(0.5..45.0).contains(&ahead) {
            continue;
        }
        let ol = c.along([o.x, o.z], r.s + ahead).1;
        let mine = o.driver == Driver::Player;
        // (something stood or coming the other way in the crown side's lane: over to the
        // nearside if it is clear)
        if ol > 1.4 && !mine {
            side = 0.0;
        }
        let lat = -rx * fz + rz * fx;
        // (the other trap of the match is in his way only when it is in line with him, not
        // beside him in its own lane)
        if ahead < reach && (lat - (side - now)).abs() < if mine { 1.2 } else { 2.0 } {
            let lead = o.vx * fx + o.vz * fz;
            // (close behind: stood, or if it is the other trap of the match, dropping back
            // behind it at a little less than its pace)
            let close = ahead < 4.0 + o.kind.spec().len * 0.5;
            cap = cap.min(if close && mine { (lead - 1.0).max(0.0) } else if close { 0.0 } else { lead.max(0.0) });
        }
    }
    // (over to the nearside with him there beside him: drop in behind)
    if side == 0.0 {
        if let Some(me) = s.his_car() {
            let (rx, rz) = (me.x - x, me.z - z);
            let ahead = rx * fx + rz * fz;
            if (-4.0..9.0).contains(&ahead) {
                cap = cap.min(me.fwd() - 0.5);
            }
        }
    }
    if someone_ahead(s, x, z, h, v) {
        cap = 0.0;
    }
    let look = 4.0 + v.abs() * 0.6;
    let (aim, _) = c.at(r.s + look, side);
    let err = wrap((aim[0] - x).atan2(aim[1] - z) - h);
    let pace = pace.min(cap);
    if let Some(t) = s.mine(r.car) {
        t.steer = (err * 2.2).clamp(-1.0, 1.0);
        t.throttle = if pace < 0.3 { -1.0 } else { 1.0 };
        // (the reins held in to pull him back to a trot, as his own are with Space: the trap's
        // paces walk him down, and the driver is seen to haul, `render/drive.rs`)
        t.hb = pull;
        t.push = push && !pull;
        t.pace = if pace < f32::MAX / 2.0 { pace.max(0.0) } else { 0.0 };
    }
}

/// Someone on foot in the way of a trap at (`x`, `z`) heading `h` at `v` m/s: in the road
/// within his stopping distance and within a trap's width and a bit of his line. Both men in a
/// match pull up for them, as anyone would.
pub(crate) fn someone_ahead(s: &dyn Known, x: f32, z: f32, h: f32, v: f32) -> bool {
    let (fx, fz) = (h.sin(), h.cos());
    let reach = 5.0 + v.max(0.0) * 1.8;
    s.people().iter().any(|p| {
        let (rx, rz) = (p.x - x, p.z - z);
        let ahead = rx * fx + rz * fz;
        !p.dead && ahead > 0.5 && ahead < reach && (-rx * fz + rz * fx).abs() < 1.8
    })
}

/// An angle to between -pi and pi.
fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// A sharp bend just ahead of a trap at `s` metres heading `h`: anyone eases off into it (no
/// more asked of the cob), as the bot does him.
pub(crate) fn bend_ahead(c: &Course, s: f32, h: f32) -> bool {
    wrap(c.at(s + 22.0, 0.0).1 - h).abs() > 0.6
}

/// Pulls his trap up where it is and stands it.
pub(crate) fn pull_up(s: &mut Sim, car: Mine<Car>) {
    if let Some(t) = s.mine(car) {
        t.throttle = if t.fwd() > 0.4 { -1.0 } else { 0.0 };
        t.steer = 0.0;
        t.push = false;
        t.hb = t.fwd().abs() < 0.6;
    }
}
