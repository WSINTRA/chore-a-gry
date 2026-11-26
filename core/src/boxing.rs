//! Bare-knuckle boxing, the part that is not the simulation: what a fighter is (stance, guard,
//! stamina, how dazed he is, the punch he is throwing), the moves and what each costs and does,
//! the styles of the men he meets, and the poses that drive the game's one skeleton from that
//! state (`pose`: hand targets, lean, twist, crouch, a bladed stance; `render::pose_human` takes
//! them through a few marked hooks). The fighting itself (who hits whom, opponents' heads, fair
//! fights, the fight camera) is `fight.rs`.
//!
//! Fists never kill: a punch adds to a man's `daze` and never touches his health. A man whose
//! daze reaches 1 goes down (the ragdoll), stays down a while, and gets up later.
use crate::math::{mix, smooth01};
use crate::math::{V3, v3};
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    /// The lead (left) hand, straight and quick.
    Jab,
    /// The rear hand, straight, with the shoulder behind it.
    Cross,
    /// The lead hand round the side of a guard.
    Hook,
    /// The rear hand under a high guard, to the ribs.
    Body,
    /// Both hands: makes room, breaks a rhythm.
    Shove,
}

pub(crate) struct MoveSpec {
    pub(crate) name: &'static str,
    /// Seconds from starting it to the moment it lands, and until the hand is back.
    pub(crate) hit: f32,
    pub(crate) total: f32,
    /// How far off (middle to middle) it still lands, metres.
    pub(crate) reach: f32,
    /// What it adds to the other man's daze when it lands clean.
    pub(crate) daze: f32,
    /// What it takes out of the man who throws it.
    pub(crate) stamina: f32,
    /// What it takes off a guard that blocks it.
    pub(crate) guard: f32,
    /// To the head (a guard stops it, a duck goes under it) or to the body.
    pub(crate) high: bool,
}

/// The part of a heavy punch's way to its moment that is the wind-up (the shoulder going back,
/// the weight shifting), before the hand goes out: what the other man reads it by.
pub(crate) const WIND_UP: f32 = 0.66;

impl Move {
    /// The heavy punches (the cross, the hook, the body shot): each shows its wind-up for about
    /// 0.25 to 0.35 s before it lands (the book's `hit` by a man's `pace`), against the jab's
    /// flick. They are the ones the camera feels and that hold the picture a frame longer.
    pub fn heavy(self) -> bool {
        matches!(self, Move::Cross | Move::Hook | Move::Body)
    }

    pub(crate) fn spec(self) -> MoveSpec {
        match self {
            Move::Jab => MoveSpec { name: "jab", hit: 0.15, total: 0.38, reach: 1.32, daze: 0.07, stamina: 0.045, guard: 0.12, high: true },
            Move::Cross => MoveSpec { name: "cross", hit: 0.27, total: 0.63, reach: 1.38, daze: 0.15, stamina: 0.09, guard: 0.24, high: true },
            Move::Hook => MoveSpec { name: "hook", hit: 0.30, total: 0.72, reach: 1.14, daze: 0.21, stamina: 0.13, guard: 0.34, high: true },
            Move::Body => MoveSpec { name: "body", hit: 0.28, total: 0.64, reach: 1.2, daze: 0.10, stamina: 0.09, guard: 0.0, high: false },
            Move::Shove => MoveSpec { name: "shove", hit: 0.18, total: 0.50, reach: 1.25, daze: 0.0, stamina: 0.06, guard: 0.10, high: false },
        }
    }
}

/// How a man fights.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// Comes forward swinging hooks and crosses, takes one to give one, tires quickly.
    Brawler,
    /// Jabs from range, slips, counters, goes to the body when the guard is high.
    Boxer,
    /// Slow, heavy, hard to hurt, shoves and leans on you.
    BigLad,
    /// Wants no part of it once he has been hit: backs off, covers up, runs.
    Coward,
    /// Somebody who was never in the fight: an ordinary person the player has hit.
    Bystander,
    /// The player: his people are fighters and he has had to be one.
    Ladjo,
}

