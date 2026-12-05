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
    /// It met him, but not square (`Contact::Glancing`): less daze, a smaller reaction, no
    /// stagger or stumble and no hit pause.
    Glanced { down: bool, daze: f32 },
}

/// How a punch that counts met the man (task F9; the rule `glance`): square on, or a glancing
/// blow that does less and shows less.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Contact {
    Clean,
    Glancing,
}

/// How a punch met the man, and what it is worth for it: a factor of a clean blow's.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Quality {
    pub(crate) contact: Contact,
    pub(crate) worth: f32,
}

impl Quality {
    /// Square on and full worth (the rule `glance` off: every punch that counts).
    pub(crate) const FULL: Quality = Quality { contact: Contact::Clean, worth: 1.0 };
}

/// How well a punch of `mv` meets a man `d` off (middle to middle) and `off` radians off the
/// way its thrower faces, `far` being as far off as it still counts: full worth near its best
/// distance (`Lunge`; within `Glance::full` closer, `Glance::full_far` further), falling to
/// `Glance::far` at the far edge; a jab or a cross smothered, too close to straighten, down to
/// `Glance::smothered` at `Glance::smother` and closer (a hook and a body shot are at their
/// best close in); no more than `Glance::wide` on a man well off to the side. Under
/// `Glance::glancing` it is a glancing blow. A shove is always clean.
pub(crate) fn quality(d: f32, off: f32, mv: Move, far: f32) -> Quality {
    let g = &TUNE.glance;
    let Some(best) = TUNE.lunge.best(mv) else { return Quality::FULL };
    let fall = |u: f32, to: f32| 1.0 - u.clamp(0.0, 1.0) * (1.0 - to);
    let mut worth = 1.0;
    if d > best + g.full_far {
        worth = fall((d - best - g.full_far) / (far - best - g.full_far).max(0.01), g.far);
    } else if d < best - g.full && matches!(mv, Move::Jab | Move::Cross) {
        worth = fall((best - g.full - d) / (best - g.full - g.smother).max(0.01), g.smothered);
    }
    if off > g.off {
        worth = worth.min(g.wide);
    }
    let contact = if worth < g.glancing { Contact::Glancing } else { Contact::Clean };
    Quality { contact, worth }
}

/// One punch, thrown by `att`, arriving on `vic` (already known to be in reach): the rules of
/// the fight in one place. A guard stops punches to the head and is worn down by them; a slip
/// takes the head out of the way of a straight punch and a duck goes under a hook; the body
/// shot goes under a high guard and takes the wind; a punch that catches a man mid-swing or
/// just after he has missed counts for more.
pub(crate) fn resolve(att: &mut Fighter, vic: &mut Fighter, mv: Move, extra: f32) -> Outcome {
    resolve_at(att, vic, mv, extra, Quality::FULL)
}

/// `resolve` for a punch that met the man as `q` says: what gets through a guard or a slip
/// worth `q.worth` of a clean one, and a glancing one (`Outcome::Glanced`) only dazes him.
pub(crate) fn resolve_at(att: &mut Fighter, vic: &mut Fighter, mv: Move, extra: f32, q: Quality) -> Outcome {
    resolve_on(att, vic, mv, extra, q, 1.0)
}

