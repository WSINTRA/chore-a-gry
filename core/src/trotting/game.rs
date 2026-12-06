//! A match (H12): offered, lined up, trotted, settled. A driver waits at the start of a course
//! on the lanes (or one at the Fair Field or on The Green says he will be there); he pulls up
//! beside him to take it on (two seconds stood: driving on leaves it), the man with the cap
//! holds it up and drops it, and the first trap past the mark at a trot wins. A break that gains
//! ground (more than `OUT` metres over the top of the trot before he is pulled back) puts a man
//! out. Called off (the police, a crash, the course left, him down off the trap), both stakes go
//! back (`stake.rs`).
use super::course::{self, Course};
use super::gait::{Stride, TOP};
use super::moments::{Moments, APPROACH};
use super::panda::{self, Panda};
use super::rival::{self, Kind, Rival, Style};
use super::stake::{self, Stake};
use super::Trotting;
use crate::math::hash;
use crate::roads::dist;
use crate::sim::{Driver, Event, Fx, HKind, Held, Human, Known, Mine, Sim, TRAP_TROT};

/// Metres gained in a break that put a man out.
pub(crate) const OUT: f32 = 8.0;
/// Seconds stood beside the man that take the match on.
const TAKE: f32 = 2.0;
/// Seconds he may stand there, the match not taken on for a panda car sat by the start (held up
/// behind the traps lined across the lane, as a rule), before the men let it go for the day: else
/// the panda waits for the traps and the traps for the panda.
const HELD_UP: f32 = 30.0;
/// A match runs no longer than this, seconds.
const LONGEST: f32 = 420.0;
/// How far off the course's line he may go, metres.
const OFF_LINE: f32 = 25.0;
/// Seconds between one match (or one turned down) and the next offer.
const BETWEEN: f32 = 120.0;
/// Where a man may offer a match, besides at a course's start: (where, as the HUD says it).
const PLACES: [(&str, [f32; 2]); 2] = [("ON THE FAIR FIELD", [-290.0, 432.0]), ("ON THE GREEN", [-40.0, -40.0])];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// The man waits at the start (or is to: `Game::sent`).
    Waiting,
    /// Taken on: the cap held up.
    Lined,
    /// The cap down: trotting.
    On,
    /// Decided or called off: the man pulls up (or is waved on) and goes.
    Over,
}

impl Stage {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Stage::Waiting => "offered",
            Stage::Lined => "lined",
            Stage::On => "on",
            Stage::Over => "over",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    Won,
    Lost,
    /// He broke and gained by it.
    Out,
    /// The other man did.
    Beat,
    /// Called off, and why (the key).
    Off(&'static str),
}

impl End {
    pub(crate) fn key(self) -> &'static str {
        match self {
            End::Won => "won",
            End::Lost => "lost",
            End::Out => "out",
            End::Beat => "beat",
            End::Off(why) => why,
        }
    }

    /// Whether it was decided (a match run), and his.
    fn decided(self) -> Option<bool> {
        match self {
            End::Won | End::Beat => Some(true),
            End::Lost | End::Out => Some(false),
            End::Off(_) => None,
        }
    }
}

/// A match.
pub(crate) struct Game {
    pub(crate) course: usize,
    pub(crate) kind: Kind,
    pub(crate) style: Style,
    seed: u32,
    pub(crate) rival: Option<Rival>,
    cap: Option<Mine<Human>>,
    pub(crate) stake: Stake,
    pub(crate) stage: Stage,
    /// Seconds in the stage.
    pub(crate) t: f32,
    /// Seconds since the cap dropped.
    pub(crate) clock: f32,
    /// His metres along the course, and off its line.
    pub(crate) s: f32,
    pub(crate) lat: f32,
    /// Ground he has gained in a break.
    pub(crate) gained: f32,
    stood: f32,
    said: bool,
    /// Offered away from the course: the man waits at the start a good while.
    sent: bool,
    pub(crate) end: Option<End>,
    /// The other driver was waved on by the police.
    waved: bool,
    /// What the men do: the shake, the stake, the cap, the arm and the nod, the pay.
    pub(crate) moments: Moments,
}