pub(crate) struct StyleSpec {
    pub(crate) name: &'static str,
    /// Walking speed in his stance, m/s.
    pub(crate) speed: f32,
    /// Seconds between decisions (his reactions).
    pub(crate) think: f32,
    /// How far off he likes to stand.
    pub(crate) range: f32,
    /// What a punch does to him, as a factor (the big lad takes them well).
    pub(crate) hurt: f32,
    /// What his punches do, and how long they take, as factors.
    pub(crate) power: f32,
    pub(crate) pace: f32,
    /// What a punch costs him, as a factor (the brawler burns himself out).
    pub(crate) cost: f32,
    /// Chance he slips, or failing that blocks, a punch he sees coming.
    pub(crate) slip: f32,
    pub(crate) block: f32,
    /// Knockdowns he gets up from in a fair fight before he stays down.
    pub(crate) ups: u8,
    /// The townsperson model he is (`render::ped_model`).
    pub(crate) look: u32,
}

impl Style {
    pub(crate) fn spec(self) -> StyleSpec {
        match self {
            Style::Brawler => StyleSpec { name: "brawler", speed: 2.3, think: 0.34, range: 1.0, hurt: 1.0, power: 1.1, pace: 1.0, cost: 1.35, slip: 0.05, block: 0.3, ups: 1, look: 8 },
            Style::Boxer => StyleSpec { name: "boxer", speed: 2.5, think: 0.22, range: 1.22, hurt: 0.95, power: 0.95, pace: 0.92, cost: 0.85, slip: 0.5, block: 0.35, ups: 1, look: 3 },
            Style::BigLad => StyleSpec { name: "big lad", speed: 1.7, think: 0.45, range: 1.05, hurt: 0.55, power: 1.45, pace: 1.28, cost: 1.1, slip: 0.0, block: 0.5, ups: 2, look: 77 },
            Style::Coward => StyleSpec { name: "coward", speed: 2.6, think: 0.3, range: 1.5, hurt: 1.3, power: 0.8, pace: 1.0, cost: 1.0, slip: 0.1, block: 0.6, ups: 0, look: 0 },
            Style::Ladjo => StyleSpec { name: "ladjo", speed: 2.5, think: 0.2, range: 1.15, hurt: 0.8, power: 1.1, pace: 0.95, cost: 0.9, slip: 0.3, block: 0.4, ups: 2, look: 0 },
            Style::Bystander => StyleSpec { name: "bystander", speed: 2.0, think: 0.5, range: 2.0, hurt: 1.6, power: 0.6, pace: 1.1, cost: 1.0, slip: 0.0, block: 0.2, ups: 0, look: 0 },
        }
    }
    pub fn from_key(s: &str) -> Option<Style> {
        Some(match s {
            "brawler" => Style::Brawler,
            "boxer" => Style::Boxer,
            "big" | "biglad" | "big-lad" => Style::BigLad,
            "coward" => Style::Coward,
            "bystander" => Style::Bystander,
            _ => return None,
        })
    }
}

/// How long a slip or a duck lasts, and the part of it in which a punch misses.
pub(crate) const SLIP: f32 = 0.44;
pub(crate) const SLIP_SAFE: (f32, f32) = (0.04, 0.36);
/// How long a hit shows in the body.
pub const REACT: f32 = 0.42;
/// How long getting up off the floor shows.
pub const RISE: f32 = 0.9;
/// Below this a man is tired: his punches are slower and softer, his hands drop.
pub(crate) const TIRED: f32 = 0.22;

