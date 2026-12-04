//! A blow landing: the rules of one punch arriving on a man (`resolve`), and all that follows
//! from it for the two of them, worked out in one place whoever threw it (`land`): how hard he
//! is knocked, the steps he takes, what is heard, whether the picture holds and the camera
//! shakes, and what the harness is told became of it. Functions of the two fighters and plain
//! values: nothing of the simulation, which only finds who is in front of the punch and does
//! what `Landed` says (`fight::punch_lands`). The numbers are `tune::TUNE`'s.
use super::tune::{Blow, TUNE};
use super::wear::{self, Worn};
use super::{Fighter, Hit, Move};

/// What became of a punch.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Outcome {
    Slipped,
    Blocked { broke: bool },
    Clean { counter: bool, down: bool, daze: f32 },
    Shoved,
}

/// One punch, thrown by `att`, arriving on `vic` (already known to be in reach): the rules of
/// the fight in one place. A guard stops punches to the head and is worn down by them; a slip
/// takes the head out of the way of a straight punch and a duck goes under a hook; the body
/// shot goes under a high guard and takes the wind; a punch that catches a man mid-swing or
/// just after he has missed counts for more.
pub(crate) fn resolve(att: &mut Fighter, vic: &mut Fighter, mv: Move, extra: f32) -> Outcome {
    let r = &TUNE.rules;
    let sp = mv.spec();
    let power = att.power() * extra;
    if mv == Move::Shove {
        vic.guard = (vic.guard - sp.guard).max(0.0);
        let hard = (vic.mv.is_some() && !vic.mv_done) || vic.tired();
        vic.mv = None;
        vic.queue = None;
        vic.buf.clear();
        vic.follow = None;
        vic.stagger = vic.stagger.max(if hard { r.shove_stagger.1 } else { r.shove_stagger.0 });
        vic.take(Hit::Shove, if hard { r.shove_shows.1 } else { r.shove_shows.0 });
        if hard {
            vic.stumble = vic.stumble.max(r.shove_stumble);
            vic.stumble_len = vic.stumble;
        }
        att.landed = 1;
        return Outcome::Shoved;
    }
    if vic.slipping() {
        let evades = matches!((mv, vic.slip), (Move::Jab, _) | (Move::Cross, 1 | 2) | (Move::Hook, 3));
        if evades {
            // (a punch slipped wears the man who threw it as one that met nothing)
            let c = wear::cost(att, mv);
            wear::wear(att, Worn::Missed(c));
            att.whiff = super::tells::slipped_open();
            att.landed = 0;
            return Outcome::Slipped;
        }
    }
    let hurt = vic.style.spec().hurt;
    if vic.block && vic.guard > 0.0 && vic.stagger <= 0.0 && sp.high {
        vic.guard -= sp.guard * power;
        vic.daze = (vic.daze + sp.daze * power * hurt * r.block_daze).min(r.block_daze_most);
        vic.take(Hit::Block, sp.guard * power / r.block_shows);
        att.landed = 2;
        let c = wear::cost(att, mv);
        wear::wear(att, Worn::Blocked(c));
        if vic.guard <= 0.0 {
            vic.guard = 0.0;
            vic.broken = r.broken;
            vic.stagger = r.broken_stagger;
            vic.block = false;
            // (the guard gone: he is knocked about by it, arms out)
            vic.stumble = r.broken_stumble;
            vic.stumble_len = r.broken_stumble;
            return Outcome::Blocked { broke: true };
        }
        return Outcome::Blocked { broke: false };
    }
    let counter = vic.whiff > 0.0 || (vic.mv.is_some() && !vic.mv_done);
    let mut d = sp.daze * power * hurt;
    if counter {
        d *= r.counter;
    }
    if !sp.high && vic.block {
        d *= r.body_on_guard;
    }
    if !sp.high && vic.slip == 3 {
        d *= r.body_on_duck;
    }
    if vic.stagger > 0.0 {
        d *= r.on_stagger;
    }
    vic.daze += d;
    // two clean ones close together take his feet from under him as one heavy one does
    let quick = vic.since_hit < r.quick.0 && d >= r.quick.1;
    vic.since_hit = 0.0;
    if !sp.high {
        vic.stamina = (vic.stamina - r.body_wind * power).max(0.0);
        wear::wear(vic, Worn::Body(power));
    }
    vic.take_punch(mv, d);
    att.landed = 1;
    if d >= r.stumble_at || quick {
        // a stumble (a hook, a counter, the big lad's cross, or two quick ones): he is off
        // balance for a moment and can do nothing about it (`free`), the harder the blow the
        // longer; it counts for nothing else in the fight
        let len = (r.stumble.0 + (d - r.stumble.1).max(0.0) * r.stumble.2).min(r.stumble.3);
        if vic.stumble < len * r.stumble_keeps {
            vic.stumble = len;
            vic.stumble_len = len;
        }
    }
    if d >= r.stops_at || counter {
        if vic.mv.is_some() && !vic.mv_done {
            vic.mv = None;
        }
        vic.queue = None;
        vic.buf.clear();
        vic.follow = None;
    }
    if d >= r.stagger_at {
        vic.stagger = vic.stagger.max(r.stagger);
    }
    Outcome::Clean { counter, down: vic.daze >= r.down_at, daze: d }
}