impl Game {
    /// A match on a course with a man of this kind and style (by the seed), his stake to come.
    pub(crate) fn new(course: usize, kind: Kind, style: Style, seed: u32, sent: bool) -> Game {
        Game { course, kind, style, seed, rival: None, cap: None, stake: Stake::default(), stage: Stage::Waiting, t: 0.0, clock: 0.0, s: 0.0, lat: 0.0, gained: 0.0, stood: 0.0, said: false, sent, end: None, waved: false, moments: Moments::default() }
    }

    /// A match drawn from the seed: the course given, the man and his style the seed's.
    pub(crate) fn drawn(course: usize, seed: u32, sent: bool) -> Game {
        let kind = Kind::ALL[(hash(seed as i32, 7, 0x7a11) % 3) as usize];
        let style = Style::ALL[(hash(seed as i32, 8, 0x7a11) % 3) as usize];
        Game::new(course, kind, style, seed, sent)
    }

    pub(crate) fn course(&self) -> &'static Course {
        &course::all()[self.course]
    }

    /// The other man's trap brought to the start, now.
    pub(crate) fn bring_rival(&mut self, s: &mut Sim) {
        if self.rival.is_some() {
            return;
        }
        let car = rival::bring(s, self.course(), self.seed);
        let hands = rival::Hands::drawn(self.style, self.seed);
        self.rival = Some(Rival { car, bottom: rival::bottom_of(self.seed), stride: Stride::default(), hands, s: 0.0, gained: 0.0 });
    }

    /// The man with the cap and the other man's second, at the lane's edge a little ahead of the
    /// start, facing each other, waiting with the other man (`moments.rs`).
    fn bring_cap(&mut self, s: &mut Sim) {
        let (p, _) = self.course().at(9.0, -2.5);
        let cap = s.bring_person(HKind::Ped, p[0], p[1]);
        if let Some(m) = s.mine(cap) {
            m.actor = true;
        }
        self.cap = Some(cap);
        let c = self.course();
        self.moments.bring(s, c, self.cap, self.seed);
    }

    /// The man with the cap, while he is about.
    pub(crate) fn cap(&self) -> Option<Mine<Human>> {
        self.cap
    }

    /// The man with the cap and the other man's second.
    pub(crate) fn men(&self) -> [Option<Mine<Human>>; 2] {
        self.moments.men(self.cap)
    }

    /// The man and his trap, and the man with the cap, go.
    pub(crate) fn send_off(&mut self, s: &mut Sim) {
        let rc = self.rival.as_ref().map(|r| r.car);
        self.moments.send_off(s, rc);
        if let Some(r) = self.rival.take() {
            s.send_off(r.car);
        }
        if let Some(c) = self.cap.take() {
            s.send_off(c);
        }
    }
}

/// His trap, if he is up on it and driving it: where, its heading and its pace.
fn his_trap(s: &dyn Known) -> Option<(f32, f32, f32, f32)> {
    s.his_car().filter(|c| c.is_trap() && c.driver == Driver::Player).map(|c| (c.x, c.z, c.h, c.fwd()))
}

/// The match's part of the step (before the cars move): an offer made, the stage moved on, the
/// traps it holds handed to the trap's paces (his own after this, by the caller), the panda car.
pub(crate) fn step(t: &mut Trotting, s: &mut Sim, dt: f32) {
    t.cd -= dt;
    if let Some(p) = t.panda.as_mut() {
        if p.step(s, dt) {
            t.panda = None;
        }
    }
    if t.game.is_none() {
        offer(t, s);
    }
    let Some(mut g) = t.game.take() else { return };
    g.t += dt;
    match g.stage {
        Stage::Waiting => waiting(&mut g, t, s, dt),
        Stage::Lined => lined(&mut g, t, s),
        Stage::On => on(&mut g, t, s, dt),
        Stage::Over => over(&mut g, t, s),
    }
    let rc = g.rival.as_ref().map(|r| r.car);
    g.moments.step(s, g.cap, rc, dt);
    t.game = if gone(&g) { None } else { Some(g) };
}