/// A man's fighting state. The player has one always (`fight::Boxing::me`); anybody else gets
/// one when he squares up or is hit (`sim::Human::fight`).
#[derive(Clone, Debug)]
pub struct Fighter {
    pub(crate) style: Style,
    /// He is fighting the player.
    pub(crate) hostile: bool,
    /// One of Mallone's (`gang.rs`).
    pub(crate) gang: bool,
    /// A story scene's man in a street fight (`fight` stage): he came for him on purpose, so
    /// he gets up once if he has it in him and does not lose heart before he has had a go.
    pub(crate) story: bool,
    /// The name he goes by, if he has one (a lieutenant, a man on the fair's bill).
    pub(crate) name: &'static str,
    /// Hands up, 0..1 (eased).
    pub(crate) stance: f32,
    pub(crate) up: bool,
    /// What his guard has left, 0..1: blocking a punch costs some, and at nothing it breaks.
    pub(crate) guard: f32,
    pub(crate) stamina: f32,
    /// How near he is to going down, 0..1.
    pub(crate) daze: f32,
    /// The punch he is throwing, how far into it, whether it has had its moment.
    pub(crate) mv: Option<Move>,
    pub(crate) mv_t: f32,
    pub(crate) mv_done: bool,
    /// How much slower this punch is than the book (tired, or a slow man).
    pub(crate) mv_slow: f32,
    /// Asked for while the last was still on its way back.
    pub(crate) queue: Option<Move>,
    /// Guard held tight.
    pub(crate) block: bool,
    /// 0 none, 1 slipping to his left, 2 to his right, 3 ducking; and how far into it.
    pub(crate) slip: u8,
    pub(crate) slip_t: f32,
    /// Seconds he cannot act: rocked, or his guard broken.
    pub(crate) stagger: f32,
    pub(crate) broken: f32,
    /// A hit showing in his body: seconds left, which side it came from (-1 his right, 1 his
    /// left, 0 straight on), and whether it was to the body.
    pub(crate) react: f32,
    pub(crate) react_side: f32,
    pub(crate) react_body: bool,
    /// He has just missed: open to a counter for this long.
    pub(crate) whiff: f32,
    pub(crate) downs: u8,
    /// He has had enough and will not fight on.
    pub(crate) out: bool,
    /// Walking away from it (the police, the edge of the gang's ground).
    pub(crate) leave: bool,
    /// Getting up: seconds left of it.
    pub(crate) rise: f32,
    pub(crate) since_hit: f32,
    // --- an opponent's head ---
    pub(crate) think: f32,
    /// It is his turn to come in (`fight.rs` hands the turns round).
    pub(crate) token: bool,
    pub(crate) turn_t: f32,
    /// Where he stands in the circle round the player, and which way he drifts.
    pub(crate) angle: f32,
    pub(crate) drift: f32,
    /// Backing off to get his wind.
    pub(crate) resting: bool,
    pub(crate) strafe: f32,
    pub(crate) strafe_t: f32,
    /// What he has seen the player do lately: hold a guard up, slip.
    pub(crate) saw_block: f32,
    pub(crate) saw_slip: f32,
    /// The next punch of a combination.
    pub(crate) follow: Option<Move>,
    /// One of the two men of a fair fight.
    pub(crate) bout: bool,
    pub(crate) calm: f32,
    /// Guard held up for this long (an opponent who saw a punch coming).
    pub(crate) block_t: f32,
    /// His turn: how long it lasts, and how long before he may have another.
    pub(crate) turn_len: f32,
    pub(crate) turn_cd: f32,
    /// He has taken his place in the circle.
    pub(crate) placed: bool,
    /// On the floor last step (so that getting up is noticed).
    pub(crate) was_down: bool,
}

impl Fighter {
    pub fn new(style: Style) -> Fighter {
        Fighter {
            style,
            hostile: false,
            gang: false,
            story: false,
            name: "",
            stance: 0.0,
            up: false,
            guard: 1.0,
            stamina: 1.0,
            daze: 0.0,
            mv: None,
            mv_t: 0.0,
            mv_done: false,
            mv_slow: 1.0,
            queue: None,
            block: false,
            slip: 0,
            slip_t: 0.0,
            stagger: 0.0,
            broken: 0.0,
            react: 0.0,
            react_side: 0.0,
            react_body: false,
            whiff: 0.0,
            downs: 0,
            out: false,
            leave: false,
            rise: 0.0,
            since_hit: 9.0,
            think: 0.0,
            token: false,
            turn_t: 0.0,
            angle: 0.0,
            drift: 0.2,
            resting: false,
            strafe: 1.0,
            strafe_t: 0.0,
            saw_block: 0.0,
            saw_slip: 0.0,
            follow: None,
            bout: false,
            calm: 0.0,
            block_t: 0.0,
            turn_len: 5.0,
            turn_cd: 0.0,
            placed: false,
            was_down: false,
        }
    }