/// `resolve_at` with the daze that gets through multiplied by `winded` (the player's punch on a
/// man out of wind: `winded::by`).
fn resolve_on(att: &mut Fighter, vic: &mut Fighter, mv: Move, extra: f32, q: Quality, winded: f32) -> Outcome {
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
    d *= q.worth * winded;
    if q.contact == Contact::Glancing {
        // (it met him, not square: dazed by it and the wind out of him by as much, and a
        // flinch, nothing more)
        vic.daze += d;
        super::winded::glanced(vic);
        if !sp.high {
            vic.stamina = (vic.stamina - r.body_wind * power * q.worth).max(0.0);
            wear::wear(vic, Worn::Body(power * q.worth));
        }
        vic.take(Hit::of(mv), (d / 0.15).clamp(0.35, 1.6) * TUNE.glance.shows);
        att.landed = 1;
        return Outcome::Glanced { down: vic.daze >= r.down_at, daze: d };
    }
    vic.daze += d;
    // two clean ones close together take his feet from under him as one heavy one does
    let quick = vic.since_hit < r.quick.0 && d >= r.quick.1;
    vic.since_hit = 0.0;
    if !sp.high {
        vic.stamina = (vic.stamina - r.body_wind * power * q.worth).max(0.0);
        wear::wear(vic, Worn::Body(power * q.worth));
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
    land_at(att, vic, mv, edge, side, Quality::FULL)
}

/// `land` for a punch that met the man as `q` says (`quality`).
pub(crate) fn land_at(att: &mut Fighter, vic: &mut Fighter, mv: Move, edge: f32, side: Side, q: Quality) -> Landed {
    let (b, k) = (side.blow(), &TUNE.knock);
    let his = side == Side::His;
    let loud = |v: (f32, f32, f32), daze: f32| (v.0 + daze * v.1).min(v.2);
    // (a man out of wind takes more of the player's punch: `winded.rs`)
    let winded = if his { super::winded::by(vic) } else { 1.0 };
    let outcome = resolve_on(att, vic, mv, edge, q, winded);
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
        Outcome::Glanced { down, daze } => {
            // (the knock of knuckles off a shoulder or the side of the head: the block's
            // sound; it counts, but nothing is held and the camera is left alone)
            l.sounds.push(("block", b.block_vol.0));
            l.say = if his { "glancing" } else { "you-glanced" };
            l.knock = k.blocked + daze * k.clean.1;
            l.clean = Some(Clean { down, shake: None });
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

#[cfg(test)]
mod tests {
    use super::super::Style;
    use super::*;

    /// The factor at the five distances of the task: the far edge, between it and the best
    /// distance, the best, toe to toe, and the best with the man off to the side.
    #[test]
    fn a_punch_is_worth_most_at_its_best_distance() {
        let far = |mv: Move| TUNE.lunge.best(mv).unwrap() + TUNE.lunge.slack;
        let at = |mv: Move, d: f32, off: f32| quality(d, off, mv, far(mv));
        let jab = TUNE.lunge.jab;
        assert_eq!(at(Move::Jab, jab, 0.0), Quality::FULL, "the best distance");
        assert_eq!(at(Move::Jab, jab + 0.04, 0.0), Quality::FULL, "just past it");
        let edge = at(Move::Jab, far(Move::Jab), 0.0);
        assert_eq!(edge.contact, Contact::Glancing, "the far edge");
        assert!((edge.worth - TUNE.glance.far).abs() < 1e-4);
        let between = at(Move::Jab, jab + 0.065, 0.0);
        assert!(between.worth > TUNE.glance.glancing && between.worth < 1.0, "{between:?}");
        let toe = at(Move::Jab, 0.62, 0.0);
        assert_eq!(toe.contact, Contact::Glancing, "toe to toe: smothered");
        assert!((toe.worth - TUNE.glance.smothered).abs() < 1e-4);
        assert_eq!(at(Move::Cross, 0.62, 0.0).contact, Contact::Glancing);
        let wide = at(Move::Jab, jab, 0.8);
        assert_eq!((wide.contact, wide.worth), (Contact::Glancing, TUNE.glance.wide), "off to the side");
        // the hook and the body shot are at their best close in, and glance only far out
        assert_eq!(at(Move::Hook, 0.62, 0.0), Quality::FULL, "a hook toe to toe");
        assert_eq!(at(Move::Body, 0.62, 0.0), Quality::FULL, "a body shot toe to toe");
        assert_eq!(at(Move::Hook, far(Move::Hook), 0.0).contact, Contact::Glancing);
        assert_eq!(quality(3.0, 1.0, Move::Shove, 1.3), Quality::FULL, "a shove");
    }

    /// A glancing blow dazes less than a clean one and shows less, with no stagger or stumble;
    /// one at full worth is the clean blow it always was.
    #[test]
    fn a_glancing_blow_does_less() {
        let open = || {
            let mut v = Fighter::hostile(Style::Brawler);
            v.block = false;
            v.slip = 0;
            v
        };
        let (mut a, mut v) = (Fighter::hostile(Style::Brawler), open());
        let clean = resolve(&mut a, &mut v, Move::Hook, 1.0);
        let (mut a2, mut w) = (Fighter::hostile(Style::Brawler), open());
        let glanced = resolve_at(&mut a2, &mut w, Move::Hook, 1.0, Quality { contact: Contact::Glancing, worth: 0.6 });
        let (Outcome::Clean { daze: dc, .. }, Outcome::Glanced { daze: dg, .. }) = (clean, glanced) else {
            panic!("{clean:?} {glanced:?}")
        };
        assert!((dg - dc * 0.6).abs() < 1e-5, "{dg} of {dc}");
        assert!(w.react_pow < v.react_pow, "it shows less: {} {}", w.react_pow, v.react_pow);
        assert_eq!((w.stagger, w.stumble), (0.0, 0.0), "no stagger, no stumble");
        let (mut a3, mut u) = (Fighter::hostile(Style::Brawler), open());
        assert_eq!(resolve_at(&mut a3, &mut u, Move::Hook, 1.0, Quality::FULL), clean, "full worth is as it was");
    }
}