/// Whether a match is done with: over, and its people gone (`over` sends them off).
fn gone(g: &Game) -> bool {
    g.stage == Stage::Over && g.rival.is_none() && g.cap.is_none() && g.moments.gone()
}

/// A match offered, where one may be: he is up on his own trap, in free play (`Trotting::free`),
/// nothing else on, no panda car about; on The Fair Field or The Green a man says where he will
/// wait; near a course's start, there is a man there waiting.
fn offer(t: &mut Trotting, s: &mut Sim) {
    if !t.free || t.cd > 0.0 || !crate::compare::on(crate::compare::Rule::Match) || s.wanted() > 0 || t.panda.is_some() {
        return;
    }
    let Some((x, z, _, v)) = his_trap(s) else { return };
    let seed = t.n.wrapping_mul(2654435761) ^ 0x5eed;
    let n = course::all().len();
    if n == 0 {
        return;
    }
    for (where_, at) in PLACES {
        if dist([x, z], at) < 40.0 && v.abs() < 2.5 {
            t.n += 1;
            let g = Game::drawn(t.n as usize % n, seed, true);
            let each = stake::for_tier(crate::jobs::tier(s), s.him().cash);
            s.show(Fx::Toast(format!("{} {where_} WILL MATCH YOU {}, {}: HE'LL WAIT AT THE START", g.kind.says(), g.course().says, stakes(each))));
            t.game = Some(g);
            return;
        }
    }
    for (k, c) in course::all().iter().enumerate() {
        let start = c.at(0.0, 0.0).0;
        let d = dist([x, z], start);
        if (120.0..230.0).contains(&d) && !panda::near(s, start[0], start[1]) {
            t.n += 1;
            t.game = Some(Game::drawn(k, seed, false));
            return;
        }
    }
}

/// How the stakes are said: "£20 A SIDE", or for nothing.
fn stakes(each: i64) -> String {
    if each > 0 { format!("\u{a3}{each} A SIDE") } else { "FOR THE NAME OF IT".into() }
}

fn waiting(g: &mut Game, t: &mut Trotting, s: &mut Sim, dt: f32) {
    let c = g.course();
    let start = c.at(0.0, 0.0).0;
    let me = his_trap(s);
    let d = dist([s.him().x, s.him().z], start);
    if g.rival.is_none() {
        let at = c.at(0.0, rival::OFFSIDE.min(c.room(0.0, 10.0))).0;
        if d < 230.0 && (d > 90.0 || !s.in_sight(at[0], at[1], 3.0)) && !panda::near(s, start[0], start[1]) {
            g.bring_rival(s);
        } else if !g.sent || g.t > 900.0 {
            // (a lane's man is only there while he is near; a man who said he would wait,
            // a good while)
            if d > 260.0 || g.t > 900.0 {
                lapse(g, t, s, None);
            }
        }
        return;
    }
    if d > 300.0 {
        // (gone off: the man stood there goes too, the men with him, and a lane's offer with him)
        g.send_off(s);
        if !g.sent {
            lapse(g, t, s, None);
        }
        return;
    }
    if g.cap.is_none() {
        g.bring_cap(s);
    }
    // (he comes up to them: they shake on it, and the stake goes in while he pulls up)
    if me.is_some() && d < APPROACH {
        g.moments.approach();
    }
    if let Some((_, _, _, v)) = me.filter(|_| d < 10.0) {
        if v.abs() < 1.0 {
            g.stood += dt;
            if !g.said {
                g.said = true;
                let each = stake::for_tier(crate::jobs::tier(s), s.him().cash);
                s.show(Fx::Toast(format!("{} WILL MATCH YOU {}, {}, THE MAN WITH THE CAP HOLDING IT. STAND BESIDE HIM TO TAKE IT ON", g.kind.says(), c.says, stakes(each))));
            }
            if g.stood >= TAKE && !panda::near(s, start[0], start[1]) {
                g.stake = Stake::new(stake::for_tier(crate::jobs::tier(s), s.him().cash));
                g.stage = Stage::Lined;
                g.t = 0.0;
                s.show(Fx::Toast("TAKEN ON: THE STAKES TO THE MAN WITH THE CAP".into()));
            } else if g.stood >= TAKE + HELD_UP {
                t.last = "watched";
                lapse(g, t, s, Some("NOT WITH A PANDA CAR SAT THERE WATCHING. ANOTHER DAY"));
            }
            return;
        }
    }
    g.stood = 0.0;
    if g.said && d > 40.0 {
        lapse(g, t, s, Some("ANOTHER DAY, THEN"));
    }
}