    pub fn hostile(style: Style) -> Fighter {
        Fighter { hostile: true, up: true, ..Fighter::new(style) }
    }

    pub fn tired(&self) -> bool {
        self.stamina < TIRED
    }

    /// Can he start something (a punch, a slip)?
    pub fn free(&self) -> bool {
        self.mv.is_none() && self.stagger <= 0.0 && self.rise <= 0.0 && self.slip == 0 && self.whiff <= 0.0
    }

    /// In the part of a slip or duck where a punch goes by.
    pub fn slipping(&self) -> bool {
        self.slip != 0 && self.slip_t >= SLIP_SAFE.0 && self.slip_t <= SLIP_SAFE.1
    }

    /// Starts a punch if he can and has the wind for it. A tired man's punch is slower.
    pub fn throw(&mut self, mv: Move) -> bool {
        let sp = mv.spec();
        let st = self.style.spec();
        if !self.free() || self.stamina < sp.stamina * st.cost * 0.5 {
            return false;
        }
        self.stamina = (self.stamina - sp.stamina * st.cost).max(0.0);
        self.mv = Some(mv);
        self.mv_t = 0.0;
        self.mv_done = false;
        self.mv_slow = st.pace * if self.tired() { 1.4 } else { 1.0 };
        self.block = false;
        self.up = true;
        true
    }

    /// Starts a slip (1 left, 2 right) or a duck (3).
    pub fn evade(&mut self, kind: u8) -> bool {
        if !self.free() || self.stamina < 0.03 {
            return false;
        }
        self.stamina = (self.stamina - 0.035).max(0.0);
        self.slip = kind;
        self.slip_t = 0.0;
        self.up = true;
        true
    }

    /// How far into the wind-up of a heavy punch he is, 0..1 (0 when he is not winding one up):
    /// the telegraph the other man reads (snapshot `box_foe_wind`).
    pub fn winding(&self) -> f32 {
        match self.mv {
            Some(mv) if mv.heavy() && !self.mv_done => (self.mv_t / (mv.spec().hit * WIND_UP)).min(1.0),
            _ => 0.0,
        }
    }

    /// What his punches are worth just now, as a factor.
    pub fn power(&self) -> f32 {
        self.style.spec().power * if self.tired() { 0.6 } else { 1.0 }
    }

    /// One step of the clocks every fighter runs on: the punch moves on, the slip ends, wind
    /// and guard come back, the daze clears slowly. Returns the punch whose moment has come.
    pub fn tick(&mut self, dt: f32) -> Option<Move> {
        let mut land = None;
        if let Some(mv) = self.mv {
            let sp = mv.spec();
            self.mv_t += dt / self.mv_slow;
            if !self.mv_done && self.mv_t >= sp.hit {
                self.mv_done = true;
                land = Some(mv);
            }
            if self.mv_t >= sp.total {
                self.mv = None;
            }
        }
        if self.slip != 0 {
            self.slip_t += dt;
            if self.slip_t >= SLIP {
                self.slip = 0;
            }
        }
        self.stagger = (self.stagger - dt).max(0.0);
        self.broken = (self.broken - dt).max(0.0);
        self.react = (self.react - dt).max(0.0);
        self.whiff = (self.whiff - dt).max(0.0);
        self.rise = (self.rise - dt).max(0.0);
        self.saw_block = (self.saw_block - dt).max(0.0);
        self.saw_slip = (self.saw_slip - dt).max(0.0);
        self.since_hit += dt;
        // wind comes back when he is not throwing; quicker with the hands down and out of it
        if self.mv.is_none() {
            let rate = if self.block { 0.05 } else if self.up { 0.085 } else { 0.16 };
            self.stamina = (self.stamina + rate * dt).min(1.0);
        }
        if self.broken <= 0.0 && !self.block {
            self.guard = (self.guard + 0.16 * dt).min(1.0);
        } else if self.broken <= 0.0 {
            self.guard = (self.guard + 0.04 * dt).min(1.0);
        }
        // a clear head takes a while: nothing for two seconds after a punch, then slowly
        if self.since_hit > 2.0 {
            self.daze = (self.daze - 0.035 * dt).max(0.0);
        }
        let want = if self.up { 1.0 } else { 0.0 };
        self.stance += (want - self.stance) * (dt * 9.0).min(1.0);
        land
    }
}

