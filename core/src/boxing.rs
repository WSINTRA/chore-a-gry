//! Bare-knuckle boxing, the part that is not the simulation: what a fighter is (stance, guard,
//! stamina, how dazed he is, the punch he is throwing), the moves and what each costs and does,
//! the styles of the men he meets, and the poses that drive the game's one skeleton from that
//! state (`pose`: hand targets, lean, twist, crouch, a bladed stance; `render::pose_human` takes
//! them through a few marked hooks). The fighting itself (who hits whom, opponents' heads, fair
//! fights, the fight camera) is `fight.rs`.
//!
//! Fists never kill: a punch adds to a man's `daze` and never touches his health. A man whose
//! daze reaches 1 goes down (the ragdoll), stays down a while, and gets up later.
use crate::compare::{self, Rule};
use crate::math::{mix, smooth01};
use crate::math::{V3, v3};
use crate::ragdoll::fall;
use std::f32::consts::PI;

/// Where a punch's hand goes: to the man it is thrown at.
pub(crate) mod aim;
/// Ladjo does not tire in a fight: his wind kept full while one is on.
pub(crate) mod bottle;
/// A press remembered until he can act on it.
pub(crate) mod buffer;
/// A blow landing: the rules, and what follows from them.
pub(crate) mod contact;
/// A step that closes the distance: the step in behind a punch.
pub(crate) mod footwork;
/// An opponent's head: what he throws, and how he answers what is thrown at him.
pub(crate) mod mind;
/// The ring-side camera of a fair fight.
pub(crate) mod ring;
/// Punches that can be read, and heard: an opponent's heavy wind-up by his style.
pub(crate) mod tells;
/// The fight's numbers.
pub(crate) mod tune;
/// A fight that wears: the top a man's wind comes back to.
pub(crate) mod wear;
/// The weight of a blow: the picture held on it, the fight camera's own shake.
pub(crate) mod weight;
/// A winded man is easier to hurt: more daze from the player's punch on a man out of wind.
pub(crate) mod winded;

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

/// What a move is (the numbers: `tune::TUNE`).
#[derive(Clone, Copy)]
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
        let t = &tune::TUNE;
        match self {
            Move::Jab => t.jab,
            Move::Cross => t.cross,
            Move::Hook => t.hook,
            Move::Body => t.body,
            Move::Shove => t.shove,
        }
    }
}

/// What a blow that reaches a man shows in his body (`Fighter::take`, `pose`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    /// The lead hand to the head: the head snaps back, a small step back.
    Jab,
    /// The rear hand across, from his left: head and shoulders turn with it, the right arm
    /// flails, a half-step to keep his feet.
    Cross,
    /// Round the side, from his right: the same the other way, harder.
    Hook,
    /// To the body: he folds at the waist, the hands drop to the belly, the knees go.
    Body,
    /// Taken on the guard: the arms jolted back into the face, the chest nudged back.
    Block,
    /// Pushed: back on his heels, arms out.
    Shove,
}

impl Hit {
    fn of(mv: Move) -> Hit {
        match mv {
            Move::Jab => Hit::Jab,
            Move::Cross => Hit::Cross,
            Move::Hook => Hit::Hook,
            Move::Body => Hit::Body,
            Move::Shove => Hit::Shove,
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
    /// A police officer with his truncheon out (the rule `arms`, `truncheons.rs`): swings it
    /// round and down from a little further off than a fist reaches (`STICK`), harder than a
    /// fist, and knows to keep his guard up; no slips.
    Constable,
}

/// How much further a truncheon reaches than a fist, metres (the officer's: `Style::Constable`).
pub(crate) const STICK: f32 = 0.4;

impl Style {
    /// How much further than the book's reach his blows land, metres: a truncheon's `STICK`.
    pub(crate) fn reach_more(self) -> f32 {
        if self == Style::Constable { STICK } else { 0.0 }
    }
}

/// What a kind of man is (the numbers: `tune::TUNE`).
#[derive(Clone, Copy)]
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
    /// The townsperson he is (a town model and height, `Look::town`).
    pub(crate) look: crate::look::Look,
}

impl Style {
    pub(crate) fn spec(self) -> StyleSpec {
        let t = &tune::TUNE;
        match self {
            Style::Brawler => t.brawler,
            Style::Boxer => t.boxer,
            Style::BigLad => t.big_lad,
            Style::Coward => t.coward,
            Style::Ladjo => t.ladjo,
            Style::Bystander => t.bystander,
            Style::Constable => t.constable,
        }
    }
    pub fn from_key(s: &str) -> Option<Style> {
        Some(match s {
            "brawler" => Style::Brawler,
            "boxer" => Style::Boxer,
            "big" | "biglad" | "big-lad" => Style::BigLad,
            "coward" => Style::Coward,
            "bystander" => Style::Bystander,
            "constable" => Style::Constable,
            _ => return None,
        })
    }
}

/// How long a slip or a duck lasts, and the part of it in which a punch misses.
pub(crate) const SLIP: f32 = 0.44;
pub(crate) const SLIP_SAFE: (f32, f32) = (0.04, 0.36);
/// How long a hit shows in the body at most: 50 ms in, then 250 to 450 ms out (`Fighter::take`).
pub const REACT: f32 = 0.5;
/// How long a hit takes to show in full.
const REACT_IN: f32 = 0.05;
/// How long getting up off the floor shows.
pub const RISE: f32 = 0.9;
/// A step of a shuffle: how long it takes, and the time from one to the next.
fn step_beat(n: u8) -> (f32, f32) {
    if n > 2 {
        (0.19, 0.17)
    } else {
        (0.17, 0.15)
    }
}
/// How far a man knocked back is carried on each step of it (the rule `planted`), metres.
const STEP_EACH: f32 = 0.32;
/// The last of a shuffle, the feet settling back under him.
const STEP_SETTLE: f32 = 0.15;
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
    /// A police officer with his truncheon, fighting to bring him in (`truncheons.rs`): the
    /// lads' street-fight rules are not his (he does not walk off when the police come, nor
    /// go through his pockets), and to hit him is a crime.
    pub(crate) law: bool,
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
    /// The most his wind comes back to, 0.45..1: worn down by the fight (`wear.rs`; the rule
    /// `wear`), whole again when it is over.
    pub(crate) wind_top: f32,
    /// How near he is to going down, 0..1.
    pub(crate) daze: f32,
    /// The punch he is throwing, how far into it, whether it has had its moment.
    pub(crate) mv: Option<Move>,
    pub(crate) mv_t: f32,
    pub(crate) mv_done: bool,
    /// How much slower this punch is than the book (tired, or a slow man).
    pub(crate) mv_slow: f32,
    /// And how much slower again its wind-up is (`tells.rs`; 1 for the book's).
    pub(crate) mv_wind: f32,
    /// Asked for while the last was still on its way back (with the rule `buffer` off).
    pub(crate) queue: Option<Move>,
    /// The player's last press, kept until he can act on it (`buffer.rs`; the rule `buffer`).
    pub(crate) buf: buffer::Buffer,
    /// Guard held tight.
    pub(crate) block: bool,
    /// 0 none, 1 slipping to his left, 2 to his right, 3 ducking; and how far into it.
    pub(crate) slip: u8,
    pub(crate) slip_t: f32,
    /// Seconds he cannot act: rocked, or his guard broken.
    pub(crate) stagger: f32,
    pub(crate) broken: f32,
    /// A hit showing in his body (`take`): seconds left of it and its whole length, what it
    /// was, how hard (with how tired, worn and rocked he was: 0.3 .. 1.9), and which way it
    /// was going in his own frame (x his left, z ahead: a blow from in front is `(0, -1)`).
    pub(crate) react: f32,
    pub(crate) react_len: f32,
    pub(crate) react_kind: Hit,
    pub(crate) react_pow: f32,
    pub(crate) react_dir: (f32, f32),
    /// Rocked off his feet's footing by a heavy blow or two quick ones: seconds left, and the
    /// whole of it. A stumble in the blow's way, arms out, before the guard comes back; he can
    /// do nothing else meanwhile (it carries no more weight in the fight than that).
    pub(crate) stumble: f32,
    pub(crate) stumble_len: f32,
    /// The steps the blow knocks him back by (`shuffle`): seconds since, how long they take,
    /// how far he is carried (metres), which way in his own frame, and how many.
    pub(crate) step_t: f32,
    pub(crate) step_len: f32,
    pub(crate) step_d: f32,
    pub(crate) step_dir: (f32, f32),
    pub(crate) step_n: u8,
    /// The step in behind the punch in hand (`footwork.rs`; the rule `lunge`).
    pub(crate) lunge: footwork::Lunge,
    /// What became of his own punch, for the follow-through: 0 nothing yet (or it missed),
    /// 1 it landed (the shoulder rolls through and the fist stays a moment), 2 blocked (the
    /// hand knocked back off the guard).
    pub(crate) landed: u8,
    /// Somebody who was never in it, hit: covering up (seconds left, and of how long), and
    /// whether he does it on the run.
    pub(crate) cower: f32,
    pub(crate) cower_len: f32,
    pub(crate) cower_run: bool,
    /// He has just missed: open to a counter for this long.
    pub(crate) whiff: f32,
    pub(crate) downs: u8,
    /// He has had enough and will not fight on.
    pub(crate) out: bool,
    /// Walking away from it (the police, the edge of the gang's ground).
    pub(crate) leave: bool,
    /// Getting up: seconds left of it, and how he went down (which knee he gets up from).
    pub(crate) rise: f32,
    pub(crate) fell: Option<fall::FallKind>,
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
    /// Seconds left of having seen the other man jab (`mind::watch`: a second one inside it
    /// puts a boxer's guard up).
    pub(crate) saw_jab: f32,
    /// What he has in his head of the punch coming at him (`mind.rs`; the rule `react`).
    pub(crate) mind: mind::Mind,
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
    /// The harness has him stand where it put him for this long, seconds (`box foe near <s>
    /// <d>`): no footwork, nothing thrown.
    pub(crate) held: f32,
}