/// The offer is let go: the man goes, and none comes for a while.
fn lapse(g: &mut Game, t: &mut Trotting, s: &mut Sim, say: Option<&str>) {
    g.send_off(s);
    g.stage = Stage::Over;
    t.cd = BETWEEN;
    if let Some(m) = say {
        s.show(Fx::Toast(m.into()));
    }
}

fn lined(g: &mut Game, t: &mut Trotting, s: &mut Sim) {
    let start = g.course().at(0.0, 0.0).0;
    if dist([s.him().x, s.him().z], start) > 40.0 || his_trap(s).is_none() {
        lapse(g, t, s, Some("ANOTHER DAY, THEN"));
        return;
    }
    if let Some(r) = g.rival.as_ref() {
        rival::pull_up(s, r.car);
    }
    let (up, dropped) = g.moments.lined(g.t);
    if up {
        s.show(Fx::Toast("THE CAP'S UP. WHEN IT DROPS, GO".into()));
    }
    if !dropped {
        return;
    }
    // the cap drops: the stakes to the man who held it up, and away
    s.pay(g.stake.put_up());
    g.stage = Stage::On;
    g.t = 0.0;
    t.stride = Stride::default();
    t.pushed = 0.0;
    s.show(Fx::Toast("CAP DOWN!".into()));
    s.show(Fx::Sound { name: "snort", vol: 1.0 });
}

fn on(g: &mut Game, t: &mut Trotting, s: &mut Sim, dt: f32) {
    g.clock += dt;
    let c = g.course();
    // the other man's cob, by his hands, and his trap along the course
    let mut rival_done = None;
    if let Some(r) = g.rival.as_mut() {
        match s.car(r.car.id()).map(|k| (k.x, k.z, k.h, k.fwd(), k.broken())) {
            Some((x, z, h, v, broken)) if !broken => {
                r.s = c.along([x, z], r.s).0;
                let (push, pull) = r.hands.reins(&r.stride, c.len - r.s, dt);
                let push = push && !rival::bend_ahead(c, r.s, h);
                let (pace, trot) = r.stride.step(push, pull, v, r.bottom, dt);
                s.trap_held().by.push(Held { id: r.car.id(), pace, trot, tell: r.stride.telling() });
                rival::drive(s, r, c, pace, push, pull);
                r.gained = if r.stride.broken { r.gained + (v - TOP).max(0.0) * dt } else { 0.0 };
                if r.gained > OUT {
                    rival_done = Some(End::Beat);
                } else if r.s >= c.len && !r.stride.broken {
                    rival_done = Some(End::Lost);
                }
            }
            _ => rival_done = Some(End::Off("crash")),
        }
    } else {
        rival_done = Some(End::Off("crash"));
    }
    // him
    let Some((x, z, _, v)) = his_trap(s) else {
        return finish(g, t, s, End::Off("down"));
    };
    (g.s, g.lat) = c.along([x, z], g.s);
    g.moments.on(s, c, g.cap, [x, z]);
    g.gained = if t.stride.broken { g.gained + (v - TOP).max(0.0) * dt } else { 0.0 };
    let broken = s.his_car().is_some_and(|k| k.broken());
    let end = if t.panda.is_some() {
        // (one already behind him: the harness's `trot panda`)
        g.waved = true;
        Some(End::Off("police"))
    } else if let Some(id) = panda::spot(s, x, z, panda::SEES) {
        // a panda car comes on the match: off, and the other man waved on
        t.panda = Panda::come(s, id, g.kind.says());
        g.waved = true;
        Some(End::Off("police"))
    } else if s.wanted() > 0 {
        Some(End::Off("police"))
    } else if broken {
        Some(End::Off("crash"))
    } else if g.lat.abs() > OFF_LINE {
        Some(End::Off("course"))
    } else if g.gained > OUT {
        Some(End::Out)
    } else if g.s >= c.len && !t.stride.broken {
        Some(End::Won)
    } else if rival_done.is_some() {
        rival_done
    } else if g.clock > LONGEST {
        Some(End::Off("long"))
    } else {
        None
    };
    if let Some(e) = end {
        finish(g, t, s, e);
    }
}