// ---------------------------------------------------------------------------------------------
// Poses
// ---------------------------------------------------------------------------------------------

/// What a fighter's state asks of the skeleton this frame. Hand targets are in the figure's own
/// space (feet at the origin, +x his left, +z ahead), as `render::Gait::hands`.
#[derive(Clone, Copy, Debug)]
pub struct BoxPose {
    pub(crate) hands: [V3; 2],
    pub(crate) w: [f32; 2],
    /// Chest forward (radians), turned (positive: left shoulder back), leaned to his left.
    pub(crate) lean: f32,
    pub(crate) twist: f32,
    pub(crate) side: f32,
    /// Knees bent to drop the body, roughly metres.
    pub(crate) crouch: f32,
    /// Feet apart, the left leading, 0..1.
    pub(crate) stance: f32,
    /// Head turned (left positive) and tipped (up positive) on top of where he looks.
    pub(crate) head: (f32, f32),
}

/// The pose of a fighter, or None when his hands are down and nothing is happening to him.
/// `t` is a clock for the small movements of a man on his toes.
pub fn pose(f: &Fighter, t: f32) -> Option<BoxPose> {
    let s = f.stance;
    if s < 0.02 && f.react <= 0.0 && f.rise <= 0.0 && f.stagger <= 0.0 {
        return None;
    }
    // the guard: orthodox, the left hand leading and a little lower, the right by the chin;
    // a winded man's hands drop and he breathes with his whole body, slow and deep, the
    // shoulders heaving (the wind the HUD no longer spells out for the other man)
    let tired = (1.0 - f.stamina / 0.5).clamp(0.0, 1.0);
    let breath = (t * 3.0).sin();
    let bob = 0.012 * (t * 5.2).sin() + tired * 0.035 * breath;
    let drop = 0.13 * tired;
    let mut l = v3(0.13, 1.34 - drop + bob, 0.40);
    let mut r = v3(-0.11, 1.41 - drop - bob * 0.5, 0.24);
    let (mut lean, mut twist, mut side, mut crouch) = (0.07 + 0.06 * tired + 0.05 * tired * (0.5 + 0.5 * breath), -0.26, 0.0, 0.035 + 0.02 * tired);
    let mut head = (0.2, -0.04 - 0.05 * tired);
    let mut w = [1.0f32, 1.0];
    // a worn guard: the hands sit lower and wider, and lower still held up tight
    let worn = (1.0 - f.guard).clamp(0.0, 1.0);
    if f.block {
        // tight: both fists at the brow, elbows in, chin down; as the guard wears the arms
        // tire, the fists come down off the brow and open out, and they shake
        let shake = 0.012 * worn * (t * 13.0).sin();
        l = v3(0.075 + 0.06 * worn, 1.50 - 0.16 * worn + shake, 0.25 - 0.04 * worn);
        r = v3(-0.075 - 0.06 * worn, 1.50 - 0.16 * worn - shake, 0.23 - 0.04 * worn);
        lean += 0.07;
        crouch += 0.03;
        head.1 -= 0.14;
    } else if worn > 0.6 {
        let k = (worn - 0.6) / 0.4;
        l.y -= 0.08 * k;
        r.y -= 0.08 * k;
    }
    // rocked: a dazed man's head does not sit still, the hands sag and he sways on his legs
    let dazed = smooth01((f.daze - 0.3) / 0.6);
    if dazed > 0.0 {
        side += 0.07 * dazed * (t * 2.1).sin();
        twist += 0.06 * dazed * (t * 1.7).sin();
        head.0 += 0.15 * dazed * (t * 1.9).sin();
        head.1 -= 0.1 * dazed;
        l.y -= 0.08 * dazed;
        r.y -= 0.08 * dazed;
        crouch += 0.03 * dazed;
    }
    if let Some(mv) = f.mv {
        let sp = mv.spec();
        let u = f.mv_t / sp.hit;
        // a heavy punch: the wind-up first (`WIND_UP` of the way, the shoulder back, the weight
        // shifted, so that it can be read), then the hand goes out fast; the jab and the shove
        // only a short draw back. Each comes back slower than it went.
        let (ext, pre) = if f.mv_t >= sp.hit {
            (1.0 - smooth01((f.mv_t - sp.hit) / (sp.total - sp.hit)), 0.0)
        } else if mv.heavy() {
            let ext = smooth01((u - WIND_UP) / (1.0 - WIND_UP));
            (ext, smooth01(u / WIND_UP) * (1.0 - ext))
        } else {
            let ext = smooth01((u - 0.2) / 0.8);
            (ext, (u * PI).sin() * (1.0 - ext))
        };
        match mv {
            Move::Jab => {
                l = mix(l, v3(0.03, 1.46, 0.98), ext) + v3(0.0, 0.0, -0.05) * pre;
                twist -= 0.26 * ext;
                lean += 0.05 * ext;
            }
            Move::Cross => {
                // the rear hand cocked back by the ear, the shoulder turned away, sat down on it
                r = mix(r, v3(0.0, 1.45, 1.02), ext) + v3(-0.05, 0.03, -0.17) * pre;
                l = mix(l, v3(0.1, 1.45, 0.24), ext);
                twist += 0.62 * ext - 0.3 * pre;
                lean += 0.14 * ext - 0.06 * pre;
                crouch += 0.04 * pre;
            }
            Move::Hook => {
                // out to the side with the elbow up and the weight on the lead leg, then round
                // and through
                let wind = v3(0.44, 1.42, 0.30);
                let end = v3(-0.12, 1.46, 0.62);
                l = if ext < 0.5 { mix(l, wind, smooth01(ext * 2.0).max(pre)) } else { mix(wind, end, smooth01(ext * 2.0 - 1.0)) };
                twist += 0.32 * pre - 0.55 * ext;
                lean += 0.05 * ext;
                side += 0.07 * pre - 0.08 * ext;
                crouch += 0.04 * pre;
            }
            Move::Body => {
                // dips and draws the rear hand down and back before he digs it in
                r = mix(r, v3(-0.02, 1.02, 0.92), ext) + v3(-0.05, -0.12, -0.12) * pre;
                l = mix(l, v3(0.1, 1.46, 0.26), ext);
                crouch += 0.17 * ext.max(pre);
                lean += 0.26 * ext + 0.08 * pre;
                twist += 0.45 * ext - 0.2 * pre;
            }
            Move::Shove => {
                l = mix(l, v3(0.15, 1.30, 0.84), ext) + v3(0.0, 0.0, -0.08) * pre;
                r = mix(r, v3(-0.15, 1.30, 0.84), ext) + v3(0.0, 0.0, -0.08) * pre;
                twist += 0.26 * ext;
                lean += 0.2 * ext - 0.06 * pre;
            }
        }
    }
    if f.slip != 0 {
        let k = (f.slip_t / SLIP * PI).sin().max(0.0);
        match f.slip {
            1 => {
                side += 0.36 * k;
                twist -= 0.18 * k;
                crouch += 0.05 * k;
            }
            2 => {
                side -= 0.36 * k;
                twist += 0.18 * k;
                crouch += 0.05 * k;
            }
            _ => {
                crouch += 0.3 * k;
                lean += 0.36 * k;
                head.1 += 0.2 * k;
            }
        }
    }
    if f.broken > 0.0 {
        // the guard knocked apart
        let k = smooth01(f.broken / 0.5);
        l = mix(l, v3(0.44, 1.2, 0.2), k);
        r = mix(r, v3(-0.44, 1.16, 0.18), k);
    }
    if f.stagger > 0.0 {
        let k = smooth01(f.stagger / 0.4);
        lean += 0.1 * (t * 9.0).sin() * k - 0.05 * k;
        side += 0.13 * (t * 6.3).sin() * k;
        crouch += 0.06 * k;
        l.y -= 0.14 * k;
        r.y -= 0.14 * k;
        head.1 -= 0.12 * k;
    }
    if f.react > 0.0 {
        let e = (f.react / REACT).powf(1.6);
        if f.react_body {
            // folds over it, the hands come down to cover
            lean += 0.4 * e;
            crouch += 0.09 * e;
            l.y -= 0.22 * e;
            r.y -= 0.26 * e;
            head.1 -= 0.3 * e;
        } else {
            // the head goes with the punch, the shoulders after it
            head.0 -= f.react_side * 0.7 * e;
            head.1 += 0.42 * e * (1.0 - f.react_side.abs() * 0.5);
            lean -= 0.17 * e;
            twist -= f.react_side * 0.34 * e;
            side -= f.react_side * 0.12 * e;
        }
    }
    let mut stance = s;
    if f.rise > 0.0 {
        // off the floor: up from a crouch, hands to the knees first
        let k = smooth01(f.rise / RISE);
        crouch += 0.42 * k;
        lean += 0.62 * k;
        l = mix(l, v3(0.18, 0.78, 0.3), k);
        r = mix(r, v3(-0.18, 0.78, 0.3), k);
        w = [w[0].max(k), w[1].max(k)];
        stance = stance.max(k * 0.6);
        head.1 -= 0.3 * k;
    }
    let live = s.max(if f.react > 0.0 || f.stagger > 0.0 { 0.55 } else { 0.0 });
    let k = live.max(smooth01(f.rise / RISE));
    w = [w[0] * k, w[1] * k];
    Some(BoxPose { hands: [l, r], w, lean: lean * k, twist: twist * k, side: side * k, crouch: crouch * k, stance, head: (head.0 * k, head.1 * k) })
}