impl Fighter {
    pub fn new(style: Style) -> Fighter {
        Fighter {
            style,
            hostile: false,
            law: false,
            gang: false,
            story: false,
            name: "",
            stance: 0.0,
            up: false,
            guard: 1.0,
            stamina: 1.0,
            wind_top: 1.0,
            daze: 0.0,
            mv: None,
            mv_t: 0.0,
            mv_done: false,
            mv_slow: 1.0,
            mv_wind: 1.0,
            queue: None,
            buf: buffer::Buffer::default(),
            block: false,
            slip: 0,
            slip_t: 0.0,
            stagger: 0.0,
            broken: 0.0,
            react: 0.0,
            react_len: REACT,
            react_kind: Hit::Jab,
            react_pow: 1.0,
            react_dir: (0.0, -1.0),
            stumble: 0.0,
            stumble_len: 0.5,
            step_t: 9.0,
            step_len: 0.0,
            step_d: 0.0,
            step_dir: (0.0, -1.0),
            step_n: 2,
            lunge: footwork::Lunge::default(),
            landed: 0,
            cower: 0.0,
            cower_len: 1.0,
            cower_run: false,
            whiff: 0.0,
            downs: 0,
            out: false,
            leave: false,
            rise: 0.0,
            fell: None,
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
            saw_jab: 0.0,
            mind: mind::Mind::default(),
            follow: None,
            bout: false,
            calm: 0.0,
            block_t: 0.0,
            turn_len: 5.0,
            turn_cd: 0.0,
            placed: false,
            was_down: false,
            held: 0.0,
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
        self.mv.is_none() && self.stagger <= 0.0 && self.stumble <= 0.0 && self.rise <= 0.0 && self.slip == 0 && self.whiff <= 0.0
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
        self.mv_wind = tells::wind_up(self.style, mv);
        self.lunge.anew();
        self.landed = 0;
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

    /// A blow reaches him (`contact::resolve`): it shows in his body, as much as `pow` (1 a clean
    /// cross) and more the more tired, worn and rocked he is, blended in over 50 ms and out
    /// over 250 to 450 ms. Which way it was going is set after (`react_dir`); straight on
    /// until then.
    pub(crate) fn take(&mut self, kind: Hit, pow: f32) {
        let tired = (1.0 - self.stamina / 0.5).clamp(0.0, 1.0);
        let worn = (1.0 - self.guard).clamp(0.0, 1.0);
        let dazed = smooth01((self.daze - 0.3) / 0.6);
        let pow = (pow * (1.0 + 0.4 * tired + 0.25 * worn + 0.3 * dazed)).clamp(0.3, 1.9);
        let out = match kind {
            Hit::Jab => 0.25,
            Hit::Block => 0.25,
            Hit::Cross => 0.33,
            Hit::Shove => 0.35,
            Hit::Hook => 0.36,
            Hit::Body => 0.38,
        } * (0.85 + 0.15 * pow);
        self.react_len = REACT_IN + out.clamp(0.25, 0.45);
        self.react = self.react_len;
        self.react_kind = kind;
        self.react_pow = pow;
        self.react_dir = (0.0, -1.0);
    }

    /// The reaction of a punch landing clean, as hard as the daze it added (`d`).
    pub(crate) fn take_punch(&mut self, mv: Move, d: f32) {
        self.take(Hit::of(mv), (d / 0.15).clamp(0.35, 1.6));
    }

    /// How much of the hit shows just now, 0..1.
    fn react_env(&self) -> f32 {
        if self.react <= 0.0 {
            return 0.0;
        }
        let a = self.react_len - self.react;
        smooth01(a / REACT_IN) * (1.0 - smooth01((a - REACT_IN) / (self.react_len - REACT_IN).max(0.01)))
    }

    /// Knocked `d` metres along `dir` (his own frame), on `n` steps: his feet go with it (`pose`
    /// draws them; the simulation's knock moves him). Three steps make a stumble.
    /// With the rule `planted` he takes a step for every `STEP_EACH` he is carried, up to five,
    /// so that his feet keep up with him (off: two or three however far, and on a long knock
    /// his legs stretched out stiff before and behind him as he slid).
    pub(crate) fn shuffle(&mut self, d: f32, dir: (f32, f32), n: u8) {
        let n = if crate::compare::on(crate::compare::Rule::Planted) { n.max((d.clamp(0.0, 1.4) / STEP_EACH).ceil() as u8).clamp(1, 5) } else { n.clamp(1, 3) };
        let (dur, gap) = step_beat(n);
        self.step_t = 0.0;
        self.step_n = n;
        self.step_d = d.clamp(0.0, 1.4);
        self.step_dir = dir;
        self.step_len = gap * (n - 1) as f32 + dur + STEP_SETTLE;
    }

    /// Where each foot (left, right) is off its place in his stance as he is knocked back:
    /// (to his left, ahead, metres; the knee lifted, radians). The simulation carries the body
    /// off at a speed that dies away (`Sim::move_human`, a third of the knock every 1/3 s), so a
    /// planted foot falls behind it and a stepping one goes out ahead to where it will be.
    fn feet(&self) -> [(f32, f32, f32); 2] {
        let mut out = [(0.0, 0.0, 0.0); 2];
        let tau = self.step_t;
        if tau >= self.step_len || self.step_d < 0.02 {
            return out;
        }
        let n = self.step_n.max(1) as usize;
        let (dur, gap) = step_beat(self.step_n);
        let (dx, dz) = self.step_dir;
        let travel = |t: f32| self.step_d * (1.0 - (-3.0 * t).exp());
        // the foot nearer where he is going goes first (in the stance the left leads)
        let first = if dx + dz >= 0.0 { 0 } else { 1 };
        let mut at = [0.0f32; 2];
        let mut lift = [0.0f32; 2];
        for k in 0..n {
            let j = if k % 2 == 0 { first } else { 1 - first };
            let (t0, t1) = (k as f32 * gap, k as f32 * gap + dur);
            if tau <= t0 {
                continue;
            }
            let target = travel(t1 + if k + 1 == n { 0.2 } else { 0.08 });
            if tau >= t1 {
                at[j] = target;
            } else {
                let u = (tau - t0) / (t1 - t0);
                at[j] += (target - at[j]) * smooth01(u);
                lift[j] = (u * PI).sin();
            }
        }
        let body = travel(tau);
        let fade = 1.0 - smooth01((tau - (self.step_len - STEP_SETTLE)) / STEP_SETTLE);
        for j in 0..2 {
            let o = (at[j] - body) * fade;
            out[j] = (o * dx, o * dz, 0.32 * lift[j] * self.step_d.min(0.5) / 0.5);
        }
        out
    }

    /// What his punches are worth just now, as a factor (softer tired, and with the rule
    /// `wear` rocked past a half: `wear::rocked`).
    pub fn power(&self) -> f32 {
        self.style.spec().power * if self.tired() { 0.6 } else { 1.0 } * wear::rocked(self)
    }

    /// One step of the clocks every fighter runs on: the punch moves on, the slip ends, wind
    /// and guard come back, the daze clears slowly. Returns the punch whose moment has come.
    pub fn tick(&mut self, dt: f32) -> Option<Move> {
        let mut land = None;
        if let Some(mv) = self.mv {
            let sp = mv.spec();
            let wound = sp.hit * WIND_UP;
            if self.mv_wind != 1.0 && self.mv_t < wound {
                // a wind-up slower than the book's (`tells.rs`): the hand goes out as quick
                let left = (wound - self.mv_t) * self.mv_slow * self.mv_wind;
                self.mv_t = if dt <= left { self.mv_t + dt / (self.mv_slow * self.mv_wind) } else { wound + (dt - left) / self.mv_slow };
            } else {
                self.mv_t += dt / self.mv_slow;
            }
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
        self.stumble = (self.stumble - dt).max(0.0);
        self.cower = (self.cower - dt).max(0.0);
        self.step_t = (self.step_t + dt).min(9.0);
        self.whiff = (self.whiff - dt).max(0.0);
        self.rise = (self.rise - dt).max(0.0);
        self.saw_block = (self.saw_block - dt).max(0.0);
        self.saw_slip = (self.saw_slip - dt).max(0.0);
        self.saw_jab = (self.saw_jab - dt).max(0.0);
        self.since_hit += dt;
        // wind comes back when he is not throwing; quicker with the hands down and out of it
        if self.mv.is_none() {
            let rate = if self.block { 0.05 } else if self.up { 0.085 } else { 0.16 };
            // (no higher than the top the fight has left him: `wear.rs`)
            self.stamina = (self.stamina + rate * dt).min(self.wind_top);
        }
        if self.broken <= 0.0 && !self.block {
            self.guard = (self.guard + 0.16 * dt).min(1.0);
        } else if self.broken <= 0.0 {
            self.guard = (self.guard + 0.04 * dt).min(1.0);
        }
        // a clear head takes a while: nothing for two seconds after a punch, then slowly
        if self.since_hit > 2.0 && winded::clears(self) {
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
    /// The head snapped by a blow: turned (left positive), tipped (up positive), rolled (to his
    /// right positive). Drawn as it is, not eased as where he looks is: a snap is quick.
    pub(crate) snap: (f32, f32, f32),
    /// Each foot (left, right) off its place, knocked back a step or two (`Fighter::feet`): to
    /// his left and ahead, metres; the knee lifted, radians.
    pub(crate) feet: [(f32, f32, f32); 2],
    /// The legs as a pose of their own (thigh forward, knee bend, thigh out, for left and right)
    /// and how much of them, over what the stance makes of them: on the floor, getting up.
    pub(crate) legs: Option<([(f32, f32, f32); 2], f32)>,
    /// The way a police officer's truncheon points from his right fist, in his own space
    /// (`truncheons::stick`, the rule `truncheon`): for as much of it as `w[1]`. None for
    /// anybody else.
    pub(crate) stick: Option<V3>,
}

const NO_FEET: [(f32, f32, f32); 2] = [(0.0, 0.0, 0.0); 2];

/// The pose of a fighter, or None when his hands are down and nothing is happening to him.
/// `t` is a clock for the small movements of a man on his toes. A punch goes where the book
/// has it (`pose_aimed` with nobody to throw it at).
pub fn pose(f: &Fighter, t: f32) -> Option<BoxPose> {
    pose_aimed(f, t, None)
}

/// `pose`, his punch thrown at the man `aim` says (`aim.rs`; none: where the book has it).
pub fn pose_aimed(f: &Fighter, t: f32, aim: Option<&aim::Aim>) -> Option<BoxPose> {
    let s = f.stance;
    let stepping = f.step_t < f.step_len;
    if s < 0.02 && f.react <= 0.0 && f.rise <= 0.0 && f.stagger <= 0.0 && f.stumble <= 0.0 && f.cower <= 0.0 && !stepping {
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
    // (an officer with his truncheon out: his own ready stance, `truncheons::guard`)
    let law = f.style == Style::Constable && compare::on(Rule::Truncheon);
    if law {
        let (gl, gr) = crate::truncheons::guard(false);
        (l, r) = (gl + v3(0.0, bob - drop, 0.0), gr + v3(0.0, -drop - bob * 0.5, 0.0));
    }
    let (mut lean, mut twist, mut side, mut crouch) = (0.07 + 0.06 * tired + 0.05 * tired * (0.5 + 0.5 * breath), -0.26, 0.0, 0.035 + 0.02 * tired);
    let mut head = (0.2, -0.04 - 0.05 * tired);
    // a worn guard: the hands sit lower and wider, and lower still held up tight
    let worn = (1.0 - f.guard).clamp(0.0, 1.0);
    if f.block {
        // tight: both fists at the brow, elbows in, chin down; as the guard wears the arms
        // tire, the fists come down off the brow and open out, and they shake
        let shake = 0.012 * worn * (t * 13.0).sin();
        l = v3(0.075 + 0.06 * worn, 1.50 - 0.16 * worn + shake, 0.25 - 0.04 * worn);
        r = v3(-0.075 - 0.06 * worn, 1.50 - 0.16 * worn - shake, 0.23 - 0.04 * worn);
        if law {
            let (gl, gr) = crate::truncheons::guard(true);
            (l, r) = (gl + v3(0.0, shake - 0.16 * worn, 0.0), gr + v3(0.0, -shake - 0.16 * worn, 0.0));
        }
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
    let (mut pre, mut ext) = (0.0, 0.0);
    if let Some(mv) = f.mv {
        let mut a = Lay { l, r, lean, twist, side, crouch };
        (pre, ext) = swing(f, mv, &mut a, aim);
        Lay { l, r, lean, twist, side, crouch } = a;
    }
    let stick = law.then(|| crate::truncheons::stick(f.mv, pre, ext, f.block));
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
    // (the rule `stagger`: rocked, he sways and his hands sag a little, kept up; off, they
    // hang half down)
    let short = crate::compare::on(crate::compare::Rule::Stagger);
    if f.stagger > 0.0 && f.stumble <= 0.0 {
        let k = smooth01(f.stagger / 0.4);
        lean += 0.1 * (t * 9.0).sin() * k - 0.05 * k;
        side += 0.13 * (t * 6.3).sin() * k;
        crouch += if short { 0.035 } else { 0.06 } * k;
        let sag = if short { 0.07 } else { 0.14 };
        l.y -= sag * k;
        r.y -= sag * k;
        head.1 -= if short { 0.07 } else { 0.12 } * k;
    }
    // so far the guard and what he does with it, as much of it as his hands are up (a man
    // rocked has them half up); what is done to him goes on top of whatever he was doing
    let g = s.max(if f.stagger > 0.0 { if short { 0.85 } else { 0.55 } } else { 0.0 });
    let mut hands = [mix(v3(0.2, 0.9, 0.06), l, g), mix(v3(-0.2, 0.9, 0.06), r, g)];
    let mut w = [g, g];
    let (mut lean, mut twist, mut side, mut crouch) = (lean * g, twist * g, side * g, crouch * g);
    let mut head = (head.0 * g, head.1 * g);
    let mut snap = (0.0f32, 0.0f32, 0.0f32);
    // a blow taken: blended in over 50 ms and out over a quarter to nearly half a second, as
    // hard as it was and he is tired, worn and rocked, and the way it was going
    let e = f.react_env();
    if e > 0.0 {
        let mut o = Took { hands, w, lean, twist, side, crouch, snap };
        blow(f, e, &mut o);
        Took { hands, w, lean, twist, side, crouch, snap } = o;
    }
    // a stumble: a couple of steps the way he was knocked, arms out to keep his feet, then the
    // guard back
    if f.stumble > 0.0 {
        let a = f.stumble_len - f.stumble;
        let k = smooth01(a / 0.08) * (1.0 - smooth01((a - (f.stumble_len - 0.25)) / 0.25));
        let (dx, dz) = f.step_dir;
        let wave = (t * 11.0).sin();
        hands = [mix(hands[0], v3(0.42, 1.16 + 0.06 * wave, 0.14), 0.85 * k), mix(hands[1], v3(-0.42, 1.1 - 0.06 * wave, 0.1), 0.85 * k)];
        w = [w[0].max(k), w[1].max(k)];
        lean += k * (-0.16 * (-dz).max(0.0) + 0.16 * dz.max(0.0));
        side += k * (0.14 * dx + 0.05 * (t * 8.0).sin());
        twist += 0.08 * k * (t * 6.5).sin();
        crouch += 0.07 * k;
        snap.1 += 0.08 * k * (-dz).max(0.0);
    }
    // somebody who was never in it covers up: forearms up over the face, turned away, bent
    // over (or one arm over his head as he runs)
    if f.cower > 0.0 {
        let a = f.cower_len - f.cower;
        let k = smooth01(a / 0.12) * (1.0 - smooth01((a - (f.cower_len - 0.3)) / 0.3));
        if f.cower_run {
            hands[1] = mix(hands[1], v3(-0.06, 1.66, 0.14), k);
            w[1] = w[1].max(k);
            lean += 0.15 * k;
            snap.1 -= 0.2 * k;
        } else {
            hands = [mix(hands[0], v3(0.09, 1.52, 0.2), k), mix(hands[1], v3(-0.07, 1.58, 0.17), k)];
            w = [w[0].max(k), w[1].max(k)];
            lean += 0.32 * k;
            crouch += 0.1 * k;
            twist += 0.22 * k;
            snap.0 += 0.35 * k;
            snap.1 -= 0.3 * k;
        }
    }
    let mut stance = s;
    let mut legs = None;
    if f.rise > 0.0 {
        // off the floor: from one knee, a hand on it, pushing up to his feet (`fall::rise_body`:
        // it starts where the floor left him)
        let r = 1.0 - f.rise / RISE;
        let b = fall::rise_body(f.fell, r);
        let p = body_pose(&b);
        let k = 1.0 - smooth01((r - 0.7) / 0.3);
        for j in 0..2 {
            hands[j] = mix(hands[j], p.hands[j], k);
            w[j] += (p.w[j] - w[j]) * k;
        }
        lean += (p.lean - lean) * k;
        twist += (p.twist - twist) * k;
        side += (p.side - side) * k;
        crouch *= 1.0 - k;
        head = (head.0 + (p.head.0 - head.0) * k, head.1 + (p.head.1 - head.1) * k);
        snap = (snap.0 * (1.0 - k), snap.1 * (1.0 - k), snap.2 * (1.0 - k));
        stance *= 1.0 - k;
        legs = Some((b.legs, k));
    }
    // (however hard and from wherever, within what a neck does)
    let snap = (snap.0.clamp(-0.9, 0.9), snap.1.clamp(-0.6, 0.6), snap.2.clamp(-0.35, 0.35));
    Some(BoxPose { hands, w, lean, twist, side, crouch, stance, head, snap, feet: f.feet(), legs, stick })
}

/// The guard and what he does with it, as `pose` builds them up: where the hands are (left,
/// right, in his own space) and the trunk's lean, twist, tip to the side and crouch.
struct Lay {
    l: V3,
    r: V3,
    lean: f32,
    twist: f32,
    side: f32,
    crouch: f32,
}

/// A punch or a shove thrown (`pose`): the wind-up, the hand going out and coming back, and one
/// that landed staying on him or knocked back off a guard. Returns how far it is wound up and
/// how far out.
fn swing(f: &Fighter, mv: Move, a: &mut Lay, aim: Option<&aim::Aim>) -> (f32, f32) {
    let sp = mv.spec();
    // where its hand ends, how much further he leans in to get it there, and how far that
    // carries his head (the hand of his guard goes with it, and stays off his chin)
    let (to, more, carry) = thrown_at(f, mv, a, aim);
    // (with the rule `apart`, where it ends is out of him as he was where it met him, so the
    // fist slows onto him on its way and is not stopped short at the last by `apart`)
    let to = match aim.filter(|_| crate::compare::on(crate::compare::Rule::Apart)) {
        Some(aim) if mv != Move::Shove => {
            // (his figure let down by the knees, as the punch has him all the way out: the
            // body shot dips him)
            let dip = if mv == Move::Body { 0.17 } else { 0.0 };
            let lift = v3(0.0, aim::drop(a.crouch + dip, f.stance), 0.0);
            aim.met.out_of(to - lift, aim::FIST_R) + lift
        }
        _ => to,
    };
    let u = f.mv_t / sp.hit;
    // a heavy punch: the wind-up first (`WIND_UP` of the way, the shoulder back, the weight
    // shifted, so that it can be read), then the hand goes out fast; the jab and the shove
    // only a short draw back. Each comes back slower than it went: a punch that landed
    // stays on him a moment first, the shoulder rolling on through (and while the hit-pause
    // holds the picture, it holds the fist on him), and one that met a guard is knocked
    // back off it
    let after = f.mv_t - sp.hit;
    let back = sp.total - sp.hit;
    let (ext, pre) = if after >= 0.0 {
        let k = match f.landed {
            1 => (after - 0.06) / (back - 0.06),
            2 => after / (back * 0.7),
            _ => after / back,
        };
        (1.0 - smooth01(k), 0.0)
    } else if mv.heavy() {
        let ext = smooth01((u - WIND_UP) / (1.0 - WIND_UP));
        (ext, smooth01(u / WIND_UP) * (1.0 - ext))
    } else {
        let ext = smooth01((u - 0.2) / 0.8);
        (ext, (u * PI).sin() * (1.0 - ext))
    };
    match mv {
        Move::Jab => {
            a.l = mix(a.l, to, ext) + v3(0.0, 0.0, -0.05) * pre;
            a.twist -= 0.26 * ext;
            a.lean += 0.05 * ext;
        }
        Move::Cross => {
            // the rear hand cocked back by the ear, the shoulder turned away, sat down on it
            a.r = mix(a.r, to, ext) + v3(-0.05, 0.03, -0.17) * pre;
            a.l = mix(a.l, v3(0.1, 1.45, 0.24), ext);
            a.twist += 0.62 * ext - 0.3 * pre;
            a.lean += 0.14 * ext - 0.06 * pre;
            a.crouch += 0.04 * pre;
        }
        Move::Hook => {
            // out to the side with the elbow up and the weight on the lead leg, then round
            // and through
            let wind = v3(0.44, 1.42, 0.30);
            let end = to;
            a.l = if ext < 0.5 { mix(a.l, wind, smooth01(ext * 2.0).max(pre)) } else { mix(wind, end, smooth01(ext * 2.0 - 1.0)) };
            a.twist += 0.32 * pre - 0.55 * ext;
            a.lean += 0.05 * ext;
            a.side += 0.07 * pre - 0.08 * ext;
            a.crouch += 0.04 * pre;
        }
        Move::Body => {
            // dips and draws the rear hand down and back before he digs it in
            a.r = mix(a.r, to, ext) + v3(-0.05, -0.12, -0.12) * pre;
            a.l = mix(a.l, v3(0.1, 1.46, 0.26), ext);
            a.crouch += 0.17 * ext.max(pre);
            a.lean += 0.26 * ext + 0.08 * pre;
            a.twist += 0.45 * ext - 0.2 * pre;
        }
        Move::Shove => {
            // (both hands on his chest: with the rule `apart` on the man's as he stands, if
            // there is one, or as far as the arms go; else a fixed way out in front)
            let (tl, tr) = shove_to(f, a, aim);
            a.l = mix(a.l, tl, ext) + v3(0.0, 0.0, -0.08) * pre;
            a.r = mix(a.r, tr, ext) + v3(0.0, 0.0, -0.08) * pre;
            a.twist += 0.26 * ext;
            a.lean += 0.2 * ext - 0.06 * pre;
        }
    }
    a.lean += more * ext;
    match mv {
        Move::Jab | Move::Hook => a.r += carry * ext,
        Move::Cross | Move::Body => a.l += carry * ext,
        Move::Shove => {}
    }
    // (and, thrown at a man, off his own head however far the punch folds him: the body shot
    // brought his chin down onto it)
    if let Some(aim) = aim.filter(|a| a.w > 0.0) {
        let trunk = aim::Trunk { lean: a.lean, twist: a.twist, side: a.side, hunch: aim.hunch };
        match mv {
            Move::Jab | Move::Hook => a.r = mix(a.r, trunk.off_his_head(a.r), aim.w),
            Move::Cross | Move::Body => a.l = mix(a.l, trunk.off_his_head(a.l), aim.w),
            Move::Shove => {}
        }
    }
    let follow = after >= 0.0 && f.landed != 0;
    if follow {
        // which hand, and which way the punch turns him
        let (hand, turn) = match mv {
            Move::Jab | Move::Hook => (Some(0), -1.0),
            Move::Cross | Move::Body => (Some(1), 1.0),
            Move::Shove => (None, 0.0),
        };
        let through = if f.landed == 1 { 1.0 - smooth01(after / 0.16) } else { 0.0 };
        let bounce = if f.landed == 2 && after < 0.2 { (after / 0.2 * PI).sin() } else { 0.0 };
        a.twist += turn * (0.12 * through - 0.1 * bounce);
        a.lean += 0.05 * through - 0.06 * bounce;
        // (a fist that went to the man is on him already: it is not pushed on into him)
        let on_him = aim.map_or(0.0, |a| a.w);
        let nudge = v3(0.0, 0.0, 0.05) * through * (1.0 - on_him) + v3(0.0, 0.04, -0.12) * bounce;
        match hand {
            Some(0) => a.l += nudge,
            Some(_) => a.r += nudge,
            None => {
                a.l += nudge;
                a.r += nudge;
            }
        }
    }
    // (and kept out of him: the rule `apart`)
    // (a punch that will miss too: it misses past him, not through him)
    if let Some(aim) = aim.filter(|_| crate::compare::on(crate::compare::Rule::Apart)) {
        apart(f, a, aim);
    }
    (pre, ext)
}

/// How far clear of the other man a man's own head is kept, metres; and how much of the arm's
/// reach a shove's hands go out to at most.
const HEAD_CLEAR: f32 = 0.03;
const SHOVE_REACH: f32 = 0.86;

/// A man punching or shoving kept out of the other man (`aim`'s `Body`, as he stands now; the
/// rule `apart`): the lean in behind it cut back until his own head is clear of the other's
/// trunk and head, and each fist (a hand's goal is the middle of the fist: `aim::ARM`) put out
/// onto the other's surface where it would go into him. A fist that lands is on him, not in
/// him.
fn apart(f: &Fighter, a: &mut Lay, aim: &aim::Aim) {
    let lift = v3(0.0, aim::drop(a.crouch, f.stance), 0.0);
    let body = aim::Body { rod: (aim.body.rod.0 + lift, aim.body.rod.1 + lift), mid: aim.body.mid + lift, ..aim.body };
    let trunk = |lean: f32| aim::Trunk { lean, twist: a.twist, side: a.side, hunch: aim.hunch };
    let r = aim::HEAD_R + HEAD_CLEAR;
    for _ in 0..16 {
        if body.inside(aim::own_head(trunk(a.lean)), r).0 <= 0.0 || a.lean <= -0.1 {
            break;
        }
        a.lean -= 0.04;
    }
    a.l = body.out_of(a.l, aim::FIST_R);
    a.r = body.out_of(a.r, aim::FIST_R);
}

/// Where a shove's hands go (left, right, the figure's own space): with the rule `apart` and a
/// man to shove, flat on the front of his chest a hand's width either side of its middle, as
/// far as the arms reach with the trunk as the shove leans it; else the book's, a fixed way
/// out in front.
fn shove_to(f: &Fighter, a: &Lay, aim: Option<&aim::Aim>) -> (V3, V3) {
    let book = (v3(0.15, 1.30, 0.84), v3(-0.15, 1.30, 0.84));
    let Some(aim) = aim.filter(|a| a.w > 0.0 && crate::compare::on(crate::compare::Rule::Apart)) else { return book };
    let lift = v3(0.0, aim::drop(a.crouch, f.stance), 0.0);
    let chest = aim.met.chest() + lift;
    let side = v3(chest.z, 0.0, -chest.x).try_normalize(1e-4).unwrap_or(v3(1.0, 0.0, 0.0)) * 0.13;
    let trunk = aim::Trunk { lean: a.lean + 0.2, twist: a.twist + 0.26, side: a.side, hunch: aim.hunch };
    // (each fist a fist short of his chest: on it; a man out of reach is reached for with the
    // elbows a touch bent, as a shove pushes, not snapped dead straight)
    let to = |k: usize, book: V3, at: V3| mix(book, aim::reach(book, Some(at), trunk.shoulder(k), aim::ARM * SHOVE_REACH), aim.w);
    (to(0, book.0, chest + side), to(1, book.1, chest - side))
}

/// Where each punch's hand ends in the book (the thrower's own space, whoever is in front of
/// him), and how far it has moved his trunk by then (lean, twist, to his side, crouch: what
/// `swing` adds with the hand all the way out).
const BOOK: [((f32, f32, f32), (f32, f32, f32, f32)); 4] = [
    ((0.03, 1.46, 0.98), (0.05, -0.26, 0.0, 0.0)),
    ((0.0, 1.45, 1.02), (0.14, 0.62, 0.0, 0.0)),
    ((-0.12, 1.46, 0.62), (0.05, -0.55, -0.08, 0.0)),
    ((-0.02, 1.02, 0.92), (0.26, 0.45, 0.0, 0.17)),
];

/// Where the hand of the punch `mv` ends (`swing`), how much further he leans in behind it, and
/// how far that lean carries his head:
/// the book's place, or bent to the man it is thrown at (`aim`: his chin, or his ribs for a
/// body shot; as much as `Aim::w`), a fist short of him and no further than the arm reaches
/// from where the punch has put the shoulder (`aim.rs`). `a` is the guard before the punch.
fn thrown_at(f: &Fighter, mv: Move, a: &Lay, aim: Option<&aim::Aim>) -> (V3, f32, V3) {
    let (k, hand) = match mv {
        Move::Jab => (0, 0),
        Move::Cross => (1, 1),
        Move::Hook => (2, 0),
        Move::Body => (3, 1),
        // (a shove is both hands on his chest: not aimed)
        Move::Shove => return (V3::zeros(), 0.0, V3::zeros()),
    };
    let ((x, y, z), (lean, twist, side, crouch)) = BOOK[k];
    let book = v3(x, y, z);
    let Some(aim) = aim.filter(|a| a.w > 0.0) else { return (book, 0.0, V3::zeros()) };
    let trunk = aim::Trunk { lean: a.lean + lean, twist: a.twist + twist, side: a.side + side, hunch: aim.hunch };
    // (his own knees let him down: the man is that much higher in his figure's space)
    let target = (if mv == Move::Body { aim.ribs } else { aim.head }) + v3(0.0, aim::drop(a.crouch + crouch, f.stance), 0.0);
    let more = aim::lean_in(target, trunk, hand) * aim.w;
    let leant = aim::Trunk { lean: trunk.lean + more, ..trunk };
    let carry = leant.neck() - trunk.neck();
    (mix(book, aim::reach(book, Some(target), leant.shoulder(hand), aim::ARM + aim::SHOULDER_OUT), aim.w), more, carry)
}

/// The pose as `pose` builds it up once the guard is in: the hands, how strongly each is wanted,
/// the trunk, and the head snapped by a blow.
struct Took {
    hands: [V3; 2],
    w: [f32; 2],
    lean: f32,
    twist: f32,
    side: f32,
    crouch: f32,
    snap: (f32, f32, f32),
}

/// A blow taken (`e`: how far it is blended in): blended in over 50 ms and out over a quarter to
/// nearly half a second, as hard as it was and he is tired, worn and rocked, and the way it was
/// going.
fn blow(f: &Fighter, e: f32, o: &mut Took) {
    let a = e * f.react_pow;
    let (dx, dz) = f.react_dir;
    // (each blow is drawn as it lands from in front; from the side or behind he is pushed
    // the way it went, the head going with it)
    let k = a * (0.35 + 0.65 * (-dz).clamp(0.0, 1.0));
    let mut dh = [V3::zeros(); 2];
    match f.react_kind {
        Hit::Jab => {
            // the head snaps back and a little aside, away from the fist on his right
            o.snap = (0.12 * k, 0.30 * k, -0.04 * k);
            o.lean -= 0.08 * k;
            dh = [v3(0.0, 0.02, -0.06) * k, v3(0.0, 0.02, -0.05) * k];
        }
        Hit::Cross => {
            // from his left: the head and the shoulders turn to his right with it, the right
            // arm flails out, he sits back on it
            o.snap = (-0.42 * k, 0.16 * k, 0.12 * k);
            o.twist += 0.26 * k;
            o.side -= 0.08 * k;
            o.lean -= 0.07 * k;
            dh = [v3(0.03, 0.03, -0.06) * k, v3(-0.17, -0.1, -0.09) * k];
        }
        Hit::Hook => {
            // from his right, round the side: the same, to his left, the left arm out
            o.snap = (0.4 * k, 0.06 * k, -0.16 * k);
            o.twist -= 0.32 * k;
            o.side += 0.12 * k;
            o.lean -= 0.03 * k;
            dh = [v3(0.18, -0.12, -0.1) * k, v3(0.04, 0.02, -0.04) * k];
        }
        Hit::Body if crate::compare::on(crate::compare::Rule::Stagger) => {
            // folds a little round it, the breath driven out of him: the hand on the side it
            // landed (a rear hand's, on his left) to his ribs, the other kept up by his chin,
            // the knees given a little; however hard, no more than a man takes one and stays
            // in it (the rule `stagger`: not bowed over, both hands together at his belly)
            let c = (e * 1.2).min(1.0);
            let k = k.min(1.2);
            o.hands[0] = mix(o.hands[0], v3(0.15, 1.1, 0.14), c);
            o.hands[1] = mix(o.hands[1], v3(-0.1, 1.36, 0.2), 0.5 * c);
            o.lean += 0.1 * e + 0.14 * k;
            o.crouch += 0.025 * e + 0.035 * k;
            o.twist += 0.14 * k;
            o.side += 0.05 * k;
            o.snap = (0.0, -0.06 * e - 0.1 * k, 0.0);
            o.w = [o.w[0].max(c), o.w[1].max(c)];
        }
        Hit::Body => {
            // folds at the waist round it, the hands drop to the belly, the knees go, the
            // breath driven out of him (the head down)
            let c = (e * 1.2).min(1.0);
            o.hands = [mix(o.hands[0], v3(0.08, 1.02, 0.26), c), mix(o.hands[1], v3(-0.06, 0.98, 0.24), c)];
            // (even a light one shows: the fold is how a man takes it there)
            o.lean += 0.22 * e + 0.38 * k;
            o.crouch += 0.05 * e + 0.08 * k;
            o.twist += 0.12 * k;
            o.snap = (0.0, -0.12 * e - 0.2 * k, 0.0);
            o.w = [o.w[0].max(c), o.w[1].max(c)];
        }
        Hit::Block => {
            // on the guard: the arms jolted back towards his face, the chest nudged back; the
            // head stays behind the fists
            dh = [v3(0.0, 0.03, -0.08) * k, v3(0.0, 0.03, -0.08) * k];
            o.lean -= 0.07 * k;
            o.snap = (0.0, -0.02 * k, 0.0);
        }
        Hit::Shove => {
            o.lean -= 0.15 * k;
            o.snap = (0.0, 0.1 * k, 0.0);
            dh = [v3(0.08, -0.05, -0.05) * k, v3(-0.08, -0.05, -0.05) * k];
        }
    }
    // pushed sideways or from behind: the chest goes with it, the head the most
    o.side += 0.12 * dx * a;
    o.snap.0 += 0.3 * dx * a;
    o.lean += 0.2 * dz.max(0.0) * a;
    o.snap.1 -= 0.25 * dz.max(0.0) * a;
    for j in 0..2 {
        o.hands[j] += dh[j];
        o.w[j] = o.w[j].max(0.8 * e);
    }
}

/// The figure of a man on the floor or getting up (`ragdoll::fall::Body`) as a pose
/// (`render::pose_human` tips the whole of him as the body says, `Gait::floor`).
pub fn body_pose(b: &fall::Body) -> BoxPose {
    let hip = b.hip_height();
    BoxPose { hands: [b.hand_local(0, hip), b.hand_local(1, hip)], w: [b.hw; 2], lean: b.lean, twist: b.twist, side: b.side, crouch: 0.0, stance: 0.0, head: b.head, snap: (0.0, 0.0, 0.0), feet: NO_FEET, legs: Some((b.legs, 1.0)), stick: None }
}

/// A lookout with a phone to his ear (`gang.rs`): the right hand up by the head, the other in
/// a pocket, turned a little away.
pub fn phone_pose(t: f32) -> BoxPose {
    let nod = 0.02 * (t * 2.3).sin();
    BoxPose { hands: [v3(0.2, 0.86, 0.06), v3(-0.19, 1.58 + nod, 0.08)], w: [0.8, 1.0], lean: 0.03, twist: 0.12, side: 0.0, crouch: 0.0, stance: 0.0, head: (-0.25, -0.05), snap: (0.0, 0.0, 0.0), feet: NO_FEET, legs: None, stick: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `BOOK` says what `swing` does with the hand all the way out and nobody to throw at:
    /// the hand at the book's place, the trunk moved by the book's amounts.
    #[test]
    fn the_book_is_where_a_punch_thrown_at_nobody_ends() {
        for (k, mv) in [Move::Jab, Move::Cross, Move::Hook, Move::Body].into_iter().enumerate() {
            let mut f = Fighter::hostile(Style::Brawler);
            assert!(f.throw(mv));
            f.mv_t = mv.spec().hit;
            f.mv_done = true;
            let mut a = Lay { l: v3(0.1, 1.3, 0.4), r: v3(-0.1, 1.4, 0.2), lean: 0.0, twist: 0.0, side: 0.0, crouch: 0.0 };
            swing(&f, mv, &mut a, None);
            let ((x, y, z), (lean, twist, side, crouch)) = BOOK[k];
            let to = v3(x, y, z);
            let hand = if k % 2 == 0 { a.l } else { a.r };
            assert!((hand - to).norm() < 1e-6, "{mv:?}: {hand:?}");
            for (got, want) in [(a.lean, lean), (a.twist, twist), (a.side, side), (a.crouch, crouch)] {
                assert!((got - want).abs() < 1e-6, "{mv:?}: {got} for {want}");
            }
        }
    }

    /// A punch thrown at a man ends a fist short of his chin where the arm reaches him, the
    /// same punch at nobody where it always did; one that will miss (`w` 0) keeps the book's
    /// line; and the wind-up is not bent.
    #[test]
    fn a_punch_goes_to_the_man_it_is_thrown_at_and_stops_on_him() {
        use aim::{Aim, Stood, FIST_R, HEAD_R};
        let me = Stood::new(V3::zeros(), 0.0, 1.0, 1.0, None);
        for (mv, hand) in [(Move::Jab, 0), (Move::Cross, 1), (Move::Hook, 0)] {
            let mut f = Fighter::hostile(Style::Ladjo);
            f.stance = 1.0;
            assert!(f.throw(mv));
            f.mv_t = mv.spec().hit;
            f.mv_done = true;
            let book = pose(&f, 0.0).unwrap();
            for (d, size) in [(0.8, 0.94), (0.9, 1.06)] {
                let guard = pose(&Fighter { stance: 1.0, ..Fighter::hostile(Style::Brawler) }, 0.0).unwrap();
                let him = Stood::new(v3(0.0, 0.0, d), PI, size, 0.5, Some(&guard));
                let aim = Aim::of(&me, &him, 1.0);
                let p = pose_aimed(&f, 0.0, Some(&aim)).unwrap();
                // (his figure's space is let down by his knees: `aim::drop`)
                let fist = p.hands[hand] - v3(0.0, aim::drop(p.crouch, p.stance), 0.0);
                let gap = (fist - him.head_mid()).norm() - HEAD_R * size - FIST_R;
                assert!((-0.012..0.012).contains(&gap), "{mv:?} at {d} m, size {size}: the fist is {gap} m off his head");
                assert!((p.hands[hand] - book.hands[hand]).norm() > 0.05, "{mv:?}: not where the book has it");
                // (the other hand is the book's, but for being kept off his own head)
                assert!((p.hands[1 - hand] - book.hands[1 - hand]).norm() < 0.09, "{mv:?}: the hand of his guard has gone from {:?} to {:?}", book.hands[1 - hand], p.hands[1 - hand]);
                // one that will miss is the book's (with the rule `apart` off: on, it is kept
                // out of him too, `hands_and_head_stay_out_of_the_man_close_in`)
                crate::compare::set(crate::compare::Rule::Apart, false);
                let miss = pose_aimed(&f, 0.0, Some(&Aim { w: 0.0, ..aim })).unwrap();
                crate::compare::set(crate::compare::Rule::Apart, true);
                assert_eq!((miss.hands, miss.lean, miss.twist), (book.hands, book.lean, book.twist));
            }
            // out of the arm's reach it is reached for, leaning in, and no more
            let far = Aim::of(&me, &Stood::new(v3(0.0, 0.0, 1.6), PI, 1.0, 0.5, None), 1.0);
            let p = pose_aimed(&f, 0.0, Some(&far)).unwrap();
            assert!(p.lean > book.lean + 0.2 && p.lean < book.lean + 0.43, "{mv:?} leans in: {} from {}", p.lean, book.lean);
            assert_eq!(p.twist, book.twist);
            // the wind-up: nothing of the aim
            if mv.heavy() {
                let mut w = f.clone();
                w.mv_t = mv.spec().hit * WIND_UP * 0.9;
                w.mv_done = false;
                let near = Aim::of(&me, &Stood::new(v3(0.0, 0.0, 0.9), PI, 1.0, 0.5, None), 1.0);
                let (x, y) = (pose(&w, 0.0).unwrap(), pose_aimed(&w, 0.0, Some(&near)).unwrap());
                assert_eq!((x.hands, x.lean, x.twist), (y.hands, y.lean, y.twist), "{mv:?}: the wind-up is the book's");
            }
        }
    }

    /// Thrown at a man close in, a punch's fist and a shove's hands end on him, not in him, and
    /// the thrower's head stays out of him however far in he leans (the rule `apart`); a shove
    /// puts both hands on the front of his chest. Off, a shove at 0.72 m went through the front
    /// of his chest and round his sides.
    #[test]
    fn hands_and_head_stay_out_of_the_man_close_in() {
        use aim::{Aim, Body, Stood, Trunk, FIST_R};
        let me = Stood::new(V3::zeros(), 0.0, 1.0, 1.0, None);
        let guard = pose(&Fighter { stance: 1.0, ..Fighter::hostile(Style::Brawler) }, 0.0).unwrap();
        let thrown = |mv: Move, d: f32| {
            let mut f = Fighter::hostile(Style::Ladjo);
            f.stance = 1.0;
            assert!(f.throw(mv));
            f.mv_t = mv.spec().hit;
            f.mv_done = true;
            let him = Stood::new(v3(0.0, 0.0, d), PI, 1.0, 0.5, Some(&guard));
            let aim = Aim::of(&me, &him, 1.0);
            let p = pose_aimed(&f, 0.0, Some(&aim)).unwrap();
            let lift = v3(0.0, aim::drop(p.crouch, p.stance), 0.0);
            (p, aim.body, lift)
        };
        let deep = |b: &Body, c: V3, r: f32| b.inside(c, r).0;
        for mv in [Move::Jab, Move::Cross, Move::Hook, Move::Body, Move::Shove] {
            for d in [0.55, 0.7, 0.85, 1.0] {
                let (p, b, lift) = thrown(mv, d);
                for k in 0..2 {
                    let into = deep(&b, p.hands[k] - lift, FIST_R);
                    assert!(into < 0.005, "{mv:?} at {d} m: fist {k} {into} m into him");
                }
                let head = aim::own_head(Trunk { lean: p.lean, twist: p.twist, side: p.side, hunch: 1.0 });
                assert!(deep(&b, head - lift, aim::HEAD_R) < 0.005, "{mv:?} at {d} m: his head in the man's");
            }
        }
        // a shove at 0.72 m: both hands on the front of his chest (flat across it, where the
        // rod that stands for his trunk is round: up to 6 cm off the rod a hand's width aside)
        let (p, b, lift) = thrown(Move::Shove, 0.72);
        for k in 0..2 {
            let gap = -deep(&b, p.hands[k] - lift, FIST_R);
            assert!((-0.005..0.065).contains(&gap), "the shove's hand {k} is {gap} m off his chest");
        }
        assert!((p.hands[0] - p.hands[1]).x > 0.15, "a hand either side");
        crate::compare::set(crate::compare::Rule::Apart, false);
        let (p, b, lift) = thrown(Move::Shove, 0.72);
        crate::compare::set(crate::compare::Rule::Apart, true);
        assert!(p.hands[0].z - b.chest().z > 0.1, "off: the hands through the front of his chest, round his sides");
        let _ = lift;
    }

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

    /// The heavy punches can be read: from the first of the wind-up to the moment it lands is,
    /// with the rule `tells` (`boxing/tells.rs`), 20 frames for a boxer, 22 for a brawler and
    /// 26 for the big lad (the player's as the book); with it off about a quarter to a third of
    /// a second for every man who throws them (the book's `hit` by his `pace`). The jab is
    /// quicker than any of them, and through the wind-up the hand that will land is drawn
    /// back, not yet on its way.
    #[test]
    fn a_heavy_punch_shows_its_wind_up_before_it_lands() {
        use crate::compare::{self, Rule};
        let frames = |style: Style, mv: Move| -> u32 {
            let mut f = Fighter::hostile(style);
            assert!(f.throw(mv));
            (1..120).find(|_| f.tick(1.0 / 60.0).is_some()).unwrap()
        };
        for rule in [false, true] {
            compare::set(Rule::Tells, rule);
            for style in [Style::Boxer, Style::Ladjo, Style::Brawler, Style::BigLad] {
                let pace = style.spec().pace;
                for mv in [Move::Cross, Move::Hook, Move::Body] {
                    let secs = mv.spec().hit * pace;
                    let n = frames(style, mv);
                    let want = match (rule, style) {
                        (true, Style::Boxer) => Some(20),
                        (true, Style::Brawler) => Some(22),
                        (true, Style::BigLad) => Some(26),
                        _ => None,
                    };
                    match want {
                        Some(w) => assert_eq!(n, w, "{} {}", style.spec().name, mv.spec().name),
                        None => {
                            assert!((0.245..=0.39).contains(&secs), "{} {}: {secs:.3} s from wind-up to landing", style.spec().name, mv.spec().name);
                            // (a frame either way: the clock is summed a step at a time)
                            assert!((n as f32 - secs * 60.0).abs() < 1.01, "{} {}: as the book, {n} frames", style.spec().name, mv.spec().name);
                        }
                    }
                    assert!(frames(style, Move::Jab) as f32 <= n as f32 * 0.7);
                }
            }
        }
        compare::set(Rule::Tells, true);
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
        // every blow at its hardest, at its height, from in front and from the side, on a man
        // with his hands up and one with them down; a stumble, covering up, getting up
        for stance in [1.0, 0.0] {
            for kind in [Hit::Jab, Hit::Cross, Hit::Hook, Hit::Body, Hit::Block, Hit::Shove] {
                for dir in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0)] {
                    let mut f = Fighter::hostile(Style::Boxer);
                    f.stance = stance;
                    f.stamina = 0.0;
                    f.guard = 0.0;
                    f.daze = 0.9;
                    f.take(kind, 9.0);
                    f.react_dir = dir;
                    f.react -= REACT_IN;
                    f.shuffle(1.4, dir, 3);
                    f.step_t = 0.2;
                    f.stumble = 0.4;
                    f.stumble_len = 0.6;
                    f.step_dir = dir;
                    states.push(f);
                }
            }
            let mut f = Fighter::hostile(Style::Boxer);
            f.stance = stance;
            f.cower = 0.6;
            states.push(f.clone());
            f.cower_run = true;
            states.push(f.clone());
            f.cower = 0.0;
            f.stagger = 0.5;
            f.broken = 0.5;
            for fell in [None, Some(fall::FallKind::Back), Some(fall::FallKind::Side(true))] {
                for k in 0..5 {
                    f.fell = fell;
                    f.rise = RISE * (1.0 - k as f32 / 5.0);
                    states.push(f.clone());
                }
            }
        }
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
            assert!(p.lean.abs() < 1.2 && p.twist.abs() < 1.2 && p.side.abs() < 0.6 && (0.0..0.8).contains(&p.crouch), "{p:?}");
            assert!(p.snap.0.abs() < 1.0 && p.snap.1.abs() < 0.7 && p.snap.2.abs() < 0.4, "the head snapped too far: {:?}", p.snap);
            for (x, z, lift) in p.feet {
                assert!(x.abs() < 0.6 && z.abs() < 0.6 && (0.0..0.6).contains(&lift), "a foot off by {x:.2}, {z:.2}");
            }
        }
        assert!(pose(&Fighter::new(Style::Boxer), 0.0).is_none(), "hands down, nothing happening: no pose");
    }

    fn peak(kind: Hit, pow: f32) -> BoxPose {
        let mut f = Fighter::hostile(Style::Boxer);
        f.stance = 1.0;
        f.take(kind, pow);
        f.react -= REACT_IN;
        pose(&f, 0.0).unwrap()
    }

    /// A blow shows at once (50 ms) and goes over 250 to 450 ms; each its own way: the jab
    /// snaps the head back, the cross turns head and shoulders to his right and flails the
    /// right arm, the hook the same to his left, the body shot folds him a little, a hand to his
    /// ribs (the rule `stagger`; off, bowed over with both hands down),
    /// a blocked one leaves the head where it was; and the harder it was, and the more tired
    /// and worn he is, the more it shows.
    #[test]
    fn a_blow_shows_its_way_quickly_and_goes() {
        for kind in [Hit::Jab, Hit::Cross, Hit::Hook, Hit::Body, Hit::Block, Hit::Shove] {
            for pow in [0.3, 1.0, 1.9] {
                let mut f = Fighter::hostile(Style::Boxer);
                f.take(kind, pow);
                let out = f.react_len - REACT_IN;
                assert!((0.249..=0.451).contains(&out), "{kind:?}: out over {out:.2} s");
                assert_eq!(f.react_env(), 0.0, "{kind:?}: nothing the instant it lands (the hit-pause holds that)");
                f.tick(REACT_IN);
                assert!(f.react_env() > 0.99, "{kind:?}: all of it 50 ms on");
                f.tick(out - 0.01);
                assert!(f.react_env() < 0.02, "{kind:?}: gone by the end");
            }
        }
        let rest = {
            let mut f = Fighter::hostile(Style::Boxer);
            f.stance = 1.0;
            pose(&f, 0.0).unwrap()
        };
        let jab = peak(Hit::Jab, 1.0);
        assert!(jab.snap.1 > 0.2 && jab.lean < rest.lean, "the jab: the chin up, back");
        let cross = peak(Hit::Cross, 1.0);
        assert!(cross.snap.0 < -0.3 && cross.twist > rest.twist + 0.2 && cross.hands[1].x < rest.hands[1].x - 0.1, "the cross: to his right, the right arm out");
        let hook = peak(Hit::Hook, 1.0);
        assert!(hook.snap.0 > 0.3 && hook.twist < rest.twist - 0.2 && hook.hands[0].x > rest.hands[0].x + 0.1, "the hook: to his left, the left arm out");
        // the body shot: folded a little round it, the hand on that side to his ribs and the
        // other kept up, however hard (the rule `stagger`); off, bowed over, both hands down
        for pow in [1.0, 1.9] {
            let body = peak(Hit::Body, pow);
            assert!(body.lean > rest.lean + 0.15 && body.lean < rest.lean + 0.4 && body.crouch > rest.crouch + 0.03 && body.crouch < rest.crouch + 0.1, "the body shot at {pow}: folded a little, {} from {}", body.lean, rest.lean);
            assert!(body.hands[0].y < rest.hands[0].y - 0.15 && body.hands[1].y > rest.hands[1].y - 0.12, "the body shot at {pow}: his left hand to his ribs, the right kept up: {:?} from {:?}", body.hands, rest.hands);
        }
        crate::compare::set(crate::compare::Rule::Stagger, false);
        let body = peak(Hit::Body, 1.0);
        crate::compare::set(crate::compare::Rule::Stagger, true);
        assert!(body.lean > rest.lean + 0.3 && body.crouch > rest.crouch + 0.05 && body.hands[0].y < rest.hands[0].y - 0.2 && body.hands[1].y < rest.hands[1].y - 0.3, "the body shot, the rule off: folded, hands down");
        let block = peak(Hit::Block, 1.0);
        assert!(block.snap.0.abs() < 0.01 && block.snap.1 <= 0.0 && block.hands[0].z < rest.hands[0].z - 0.05, "blocked: the arms jolted, no head snap");
        // harder, and on a tired man with a worn guard, shows more
        assert!(peak(Hit::Cross, 1.4).snap.0 < cross.snap.0 - 0.1);
        let mut f = Fighter::hostile(Style::Boxer);
        f.stance = 1.0;
        f.stamina = 0.0;
        f.guard = 0.1;
        f.take(Hit::Cross, 1.0);
        f.react -= REACT_IN;
        assert!(pose(&f, 0.0).unwrap().snap.0 < cross.snap.0 - 0.15, "a tired man takes it worse");
    }

    /// Knocked back, his feet go with him a step at a time, the one nearer where he goes
    /// first, and come back under him; a stumble takes three.
    #[test]
    fn the_feet_step_with_a_blow_and_come_back_under_him() {
        for (dir, n) in [((0.0, -1.0), 2), ((1.0, 0.0), 2), ((0.0, -1.0), 3)] {
            let mut f = Fighter::hostile(Style::Boxer);
            f.shuffle(0.6, dir, n);
            let first = if dir.0 + dir.1 >= 0.0 { 0 } else { 1 };
            let mut lifted = [false; 2];
            let mut led = false;
            for i in 0..60 {
                let p = f.feet();
                for j in 0..2 {
                    if p[j].2 > 0.1 {
                        lifted[j] = true;
                    }
                }
                if i == 9 {
                    // the leading foot is out ahead the way he goes
                    led = p[first].0 * dir.0 + p[first].1 * dir.1 > 0.05;
                }
                f.tick(1.0 / 60.0);
            }
            assert!(led && lifted[0] && lifted[1], "{dir:?}: both feet step, the near one first");
            assert_eq!(f.feet(), [(0.0, 0.0, 0.0); 2], "and are back under him");
        }
    }

    /// His own punch: one that lands stays on the man a moment, the shoulder rolling through;
    /// one blocked is knocked back off the guard sooner than one that missed comes back.
    #[test]
    fn a_punch_that_lands_follows_through_and_one_blocked_recoils() {
        let reach = |landed: u8, after: f32| {
            let mut f = Fighter::hostile(Style::Ladjo);
            f.stance = 1.0;
            f.throw(Move::Cross);
            f.landed = landed;
            f.mv_t = Move::Cross.spec().hit + after;
            pose(&f, 0.0).unwrap().hands[1].z
        };
        assert!(reach(1, 0.0) > reach(0, 0.0) + 0.03, "landed: rolled through");
        assert!(reach(1, 0.08) > reach(0, 0.08) + 0.02, "landed: the fist stays");
        assert!(reach(2, 0.08) < reach(0, 0.08) - 0.05, "blocked: knocked back");
    }
}