/// Whose blow it is: the player's on a man, or a man's on the player.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Side {
    His,
    Theirs,
}

impl Side {
    fn blow(self) -> &'static Blow {
        match self {
            Side::His => &TUNE.his,
            Side::Theirs => &TUNE.theirs,
        }
    }

    /// A punch of this side's that reaches nobody leaves its thrower open this long, seconds.
    pub(crate) fn miss_open(self) -> f32 {
        self.blow().miss_open
    }
}

/// What a blow that reached a man did, for whoever puts it into the world.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Landed {
    pub(crate) outcome: Outcome,
    /// How hard the man it reached is knocked along its way, m/s (0: not at all).
    pub(crate) knock: f32,
    /// What is heard where he stands, in order: the sound and how loud.
    pub(crate) sounds: Vec<(&'static str, f32)>,
    /// What the harness is told became of it (`box_last`, after the move's name).
    pub(crate) say: &'static str,
    /// It went in clean: it counts, the picture holds on it (`down`: it puts him on the
    /// floor), and the camera shakes at least this much, if at all.
    pub(crate) clean: Option<Clean>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Clean {
    pub(crate) down: bool,
    pub(crate) shake: Option<f32>,
}

/// A punch that has reached a man: the rules (`resolve`), and what follows from the outcome.
/// `edge`: what the thrower's punches count for beyond his own power.
pub(crate) fn land(att: &mut Fighter, vic: &mut Fighter, mv: Move, edge: f32, side: Side) -> Landed {
    let (b, k) = (side.blow(), &TUNE.knock);
    let his = side == Side::His;
    let loud = |v: (f32, f32, f32), daze: f32| (v.0 + daze * v.1).min(v.2);
    let outcome = resolve(att, vic, mv, edge);
    let mut l = Landed { outcome, knock: 0.0, sounds: vec![], say: "", clean: None };
    match outcome {
        Outcome::Slipped => {
            // (the fist through where his head was: `tells.rs`)
            if let Some(v) = super::tells::swish() {
                l.sounds.push(("swish", v));
            }
            l.say = if his { "slipped" } else { "you-slipped" };
        }
        Outcome::Blocked { broke } => {
            // (duller: knuckles on forearms, no crack, nothing held, the camera left alone)
            l.sounds.push(("block", if broke { b.block_vol.1 } else { b.block_vol.0 }));
            l.say = match (his, broke) {
                (true, true) => "guard-broken",
                (true, false) => "blocked",
                (false, true) => "your-guard-broken",
                (false, false) => "you-blocked",
            };
            l.knock = k.blocked;
        }
        Outcome::Shoved => {
            l.sounds.push(("step", b.shove_vol));
            l.say = if his { "shoved" } else { "you-shoved" };
            l.knock = k.shoved;
        }
        Outcome::Clean { counter, down, daze } => {
            // the crack of the knuckles over the thud of it going in (to the body, the
            // breath knocked out of him with it)
            l.sounds.push(("punch", loud(b.punch_vol, daze)));
            l.sounds.push(("thud", loud(b.thud_vol, daze)));
            if mv == Move::Body {
                l.sounds.push(("oof", loud(b.oof_vol, daze)));
            }
            l.say = match (his, down, counter) {
                (true, true, _) => "down",
                (true, false, true) => "counter",
                (true, false, false) => "clean",
                (false, true, _) => "you-down",
                (false, false, _) => "you-hit",
            };
            l.knock = k.clean.0 + daze * k.clean.1;
            l.clean = Some(Clean { down, shake: (mv.heavy() || down).then(|| b.shake.0 + daze * b.shake.1) });
        }
    }
    l
}

impl Landed {
    /// The man it reached is knocked: which way he reels (`dir`: the blow's way in his own
    /// frame) and the steps he takes to keep his feet.
    pub(crate) fn rock(&self, vic: &mut Fighter, dir: (f32, f32)) {
        let k = &TUNE.knock;
        vic.react_dir = dir;
        vic.shuffle(self.knock / k.carried, dir, if vic.stumble > 0.0 { k.steps.1 } else { k.steps.0 });
    }
}