/// A lookout with a phone to his ear (`gang.rs`): the right hand up by the head, the other in
/// a pocket, turned a little away.
pub fn phone_pose(t: f32) -> BoxPose {
    let nod = 0.02 * (t * 2.3).sin();
    BoxPose { hands: [v3(0.2, 0.86, 0.06), v3(-0.19, 1.58 + nod, 0.08)], w: [0.8, 1.0], lean: 0.03, twist: 0.12, side: 0.0, crouch: 0.0, stance: 0.0, head: (-0.25, -0.05) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_punch_has_its_moment_once_and_costs_wind() {
        let mut f = Fighter::hostile(Style::Boxer);
        assert!(f.throw(Move::Cross));
        assert!(f.stamina < 1.0);
        let mut landed = 0;
        for _ in 0..120 {
            if f.tick(1.0 / 60.0).is_some() {
                landed += 1;
            }
        }
        assert_eq!(landed, 1);
        assert!(f.mv.is_none(), "the hand comes back");
    }

    #[test]
    fn a_man_who_keeps_punching_tires_and_gets_his_wind_back_resting() {
        let mut f = Fighter::hostile(Style::Brawler);
        let mut thrown = 0;
        for _ in 0..(60 * 30) {
            if f.throw(Move::Hook) {
                thrown += 1;
            }
            f.tick(1.0 / 60.0);
        }
        assert!(thrown > 4, "he threw {thrown}");
        assert!(f.tired(), "thirty seconds of hooks leaves him with {} of his wind", f.stamina);
        // tired: slower
        f.mv = None;
        f.whiff = 0.0;
        f.stamina = TIRED * 0.9;
        assert!(f.throw(Move::Jab) && f.mv_slow > 1.3);
        f.mv = None;
        f.up = false;
        for _ in 0..(60 * 8) {
            f.tick(1.0 / 60.0);
        }
        assert!(f.stamina > 0.9, "eight seconds with his hands down: {}", f.stamina);
    }

    /// The heavy punches can be read: from the first of the wind-up to the moment it lands is
    /// about a quarter to a third of a second for every man who throws them (the book's `hit`
    /// by his `pace`), the jab is quicker than any of them, and through the wind-up the hand
    /// that will land is drawn back, not yet on its way.
    #[test]
    fn a_heavy_punch_shows_its_wind_up_before_it_lands() {
        for style in [Style::Boxer, Style::Ladjo, Style::Brawler, Style::BigLad] {
            let pace = style.spec().pace;
            for mv in [Move::Cross, Move::Hook, Move::Body] {
                let secs = mv.spec().hit * pace;
                assert!((0.245..=0.39).contains(&secs), "{} {}: {secs:.3} s from wind-up to landing", style.spec().name, mv.spec().name);
                assert!(Move::Jab.spec().hit * pace < secs * 0.7);
            }
        }
        let mut f = Fighter::hostile(Style::Boxer);
        f.stance = 1.0;
        let rest = pose(&f, 0.0).unwrap();
        for (mv, hand) in [(Move::Cross, 1), (Move::Body, 1)] {
            let mut g = f.clone();
            g.throw(mv);
            g.mv_t = mv.spec().hit * WIND_UP * 0.95;
            assert!(g.winding() > 0.9);
            let p = pose(&g, 0.0).unwrap();
            assert!(p.hands[hand].z < rest.hands[hand].z - 0.05, "{}: the hand is drawn back in the wind-up ({:.2} against {:.2})", mv.spec().name, p.hands[hand].z, rest.hands[hand].z);
        }
        let mut g = f.clone();
        g.throw(Move::Hook);
        g.mv_t = Move::Hook.spec().hit * WIND_UP * 0.95;
        assert!(pose(&g, 0.0).unwrap().hands[0].x > rest.hands[0].x + 0.2, "the hook's elbow goes out first");
        let mut j = f.clone();
        j.throw(Move::Jab);
        assert_eq!(j.winding(), 0.0, "a jab has no wind-up to read");
    }

    #[test]
    fn every_state_poses_within_an_arms_reach_and_without_nonsense() {
        let mut states = vec![];
        for mv in [Move::Jab, Move::Cross, Move::Hook, Move::Body, Move::Shove] {
            let mut f = Fighter::hostile(Style::Boxer);
            f.stance = 1.0;
            f.throw(mv);
            for k in 0..12 {
                let mut g = f.clone();
                g.mv_t = mv.spec().total * k as f32 / 12.0;
                states.push(g);
            }
        }
        for slip in 1..=3 {
            let mut f = Fighter::hostile(Style::Boxer);
            f.stance = 1.0;
            f.slip = slip;
            f.slip_t = SLIP * 0.5;
            states.push(f);
        }
        let mut f = Fighter::hostile(Style::Boxer);
        f.stance = 1.0;
        f.react = REACT;
        f.react_side = 1.0;
        states.push(f.clone());
        f.react_body = true;
        f.stagger = 0.5;
        f.broken = 0.5;
        f.rise = RISE;
        states.push(f);
        // winded, rocked, a guard worn through and held up
        let mut f = Fighter::hostile(Style::Boxer);
        f.stance = 1.0;
        f.stamina = 0.0;
        f.daze = 0.95;
        f.guard = 0.05;
        f.block = true;
        states.push(f.clone());
        f.block = false;
        states.push(f);
        for f in &states {
            let p = pose(f, 1.3).expect("a fighter with his hands up has a pose");
            for h in p.hands {
                assert!(h.x.is_finite() && h.y > 0.5 && h.y < 1.8 && h.z > -0.2 && h.z < 1.2, "hand at {h:?} in {f:?}");
            }
            assert!(p.lean.abs() < 1.2 && p.twist.abs() < 1.2 && p.side.abs() < 0.6 && (0.0..0.8).contains(&p.crouch));
        }
        assert!(pose(&Fighter::new(Style::Boxer), 0.0).is_none(), "hands down, nothing happening: no pose");
    }
}
