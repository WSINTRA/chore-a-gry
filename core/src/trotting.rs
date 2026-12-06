//! Trotting matches (`harness/tasks/horsemanship.md`, H11–H14): free play only, after scene 06
//! (the author's answers, 2026-12-05). In a match, and only there, his cob trots: Shift
//! lengthens the trot and can break it (`trotting/gait.rs`, the rule `trot`). A match is
//! offered by a man waiting at a course's start on the lanes, or on the Fair Field or The Green
//! (`trotting/game.rs`, the rule `match`), trotted point to point against him (`rival.rs`,
//! `course.rs`), for a stake held by the man with the cap (`stake.rs`); a panda car that comes
//! on it books him and waves the other man on (`panda.rs`).
//!
//! Its state is its own, kept with the world (`sim::Parts`: `of`, `mine`) because its system
//! runs in the step, before the cars are moved: it hands the traps it holds to a pace to the
//! trap's paces as a `sim::TrapHeld`, and the simulation never names a match.
use crate::compare::{self, Rule};
use crate::feature::{Cx, Feature, StoryView};
use crate::sim::{Driver, Fx, Held, Input, Known, Phase, Sim, Step};

pub(crate) mod course;
pub(crate) mod gait;
pub(crate) mod game;
pub(crate) mod moments;
pub(crate) mod panda;
pub(crate) mod rival;
pub(crate) mod stake;
use gait::{Bottom, Stride};
use game::{Game, Stage};
use rival::{Hands, Kind, Style};

/// Who drives his trap in a match for the harness and the tests (`trot bot`): nobody (his own
/// keys), a driver who feathers well, or one who holds it flat out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Bot {
    #[default]
    Off,
    Feather,
    Flat,
}

/// The matches' own state.
#[derive(Default)]
pub(crate) struct Trotting {
    /// The match's trot for his trap with no match on (the harness's `trot practice`).
    practice: bool,
    /// His cob's stride in a match.
    stride: Stride,
    /// Seconds Shift has been held since he last let it go.
    pushed: f32,
    /// He may be offered a match: free play after scene 06, no scene on (the shell's to say
    /// each frame), or the harness's say.
    free: bool,
    free_harness: bool,
    /// The match offered, lined up, trotted or being cleared away.
    game: Option<Game>,
    /// A panda car that came on a match, until it is done with him.
    panda: Option<panda::Panda>,
    /// Seconds until a match is offered again.
    cd: f32,
    /// Matches offered so far (each one's seed).
    n: u32,
    /// Matches decided, and won; times booked; how the last one ended.
    matches: u32,
    wins: u32,
    last: &'static str,
    /// Who drives his trap in a match (`Bot`), his hands, and his keys for the next step.
    bot: Bot,
    hands: Option<Hands>,
    keys: (bool, bool),
    /// The harness's camera on the match (`trot cam`): on whom (`Cam`), its bearing (degrees
    /// from square on, his left), metres off and height.
    cam: Option<(Cam, f32, f32, f32)>,
}

/// Who the harness's camera is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cam {
    /// The man with the cap and the second, between them.
    Men,
    /// The other man's trap, or his own: the driver on the box.
    Rival,
    Him,
}

/// To read (nothing has happened yet: none).
pub(crate) fn of(s: &dyn Known) -> &Trotting {
    static NONE: std::sync::OnceLock<Trotting> = std::sync::OnceLock::new();
    s.parts().get::<Trotting>().unwrap_or_else(|| NONE.get_or_init(Trotting::default))
}

/// To change: this file's, its commands' and the tests'.
pub(crate) fn mine(s: &mut Sim) -> &mut Trotting {
    s.parts.own()
}

/// The matches' system in the step (`app::systems::STEPS`): before the cars are moved, the
/// traps it holds to a pace.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Player, |s, inp, dt| step(s, inp, dt))];

impl Trotting {
    /// His trap goes by a match's trot now.
    fn trotting(&self) -> bool {
        self.practice || self.game.as_ref().is_some_and(|g| g.stage == Stage::On)
    }
}

/// The step's work: the match, and his cob's stride from his keys, handed to the trap.
fn step(s: &mut Sim, inp: &Input, dt: f32) {
    if s.parts().get::<Trotting>().is_none() {
        return;
    }
    s.trap_held().by.clear();
    let mut t = s.parts.lend::<Trotting>();
    if compare::on(Rule::Trot) {
        game::step(&mut t, s, dt);
        stride(&mut t, s, inp, dt);
    }
    s.parts.back(t);
}