/// The match decided or called off: the money, the record, the HUD.
fn finish(g: &mut Game, t: &mut Trotting, s: &mut Sim, e: End) {
    g.end = Some(e);
    g.stage = Stage::Over;
    g.t = 0.0;
    t.cd = BETWEEN;
    t.last = e.key();
    let each = g.stake.each;
    let who = g.kind.says();
    let say = match e.decided() {
        Some(won) => {
            g.moments.line(won, each > 0);
            s.pay(g.stake.settle(won));
            t.matches += 1;
            t.wins += won as u32;
            s.tell(Event::Matched { won });
            let money = if each > 0 { if won { format!(": \u{a3}{} FROM THE MAN WITH THE CAP", each * 2) } else { ": THE STAKE'S HIS".into() } } else { String::new() };
            match e {
                End::Won => format!("FIRST TO THE MARK AT A TROT{money}"),
                End::Lost => format!("{who} IS FIRST TO THE MARK{money}"),
                End::Out => format!("YOU BROKE AND GAINED BY IT: PUT OUT{money}"),
                _ => format!("{who} BROKE AND GAINED BY IT: HE'S PUT OUT{money}"),
            }
        }
        None => {
            s.pay(g.stake.hand_back());
            let back = if each > 0 { ": BOTH STAKES HANDED BACK" } else { "" };
            match e {
                End::Off("police") if t.panda.is_some() => String::new(),
                End::Off("police") => format!("THE POLICE ARE ABOUT. THE MATCH IS OFF{back}"),
                End::Off("course") => format!("YOU LEFT THE COURSE. THE MATCH IS OFF{back}"),
                End::Off("long") => format!("NOBODY'S AT THE MARK. THE MATCH IS OFF{back}"),
                _ => format!("THE MATCH IS OFF{back}"),
            }
        }
    };
    if !say.is_empty() {
        s.show(Fx::Toast(say));
    }
    if g.waved && each > 0 {
        s.show(Fx::Toast("THE MAN WITH THE CAP HANDS BOTH STAKES BACK".into()));
    }
}

fn over(g: &mut Game, _t: &mut Trotting, s: &mut Sim) {
    let c = g.course();
    if let Some(r) = g.rival.as_mut() {
        if g.waved {
            // waved on: he trots on to the mark and pulls up there
            if let Some(k) = s.car(r.car.id()) {
                r.s = c.along([k.x, k.z], r.s).0;
            }
            if r.s < c.len - 6.0 {
                let r = r.clone();
                rival::drive(s, &r, c, TRAP_TROT, false, false);
            } else {
                rival::pull_up(s, r.car);
            }
        } else {
            rival::pull_up(s, r.car);
        }
    }
    g.moments.over(s, g.cap, g.t);
    let (px, pz) = (s.him().x, s.him().z);
    let far = |p: Option<(f32, f32)>| p.map_or(true, |(x, z)| (x - px).hypot(z - pz) > 150.0);
    let rp = g.rival.as_ref().and_then(|r| s.car(r.car.id())).map(|k| (k.x, k.z));
    let cp = g.cap.and_then(|c| s.person(c.id())).map(|h| (h.x, h.z));
    // (the stakes his and waiting for him at the mark: the men wait a while longer, while he is
    // about; nobody goes in the middle of something)
    let wait = if g.moments.waiting_for_him() { 150.0 } else { 40.0 };
    if !g.moments.busy() && (g.t > wait || far(rp) && far(cp)) {
        g.send_off(s);
    }
}