/// His cob's stride in a match, from his keys (or the bot's), handed to his trap.
fn stride(t: &mut Trotting, s: &mut Sim, inp: &Input, dt: f32) {
    if !t.trotting() {
        return;
    }
    let Some((id, v)) = s.his_car().filter(|c| c.is_trap() && c.driver == Driver::Player).map(|c| (c.id, c.fwd())) else { return };
    let f = s.trap_feel();
    let bottom = Bottom { lasts: f.lasts, back: f.back };
    let (push, pull) = if t.bot == Bot::Off { (inp.sprint, inp.jump) } else { t.keys };
    let was = t.stride.telling();
    let (pace, trot) = t.stride.step(push, pull, v, bottom, dt);
    t.pushed = if push && !pull { t.pushed + dt } else { 0.0 };
    let tell = t.stride.telling();
    s.trap_held().by.push(Held { id, pace, trot, tell });
    if tell && !was {
        s.show(Fx::Sound { name: "snort", vol: 0.8 });
    }
    // the bot's keys for the next step
    let left = t.game.as_ref().map_or(f32::MAX, |g| g.course().len - g.s);
    t.keys = match t.bot {
        Bot::Off => (false, false),
        Bot::Flat => (!t.stride.broken, t.stride.broken),
        Bot::Feather => t.hands.get_or_insert(Hands::new(Style::Steady, 2.0, 0.0)).reins(&t.stride, left, dt),
    };
}

/// His keys while the bot drives him in a match (`sim::Keys`, `app::systems::KEYS`): steered
/// along the course's line, forward, Shift and Space as the bot's hands say; stood with the
/// reins in until the cap drops.
pub(crate) fn keys(s: &mut Sim, inp: &Input) -> Input {
    let t = of(s);
    if t.bot == Bot::Off {
        return *inp;
    }
    let Some(g) = t.game.as_ref() else { return *inp };
    let Some(c) = s.his_car().filter(|c| c.is_trap() && c.driver == Driver::Player) else { return *inp };
    if g.stage != Stage::On {
        return Input { jump: true, ..*inp };
    }
    let co = g.course();
    let v = c.fwd();
    let (aim, _) = co.at(g.s + 4.0 + v.abs() * 0.6, 0.0);
    let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    let err = wrap((aim[0] - c.x).atan2(aim[1] - c.z) - c.h);
    let bend = rival::bend_ahead(co, g.s, c.h);
    let (push, pull) = t.keys;
    // (and never into anything slower in front of him in his lane: off the reins until it is
    // clear)
    let (fx, fz) = (c.h.sin(), c.h.cos());
    let held_up = rival::someone_ahead(s, c.x, c.z, c.h, v)
        || s.cars().iter().any(|o| {
            let (rx, rz) = (o.x - c.x, o.z - c.z);
            let (ahead, lat) = (rx * fx + rz * fz, -rx * fz + rz * fx);
            o.id != c.id && ahead > 0.5 && ahead < 6.0 + v.max(0.0) * 1.2 + o.kind.spec().len * 0.5 && lat.abs() < 1.9 && o.vx * fx + o.vz * fz < v - 0.5
        });
    Input { fwd: if held_up { 0.0 } else { 1.0 }, strafe: -(err * 2.2).clamp(-1.0, 1.0), sprint: push && !bend && !held_up, jump: pull, ..*inp }
}

/// The shell's side of it.
#[derive(Default)]
pub(crate) struct Trot;

const SNAPSHOT_KEYS: &[&str] = &[
    "trot_on", "trot_long", "trot_strain", "trot_tell", "trot_broken", "trot_breaks", "trot_pushed", "match", "match_course", "match_rival", "match_style", "match_stake", "match_m", "match_rival_m", "match_len", "match_secs", "match_last", "matches", "match_wins", "match_free", "panda", "match_acts",
];

impl Feature for Trot {
    fn name(&self) -> &'static str {
        "trot"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["trot"]
    }

    /// `trot practice on|off`: his trap trots as in a match, with no match on; `trot strain
    /// <v>`: his cob's strain set; `trot match <course> [kind] [style]`: a man waiting at the
    /// course's start now; `trot free on|off`: matches offered whatever the story; `trot bot
    /// feather|flat|off`: his trap driven in a match for him; `trot rival <lasts>`: the man's
    /// cob's bottom; `trot panda`: a panda car comes on the match; `trot collect`: him on foot
    /// 2 m behind the man with the cap, to be paid what he won; `trot cam men|rival|him <deg>
    /// <dist> <height>`: the camera held on the two men, the other man's box or his own (0 square
    /// on from the left, degrees round to the right), `trot cam off`.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let s = &mut *cx.sim;
        let on = |w: &str| w != "off" && w != "0";
        match args {
            ["practice", w] => {
                let t = mine(s);
                t.practice = on(w);
                t.stride = Stride::default();
            }
            ["strain", v] => mine(s).stride.strain = v.parse().unwrap_or(0.0),
            ["match", key, rest @ ..] => {
                let Some(k) = course::find(key) else { return crate::js::error("trot match raven-gill|keld-lane [farmer|tradesman|romani] [steady|front|finisher]") };
                if let Some(mut g) = mine(s).game.take() {
                    g.send_off(s);
                }
                let t = mine(s);
                t.n += 1;
                let seed = t.n.wrapping_mul(2654435761) ^ 0x5eed;
                let mut g = Game::drawn(k, seed, true);
                if let Some(kind) = rest.first().and_then(|w| Kind::from_key(w)) {
                    g.kind = kind;
                }
                if let Some(style) = rest.get(1).and_then(|w| Style::from_key(w)) {
                    g.style = style;
                }
                g.bring_rival(s);
                let t = mine(s);
                t.game = Some(g);
                t.cd = 0.0;
            }
            ["free", w] => mine(s).free_harness = on(w),
            ["cam", "off"] => mine(s).cam = None,
            ["cam", who, deg, dist, h] => {
                let who = match *who {
                    "men" => Cam::Men,
                    "rival" => Cam::Rival,
                    _ => Cam::Him,
                };
                let n = |w: &str, d: f32| w.parse().unwrap_or(d);
                mine(s).cam = Some((who, n(deg, 0.0), n(dist, 5.0), n(h, 1.8)));
            }
            ["collect"] => {
                // (on foot by the man with the cap, behind him from the second, to be paid)
                let Some(c) = of(s).game.as_ref().and_then(|g| g.cap()).and_then(|c| s.person(c.id())).map(|h| (h.x, h.z, h.heading)) else { return crate::js::error("trot collect: no man with the cap about") };
                let (x, z) = (c.0 - c.2.sin() * 2.0, c.1 - c.2.cos() * 2.0);
                s.cued().cue(crate::sim::Cue::Him(crate::sim::HimCue::Teleport { x, z, h: c.2 }));
            }
            ["bot", w] => {
                let t = mine(s);
                t.bot = match *w {
                    "feather" => Bot::Feather,
                    "flat" => Bot::Flat,
                    _ => Bot::Off,
                };
                t.hands = None;
            }
            ["rival", v] => {
                let lasts = v.parse().unwrap_or(1.0);
                if let Some(r) = mine(s).game.as_mut().and_then(|g| g.rival.as_mut()) {
                    r.bottom = Bottom { lasts, back: lasts };
                }
            }
            ["panda"] => {
                // a panda car going about its business, coming up behind him
                let Some((x, z, h)) = s.his_car().map(|c| (c.x, c.z, c.h)) else { return };
                let (bx, bz) = (x - h.sin() * 40.0, z - h.cos() * 40.0);
                let car = s.bring_car(crate::sim::CarKind::Police, bx, bz, h, 0);
                if let Some(c) = s.mine(car) {
                    c.driver = Driver::Ai;
                    c.hb = false;
                    c.pristine = false;
                    c.officers = 2;
                }
                let kind = of(s).game.as_ref().map_or("THE OTHER MAN", |g| g.kind.says());
                if let Some(p) = panda::Panda::come(s, car.id(), kind) {
                    mine(s).panda = Some(p);
                }
            }
            _ => crate::js::error("trot practice on|off, strain <v>, match <course> [kind] [style], free on|off, bot feather|flat|off, rival <lasts>, panda, collect, cam men|rival|him <deg> <dist> <height>|off"),
        }
    }

    /// Free play after scene 06, with no scene on: matches may be offered.
    fn after_story(&mut self, cx: &mut Cx) {
        let free = cx.story().done("06-the-horse-fair") && !cx.story().active();
        let (_, s) = cx.split();
        if s.parts().get::<Trotting>().is_none() && !free {
            return;
        }
        let t = mine(s);
        t.free = free || t.free_harness;
    }

    /// The harness's camera on the match (`trot cam`).
    fn frame(&mut self, cx: &mut Cx) {
        let s = &mut *cx.sim;
        let t = of(s);
        let Some((who, deg, dist, height)) = t.cam else { return };
        let g = t.game.as_ref();
        let feet = |m: Option<crate::sim::Mine<crate::sim::Human>>| m.and_then(|m| s.person(m.id())).map(|h| (h.x, h.y, h.z));
        let car = |id: Option<u32>| id.and_then(|id| s.car(id)).map(|c| (c.x, c.y(), c.z, c.h));
        // (where the camera looks, and which way is "along": bearing 0 is square on from the left)
        let (mid, along, up) = match who {
            Cam::Men => {
                let men = g.map(|g| g.men());
                let (Some(a), Some(b)) = (feet(men.and_then(|m| m[0])), feet(men.and_then(|m| m[1]))) else { return };
                (((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, (a.2 + b.2) * 0.5), (b.0 - a.0).atan2(b.2 - a.2), 1.15)
            }
            Cam::Rival => {
                let Some(c) = car(g.and_then(|g| g.rival.as_ref()).map(|r| r.car.id())) else { return };
                ((c.0, c.1, c.2), c.3, 2.0)
            }
            // (on his trap, or on foot)
            Cam::Him => match car(s.his_car().map(|c| c.id)) {
                Some(c) => ((c.0, c.1, c.2), c.3, 2.0),
                None => {
                    let me = s.him();
                    ((me.x, me.y, me.z), me.heading, 1.2)
                }
            },
        };
        let bearing = along - std::f32::consts::FRAC_PI_2 + deg.to_radians();
        let mid = crate::math::v3(mid.0, mid.1, mid.2);
        let pos = mid + crate::math::v3(bearing.sin() * dist, height, bearing.cos() * dist);
        s.frame(crate::sim::Shot { pos, target: mid + crate::math::v3(0.0, up, 0.0), ..s.shot() });
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        let t = of(sim);
        let on = compare::on(Rule::Trot) && t.trotting();
        let g = t.game.as_ref();
        format!(
            ",\"trot_on\":{},\"trot_long\":{:.2},\"trot_strain\":{:.2},\"trot_tell\":{},\"trot_broken\":{},\"trot_breaks\":{},\"trot_pushed\":{:.1},\"match\":\"{}\",\"match_course\":\"{}\",\"match_rival\":\"{}\",\"match_style\":\"{}\",\"match_stake\":{},\"match_m\":{:.0},\"match_rival_m\":{:.0},\"match_len\":{:.0},\"match_secs\":{:.1},\"match_last\":\"{}\",\"matches\":{},\"match_wins\":{},\"match_free\":{},\"panda\":\"{}\",\"match_acts\":\"{}\"",
            on,
            t.stride.long,
            t.stride.strain,
            t.stride.telling(),
            t.stride.broken,
            t.stride.breaks,
            t.pushed,
            g.map_or("", |g| g.stage.key()),
            g.map_or("", |g| g.course().key),
            g.map_or("", |g| g.kind.key()),
            g.map_or("", |g| g.style.key()),
            g.map_or(0, |g| g.stake.each),
            g.map_or(0.0, |g| g.s),
            g.and_then(|g| g.rival.as_ref()).map_or(0.0, |r| r.s),
            g.map_or(0.0, |g| g.course().len),
            g.map_or(0.0, |g| g.clock),
            t.last,
            t.matches,
            t.wins,
            t.free,
            t.panda.as_ref().map_or("", |p| match p.stage {
                panda::Stage::Behind => "behind",
                panda::Stage::Out => "out",
                panda::Stage::Back => "booked",
            }),
            g.map_or_else(|| "-,-,-,-".to_string(), |g| g.moments.says()),
        )
    }
}

#[cfg(test)]
mod match_tests;
#[cfg(test)]
mod tests;
