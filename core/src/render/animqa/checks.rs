//! The catalogue: every animated action the game has today, each played on a fresh game
//! (`Play`) and measured as one or more checks (`View`), named `<area>.<action>[.<variant>]`.
//! What each drives and measures is listed in harness/docs/anim.md; what could not be driven
//! headless is listed there too ("Not covered").
use super::rec::{Probe, Prop, Step, Step::*, Who};
use crate::app::App;
use crate::js::*;

/// What a check measures (`measure.rs`), besides what every figure is measured by (pops, the
/// joints' pops, jerk, the body's sanity, the hands' goals, the screen, its liveliness).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
    /// on his feet: the feet on the ground, drawn against the simulation, facing, head shake
    Foot,
    /// a held pose or a gesture stood still: the feet only
    Still,
    /// getting on or off, in or out: the pops at each change (`edges`), how long it took, how
    /// long the pose takes to settle
    Board,
    /// riding or driving something with grips, a seat, foot rests: the contacts held, its
    /// wheels on the ground, its lean in turns, his sway on it, head shake
    Ride,
    /// sat in a car's seat: the hips on the seat
    Seated,
    /// a ragdoll and the get-up: as `Board`, and the soles out of the ground
    Rag,
    /// an animal (the prop): its parts' pops, its feet's slide, sink and float
    Animal,
    /// a trap and its horse driven by somebody (the figure: hands on the reins, sat on the box;
    /// the horse's hooves)
    Shafts,
}

/// A check: the frames of a play from one mark to another, measured as `kind`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    pub(crate) name: &'static str,
    pub(crate) from: &'static str,
    pub(crate) to: Option<&'static str>,
    pub(crate) kind: Kind,
    /// marks where the pose changes state (the pops in the frames about each are measured
    /// apart: `<mark>_pop_cm`)
    pub(crate) edges: &'static [&'static str],
    /// (from, to, name): a duration between two marks
    pub(crate) spans: &'static [(&'static str, &'static str, &'static str)],
    /// the pose's settling after this mark (`<name>_settle_s`), until `to`
    pub(crate) settle: Option<&'static str>,
}

const fn v(name: &'static str, from: &'static str, to: &'static str, kind: Kind) -> View {
    View { name, from, to: Some(to), kind, edges: &[], spans: &[], settle: None }
}

/// One play: the setup and the script, whom and what it watches, and the checks made of it.
pub(crate) struct Play {
    pub(crate) id: &'static str,
    pub(crate) steps: Vec<Step>,
    pub(crate) who: Who,
    pub(crate) prop: Prop,
    pub(crate) views: Vec<View>,
}

fn play(id: &'static str, steps: Vec<Step>, who: Who, prop: Prop, views: Vec<View>) -> Play {
    Play { id, steps, who, prop, views }
}

/// The sands below the Front: flat, a hundred metres clear to the north (`app/tests/feel.rs`).
fn open(mut more: Vec<Step>) -> Vec<Step> {
    let mut s = vec![Cmd("tp 205 -230 0"), Cmd("look 0 0.28"), Wait(1.5), Begin];
    s.append(&mut more);
    s.push(Mark("end"));
    s
}

/// The Green (where the browser suite stands him; the fights and gestures are played there).
fn green(mut more: Vec<Step>) -> Vec<Step> {
    let mut s = vec![Cmd("tp -40 -30 0"), Cmd("look 0 0.28"), Wait(1.5), Begin];
    s.append(&mut more);
    s.push(Mark("end"));
    s
}

fn wrap(mut first: Vec<Step>, mut more: Vec<Step>) -> Vec<Step> {
    first.push(Begin);
    first.append(&mut more);
    first.push(Mark("end"));
    first
}

const RUN: u32 = K_W;
const SPRINT: u32 = K_W | K_SHIFT;

pub(crate) fn all() -> Vec<Play> {
    use Kind::*;
    let mut p: Vec<Play> = vec![];
    // ---------------------------------------------------------------- on foot
    p.push(play("idle", open(vec![Wait(5.0)]), Who::Player, Prop::None, vec![v("foot.idle", "begin", "end", Still)]));
    for (id, keys, names) in [("run", RUN, ["foot.run.start", "foot.run", "foot.run.stop"]), ("sprint", SPRINT, ["foot.sprint.start", "foot.sprint", "foot.sprint.stop"])] {
        p.push(play(
            id,
            open(vec![Mark("go"), Down(keys), Wait(1.5), Mark("steady"), Wait(2.5), Mark("stop"), Up(keys), Wait(2.0)]),
            Who::Player,
            Prop::None,
            vec![
                View { spans: &[], settle: None, edges: &["go"], ..v(names[0], "go", "steady", Foot) },
                v(names[1], "steady", "stop", Foot),
                View { edges: &["stop"], settle: Some("stop"), ..v(names[2], "stop", "end", Foot) },
            ],
        ));
    }
    p.push(play(
        "turn-spot",
        open(vec![Mark("left"), Down(K_A), Wait(0.25), Up(K_A), Wait(1.2), Mark("about"), Down(K_D), Wait(0.25), Up(K_D), Wait(1.2), Mark("back"), Down(K_S), Wait(0.25), Up(K_S), Wait(1.4)]),
        Who::Player,
        Prop::None,
        vec![
            View { settle: Some("left"), ..v("foot.turn_spot.left90", "left", "about", Foot) },
            View { settle: Some("about"), ..v("foot.turn_spot.about180", "about", "back", Foot) },
            View { settle: Some("back"), ..v("foot.turn_spot.back90", "back", "end", Foot) },
        ],
    ));
    p.push(play(
        "turn-run",
        open(vec![Down(RUN), Wait(1.5), Mark("right"), Up(RUN), Down(K_D), Wait(1.2), Mark("about"), Up(K_D), Down(K_A), Wait(1.2), Mark("stop"), Up(K_A), Wait(1.5)]),
        Who::Player,
        Prop::None,
        vec![v("foot.run.turn.right90", "right", "about", Foot), v("foot.run.turn.about180", "about", "stop", Foot)],
    ));
    p.push(play(
        "run-circle",
        open(vec![Down(RUN), Wait(1.0), Mark("circle"), Mouse(360.0), Wait(4.0), Mark("stop"), Mouse(0.0), Up(RUN), Wait(1.0)]),
        Who::Player,
        Prop::None,
        vec![v("foot.run.circle", "circle", "stop", Foot)],
    ));
    p.push(play(
        "sprint-circle",
        open(vec![Down(SPRINT), Wait(1.0), Mark("circle"), Mouse(240.0), Wait(4.0), Mark("stop"), Mouse(0.0), Up(SPRINT), Wait(1.0)]),
        Who::Player,
        Prop::None,
        vec![v("foot.sprint.circle", "circle", "stop", Foot)],
    ));
    p.push(play(
        "strafe",
        open(vec![Mark("left"), Down(K_A), Wait(1.5), Up(K_A), Mark("right"), Down(K_D), Wait(1.5), Up(K_D), Mark("stop"), Wait(1.0)]),
        Who::Player,
        Prop::None,
        vec![v("foot.side_step", "left", "stop", Foot)],
    ));
    p.push(play(
        "jump",
        open(vec![Mark("jump"), Down(K_SPACE), Wait(0.1), Up(K_SPACE), Wait(2.2)]),
        Who::Player,
        Prop::None,
        vec![View { settle: Some("jump"), ..v("foot.jump.stand", "jump", "end", Foot) }],
    ));
    p.push(play(
        "run-jump",
        open(vec![Down(RUN), Wait(1.0), Mark("jump"), Down(K_SPACE), Wait(0.1), Up(K_SPACE), Wait(1.6), Mark("stop"), Up(RUN), Wait(1.4)]),
        Who::Player,
        Prop::None,
        vec![v("foot.jump.run", "jump", "stop", Foot)],
    ));
    p.push(play(
        "sprint-jump",
        open(vec![Down(SPRINT), Wait(1.2), Mark("jump"), Down(K_SPACE), Wait(0.1), Up(K_SPACE), Wait(1.8), Mark("stop"), Up(SPRINT), Wait(1.4)]),
        Who::Player,
        Prop::None,
        vec![v("foot.jump.sprint_rollout", "jump", "stop", Foot)],
    ));
    p.push(play(
        "crouch",
        open(vec![Mark("down"), Tap(K_SLIP), Wait(1.5), Mark("walk"), Down(K_W), Wait(3.0), Mark("halt"), Up(K_W), Wait(1.2), Mark("up"), Tap(K_SLIP), Wait(1.5)]),
        Who::Player,
        Prop::None,
        vec![
            View { settle: Some("down"), edges: &["down"], ..v("foot.crouch.down", "down", "walk", Foot) },
            v("foot.crouch.walk", "walk", "halt", Foot),
            View { settle: Some("up"), edges: &["up"], ..v("foot.crouch.up", "up", "end", Foot) },
        ],
    ));
    p.push(play(
        "crouch-run",
        open(vec![Tap(K_SLIP), Wait(1.3), Mark("go"), Down(SPRINT), Wait(1.6), Mark("stop"), Up(SPRINT), Wait(1.2)]),
        Who::Player,
        Prop::None,
        vec![View { edges: &["go"], ..v("foot.crouch.run_off", "go", "stop", Foot) }],
    ));
    p.push(play("roll", open(vec![Mark("roll"), Tap(K_ROLL_F), Wait(1.8)]), Who::Player, Prop::None, vec![View { settle: Some("roll"), ..v("foot.roll.stand", "roll", "end", Foot) }]));
    p.push(play(
        "run-roll",
        open(vec![Down(RUN), Wait(0.9), Mark("roll"), Tap(K_ROLL_F), Wait(1.4), Up(RUN), Mark("stop"), Wait(1.2)]),
        Who::Player,
        Prop::None,
        vec![v("foot.roll.run", "roll", "stop", Foot)],
    ));
    p.push(play(
        "roll-side",
        open(vec![Mark("left"), Down(K_A), Tap(K_ROLL_L), Wait(1.3), Up(K_A), Wait(0.6), Mark("right"), Down(K_D), Tap(K_ROLL_R), Wait(1.3), Up(K_D), Wait(0.6)]),
        Who::Player,
        Prop::None,
        vec![v("foot.roll.left", "left", "right", Foot), v("foot.roll.right", "right", "end", Foot)],
    ));
    p.push(play(
        "slope",
        wrap(vec![Cmd("tp -40 -30 0"), Wait(0.3), Cmd("goto slope 2.5"), Cmd("look 0 0.28"), Wait(1.0)], vec![Mark("go"), Down(RUN), Wait(2.6), Mark("stop"), Up(RUN), Wait(1.2)]),
        Who::Player,
        Prop::None,
        vec![v("foot.slope.run_down", "go", "stop", Foot)],
    ));
    p.push(play(
        "steps",
        wrap(vec![Cmd("street staithe steps"), Wait(1.5)], vec![Mark("go"), Down(RUN), Wait(3.0), Mark("stop"), Up(RUN), Wait(1.0)]),
        Who::Player,
        Prop::None,
        vec![v("foot.steps.staithe", "go", "stop", Foot)],
    ));
    p.push(play(
        "mantle-wall",
        wrap(vec![Cmd("tp -72.7 16 0"), Cmd("goto wall 0.95 3.4"), Wait(0.8)], vec![Mark("go"), Down(K_W), Until("ahead", "<", "1.0", 12.0), Mark("jump"), Down(K_SPACE), Until("on", "==", "built", 6.0), Mark("up"), Up(K_W | K_SPACE), Wait(1.0)]),
        Who::Player,
        Prop::None,
        vec![View { edges: &["jump", "up"], spans: &[("jump", "up", "mantle")], settle: Some("up"), ..v("foot.mantle.wall", "jump", "end", Foot) }],
    ));
    p.push(play(
        "mantle-car",
        wrap(vec![Cmd("tp -66 -34 1.571"), Cmd("goto open 8"), Cmd("spawn hatch"), Wait(0.8)], vec![Mark("go"), Down(K_W), Until("ahead", "<", "1.0", 12.0), Mark("jump"), Down(K_SPACE), Until("on", "==", "vehicle", 6.0), Mark("up"), Up(K_W | K_SPACE), Wait(1.0)]),
        Who::Player,
        Prop::None,
        vec![View { edges: &["jump", "up"], spans: &[("jump", "up", "mantle")], settle: Some("up"), ..v("foot.mantle.car_roof", "jump", "end", Foot) }],
    ));
    p.push(play(
        "swim",
        wrap(vec![Cmd("stealth captive"), Cmd("stealth unlock"), Cmd("stealth at 0.6 33 0"), Wait(0.5)], vec![Mark("go"), Down(K_W), Until("swim", "==", "true", 4.0), Mark("in"), Wait(3.0), Mark("stop"), Up(K_W), Wait(1.0)]),
        Who::Player,
        Prop::None,
        vec![View { edges: &["in"], ..v("foot.swim.in_and_along", "go", "stop", Still) }],
    ));
    p.push(play(
        "ladder",
        wrap(vec![Cmd("stealth captive"), Cmd("stealth unlock"), Cmd("stealth at 0.25 38.6 3.142"), Until("swim", "==", "true", 4.0)], vec![Mark("go"), Down(K_W), Until("swim", "==", "false", 4.0), Mark("out"), Wait(1.0), Up(K_W), Wait(0.8)]),
        Who::Player,
        Prop::None,
        vec![View { edges: &["out"], spans: &[("go", "out", "climb")], ..v("foot.ladder.out_of_water", "go", "end", Still) }],
    ));
    p.push(play(
        "sit",
        green(vec![Mark("sit"), Cmd("act player pose sit"), Wait(2.2), Mark("stand"), Cmd("act player pose stand"), Wait(2.0), Cmd("act off")]),
        Who::Player,
        Prop::None,
        vec![View { settle: Some("sit"), ..v("foot.sit.down", "sit", "stand", Still) }, View { settle: Some("stand"), ..v("foot.sit.up", "stand", "end", Still) }],
    ));
    // the bale in his arms (as the cob's hay and the story's lift leave him), walked with
    p.push(play("carry", open(vec![Rig(|a| a.sim.rig().him.carry = true), Wait(0.8), Mark("go"), Down(K_W), Wait(3.0), Mark("stop"), Up(K_W), Wait(1.2)]), Who::Player, Prop::None, vec![v("foot.carry_bale.walk", "go", "stop", Foot), View { settle: Some("stop"), ..v("foot.carry_bale.stop", "stop", "end", Foot) }]));
    // ---------------------------------------------------------------- gestures and actions
    for g in crate::gesture::GESTURES.iter().skip(1).filter(|g| !matches!(**g, "bed" | "rise")) {
        let name: &'static str = Box::leak(format!("act.{g}").into_boxed_str());
        let cmd: &'static str = Box::leak(format!("act player gesture {g}").into_boxed_str());
        let long = matches!(*g, "examine" | "peer" | "kindle" | "lift" | "setdown");
        p.push(play(
            name,
            green(vec![Mark("on"), Cmd(cmd), Wait(if long { 6.5 } else { 3.0 }), Mark("off"), Cmd("act player gesture none"), Wait(1.5), Cmd("act off")]),
            Who::Player,
            Prop::None,
            vec![View { edges: &["on", "off"], settle: Some("off"), ..v(name, "on", "end", Still) }],
        ));
    }
    p.push(play(
        "talk",
        green(vec![Mark("say"), Cmd("act player look cam"), Cmd("act player say \"Now then, how's it gannin? Champion.\" 3"), Cmd("act player gesture explain"), Wait(3.5), Cmd("act player gesture none"), Cmd("act off"), Wait(1.0)]),
        Who::Player,
        Prop::None,
        vec![v("talk.say_explain", "say", "end", Still)],
    ));
    // ---------------------------------------------------------------- the fight
    p.push(play(
        "spar",
        green(vec![
            Cmd("box spar brawler 1"),
            Wait(0.3),
            Mark("guard"),
            Cmd("box lock"),
            Cmd("box foe near 12 1.2"),
            Wait(1.2),
            Mark("jab"),
            Down(K_FIRE),
            Wait(0.1),
            Up(K_FIRE),
            Wait(0.9),
            Mark("cross"),
            Down(K_ALT),
            Wait(0.1),
            Up(K_ALT),
            Wait(1.0),
            Mark("hook"),
            Down(K_SHIFT | K_FIRE),
            Wait(0.1),
            Up(K_SHIFT | K_FIRE),
            Wait(1.0),
            Mark("body"),
            Down(K_SHIFT | K_ALT),
            Wait(0.1),
            Up(K_SHIFT | K_ALT),
            Wait(1.0),
            Mark("shove"),
            Tap(K_SHOVE),
            Wait(1.0),
            Mark("slip"),
            Tap(K_SLIP),
            Wait(0.9),
            Mark("block"),
            Down(K_SPACE),
            Wait(1.0),
            Up(K_SPACE),
            Wait(0.3),
            Cmd("box foe near 3"),
            Mark("stand_down"),
            Tap(K_LOCK),
            Wait(1.6),
        ]),
        Who::Player,
        Prop::None,
        vec![
            View { settle: Some("guard"), ..v("fight.guard_up", "guard", "jab", Foot) },
            View { edges: &["jab"], ..v("fight.punch.jab", "jab", "cross", Foot) },
            View { edges: &["cross"], ..v("fight.punch.cross", "cross", "hook", Foot) },
            View { edges: &["hook"], ..v("fight.punch.hook", "hook", "body", Foot) },
            View { edges: &["body"], ..v("fight.punch.body", "body", "shove", Foot) },
            View { edges: &["shove"], ..v("fight.shove", "shove", "slip", Foot) },
            View { edges: &["slip"], ..v("fight.slip", "slip", "block", Foot) },
            v("fight.block", "block", "stand_down", Foot),
            View { settle: Some("stand_down"), ..v("fight.stand_down", "stand_down", "end", Foot) },
        ],
    ));
    let taken = || -> Vec<Step> {
        let mut s = vec![Cmd("box spar boxer 1"), Wait(0.3), Cmd("box lock"), Cmd("box foe near 3 1.0"), Wait(1.0)];
        for (mark, cmd) in [("jab", "box foe throw jab"), ("cross", "box foe throw cross"), ("hook", "box foe throw hook"), ("body", "box foe throw body")] {
            s.extend([Cmd("box daze 0"), Cmd("box wind 1"), Cmd("box foe daze 0"), Cmd("box foe wind 1"), Cmd("box foe near 3 1.0"), Wait(0.4), Mark(mark), Cmd(cmd), Wait(1.3)]);
        }
        s
    };
    p.push(play(
        "taken",
        green(taken()),
        Who::Player,
        Prop::None,
        vec![
            View { edges: &["jab"], ..v("fight.hit_by.jab", "jab", "cross", Foot) },
            View { edges: &["cross"], ..v("fight.hit_by.cross", "cross", "hook", Foot) },
            View { edges: &["hook"], ..v("fight.hit_by.hook", "hook", "body", Foot) },
            View { edges: &["body"], ..v("fight.hit_by.body", "body", "end", Foot) },
        ],
    ));
    p.push(play(
        "taken-npc",
        green(taken()),
        Who::Foe,
        Prop::None,
        vec![
            View { edges: &["jab"], ..v("fight.npc.throws.jab", "jab", "cross", Foot) },
            View { edges: &["cross"], ..v("fight.npc.throws.cross", "cross", "hook", Foot) },
            View { edges: &["hook"], ..v("fight.npc.throws.hook", "hook", "body", Foot) },
            View { edges: &["body"], ..v("fight.npc.throws.body", "body", "end", Foot) },
        ],
    ));
    p.push(play(
        "footwork",
        green(vec![
            Cmd("box spar brawler 1"),
            Wait(0.3),
            Cmd("box lock"),
            Cmd("box foe near 40 1.6"),
            Wait(1.0),
            Mark("in"),
            Down(K_W),
            Wait(0.3),
            Up(K_W),
            Wait(0.4),
            Down(K_S),
            Wait(0.3),
            Up(K_S),
            Wait(0.5),
            Mark("round"),
            Down(K_A),
            Wait(4.0),
            Up(K_A),
            Wait(0.5),
            Mark("guard"),
            Down(K_SPACE),
            Wait(0.3),
            Down(K_D),
            Wait(5.0),
            Up(K_D | K_SPACE),
            Wait(0.5),
        ]),
        Who::Player,
        Prop::None,
        vec![v("fight.footwork.in_out", "in", "round", Foot), v("fight.footwork.circle", "round", "guard", Foot), v("fight.footwork.circle_guarded", "guard", "end", Foot)],
    ));
    // a crowd of police on foot (the rule `arms`: truncheons at two stars), on The Green: he
    // fights them by himself (`box auto`); measured him, then an officer, then close in on one.
    // Put down he is not nicked (`dev nonick`): the arrest would end the run mid-play and leave
    // him at the world's origin for the rest of the window, measured as a hand and heel fault
    let police = |n: usize, more: Vec<Step>| -> Vec<Step> {
        let mut s = vec![Cmd("tp -30 -45 0"), Cmd("look 0 0.28"), Wait(1.0), Cmd("dev noheat 0"), Cmd("dev nonick 1"), Cmd("heat 2 300")];
        s.extend(std::iter::repeat_n(Cmd("ped cop"), n));
        s.push(Wait(0.6));
        wrap(s, more)
    };
    p.push(play("police-crowd", police(4, vec![Cmd("box auto on"), Mark("brawl"), Wait(16.0)]), Who::Player, Prop::None, vec![v("fight.police.crowd", "brawl", "end", Foot)]));
    p.push(play("police-officer", police(1, vec![Cmd("box auto on"), Mark("brawl"), Wait(12.0)]), Who::Foe, Prop::None, vec![v("fight.police.officer", "brawl", "end", Foot)]));
    p.push(play(
        "police-close",
        police(1, vec![Cmd("box lock"), Cmd("box foe near 6 0.72"), Wait(0.6), Mark("shove"), Tap(K_SHOVE), Wait(1.2), Cmd("box foe near 6 0.72"), Wait(0.5), Mark("body"), Down(K_SHIFT | K_ALT), Wait(0.1), Up(K_SHIFT | K_ALT), Wait(1.2)]),
        Who::Player,
        Prop::None,
        vec![View { edges: &["shove"], ..v("fight.police.shove_close", "shove", "body", Foot) }, View { edges: &["body"], ..v("fight.police.body_close", "body", "end", Foot) }],
    ));
    p.push(play(
        "police-down",
        police(1, vec![Cmd("box lock"), Cmd("box foe near 6"), Wait(0.8), Mark("ko"), Cmd("box ko back"), Wait(1.5)]),
        Who::Foe,
        Prop::None,
        vec![View { edges: &["ko"], ..v("fight.police.officer_down", "ko", "end", Rag) }],
    ));
    p.push(play(
        "knockdown",
        green(vec![Mark("knock"), Cmd("knock 3 0 2"), UntilP(Probe::Ragdoll, 2.0), Mark("down"), UntilP(Probe::Afoot, 12.0), Mark("up"), Wait(2.5)]),
        Who::Player,
        Prop::None,
        vec![
            View { edges: &["knock"], ..v("fight.knocked_down", "knock", "up", Rag) },
            View { edges: &["up"], spans: &[("knock", "up", "floored")], settle: Some("up"), ..v("fight.get_up", "up", "end", Rag) },
        ],
    ));
    p.push(play(
        "npc-knockdown",
        wrap(vec![Cmd("tp -40 -30 0"), Cmd("look 0 0.28"), Wait(1.0), Cmd("box spar brawler 1"), Wait(0.3), Cmd("box lock"), Cmd("box foe near 6"), Wait(0.8)], vec![Mark("ko"), Cmd("box ko back"), Wait(0.6), Mark("rise"), Cmd("box foe up 1.5"), Wait(3.4)]),
        Who::Foe,
        Prop::None,
        vec![View { edges: &["ko"], ..v("fight.npc.knocked_down", "ko", "rise", Rag) }, View { settle: Some("rise"), ..v("fight.npc.get_up", "rise", "end", Rag) }],
    ));
    // the police's truncheons (the rule `arms`, `truncheons.rs`): an officer put down in front
    // of him at three stars, his truncheon drawn, squaring up and swinging it; and one who has
    // to run after him first, then comes up to him
    let heat = || vec![Cmd("tp -40 -30 0"), Cmd("look 0 0.28"), Wait(1.0), Cmd("dev noheat 0"), Cmd("heat 3 120"), Wait(0.3), Cmd("ped cop"), Wait(0.1)];
    p.push(play(
        "truncheon",
        wrap(heat(), vec![Mark("drawn"), Until("cops_squared", ">=", "1", 6.0), Mark("squared"), Wait(6.0)]),
        Who::LastPed,
        Prop::None,
        vec![v("police.truncheon.squared", "squared", "end", Foot), v("police.truncheon.drawn", "drawn", "end", Foot)],
    ));
    p.push(play(
        "truncheon-chase",
        wrap(heat(), vec![Mark("run"), Cmd("tp -40 -30 3.1416"), Down(RUN), Wait(3.0), Up(RUN), Mark("arrive"), Wait(4.0)]),
        Who::LastPed,
        Prop::None,
        vec![v("police.truncheon.chase", "run", "arrive", Foot), v("police.truncheon.arrive", "arrive", "end", Foot)],
    ));
    p.push(play(
        "gun",
        green(vec![Cmd("box gun 1"), Wait(0.4), Mark("draw"), Cmd("weapon 0"), Wait(1.3), Mark("aim"), Down(K_FIRE), Wait(0.5), Up(K_FIRE), Wait(2.2), Mark("holster"), Tap(K_HOLSTER), Wait(1.4)]),
        Who::Player,
        Prop::None,
        vec![
            View { settle: Some("draw"), ..v("gun.draw", "draw", "aim", Still) },
            View { edges: &["aim"], ..v("gun.aim_fire", "aim", "holster", Still) },
            View { settle: Some("holster"), ..v("gun.holster", "holster", "end", Still) },
        ],
    ));
    p.push(play(
        "gun-strafe",
        green(vec![Cmd("box gun 1"), Cmd("weapon 0"), Wait(1.2), Down(K_FIRE), Wait(0.4), Mark("go"), Down(K_A), Wait(2.0), Mark("stop"), Up(K_A | K_FIRE), Wait(1.2)]),
        Who::Player,
        Prop::None,
        vec![v("gun.strafe", "go", "stop", Foot)],
    ));
    // ---------------------------------------------------------------- cars
    for (kind, name_in, name_out, name_sat) in [
        ("hatch", "car.hatch.get_in", "car.hatch.get_out", "car.hatch.sat"),
        ("sedan", "car.sedan.get_in", "car.sedan.get_out", "car.sedan.sat"),
        ("van", "car.van.get_in", "car.van.get_out", "car.van.sat"),
        ("sports", "car.sports.get_in", "car.sports.get_out", "car.sports.sat"),
        ("mini", "car.mini.get_in", "car.mini.get_out", "car.mini.sat"),
        ("jeep", "car.jeep.get_in", "car.jeep.get_out", "car.jeep.sat"),
        ("pickup", "car.pickup.get_in", "car.pickup.get_out", "car.pickup.sat"),
        ("police", "car.police.get_in", "car.police.get_out", "car.police.sat"),
        ("horsebox", "car.horsebox.get_in", "car.horsebox.get_out", "car.horsebox.sat"),
        ("bus", "car.bus.get_in", "car.bus.get_out", "car.bus.sat"),
    ] {
        // (`spawn bus` sends a bus along its route to the stop nearest him, out of sight, and
        // this measured him getting into whatever car stood nearest: the bus is parked in front
        // of him as `spawn` puts the others. 9 m long, it is out of F's reach from before its
        // front, so he stands off its nearside, the side of its one door)
        let (spawn, round) = if kind == "bus" { (Rig(park_a_bus), "goto round 6") } else { (Cmd(Box::leak(format!("spawn {kind}").into_boxed_str())), "goto round 0") };
        p.push(play(
            Box::leak(format!("car-{kind}").into_boxed_str()),
            wrap(
                vec![Cmd("time 12"), Cmd("goto open 16"), Wait(0.5), spawn, Wait(0.5), Cmd(round), Wait(1.0)],
                vec![Mark("in"), Tap(K_USE), UntilP(Probe::Seated, 8.0), Mark("seated"), Wait(1.5), Mark("out"), Tap(K_USE), UntilP(Probe::Afoot, 8.0), Mark("afoot"), Wait(1.5)],
            ),
            Who::Player,
            Prop::Car,
            vec![
                View { edges: &["in", "seated"], spans: &[("in", "seated", "get_in")], settle: Some("seated"), ..v(name_in, "in", "out", Board) },
                v(name_sat, "seated", "out", Seated),
                View { edges: &["out", "afoot"], spans: &[("out", "afoot", "get_out")], settle: Some("afoot"), ..v(name_out, "out", "end", Board) },
            ],
        ));
    }
    p.push(play(
        "carjack",
        wrap(vec![Cmd("time 12"), Cmd("goto open 16"), Wait(0.5), Cmd("spawn sedan"), Wait(0.5), Cmd("goto round 0"), Wait(1.0), Rig(put_a_driver_in)], vec![Mark("in"), Tap(K_USE), UntilP(Probe::Seated, 8.0), Mark("seated"), Wait(1.0)]),
        Who::Player,
        Prop::Car,
        vec![View { edges: &["in", "seated"], spans: &[("in", "seated", "get_in")], ..v("car.carjack.get_in", "in", "end", Board) }],
    ));
    // (pulling away down the street from where the nearest car stood; the turn and the brake a
    // play of their own on open ground, a hatch put down on the flat field west of Cold Keld,
    // heading east with nothing solid within some 70 m of its way. After this pull away, flat
    // out for 3 s to some 45 m/s, the turn ran into the walls at the street's end: the car
    // stopped dead in a frame and thrown back, measured as his steering)
    p.push(play(
        "drive",
        wrap(vec![Cmd("tp -71.6 16 0"), Wait(0.5), Cmd("mount"), Wait(1.0)], vec![Mark("go"), Down(K_W), Wait(3.0), Mark("left")]),
        Who::Player,
        Prop::Car,
        vec![v("car.drive.pull_away", "go", "left", Seated)],
    ));
    p.push(play(
        "drive-turn",
        wrap(
            vec![Cmd("tp -787 970.3 0.3708"), Wait(0.5), Cmd("spawn hatch"), Wait(0.5), Cmd("mount"), Wait(1.0)],
            vec![Down(K_W), Wait(3.0), Mark("left"), Down(K_A), Wait(1.5), Up(K_A), Mark("right"), Down(K_D), Wait(1.5), Up(K_D), Mark("brake"), Up(K_W), Down(K_S), Wait(1.5), Up(K_S), Wait(1.0)],
        ),
        Who::Player,
        Prop::Car,
        vec![v("car.drive.steer", "left", "brake", Seated), v("car.drive.brake", "brake", "end", Seated)],
    ));
    // ---------------------------------------------------------------- the scrambler
    for (side, at, on, off) in [("front", "moto at 0.1 2.9", "moto.mount.front", "moto.dismount.after_front"), ("left", "moto at -1.4 0.2", "moto.mount.left", "moto.dismount.after_left"), ("right", "moto at 1.4 -0.1", "moto.mount.right", "moto.dismount.after_right")] {
        p.push(play(
            Box::leak(format!("moto-{side}").into_boxed_str()),
            wrap(vec![Cmd("time 7.5"), Cmd("moto put -695 -40 0 1"), Cmd(at), Wait(1.0)], vec![Mark("on"), Tap(K_USE), UntilP(Probe::Seated, 5.0), Mark("astride"), Wait(1.0), Mark("off"), Tap(K_USE), UntilP(Probe::Afoot, 5.0), Mark("afoot"), Wait(1.5)]),
            Who::Player,
            Prop::Moto,
            vec![
                View { edges: &["on", "astride"], spans: &[("on", "astride", "mount")], settle: Some("astride"), ..v(on, "on", "off", Board) },
                View { edges: &["off", "afoot"], spans: &[("off", "afoot", "dismount")], settle: Some("afoot"), ..v(off, "off", "end", Board) },
            ],
        ));
    }
    // (the right turn a play of its own from the same start: after the left turn a right one
    // took him off the open ground into a wall, a knock that throws him off. Flat out for 4 s
    // he is at 90 km/h and some 80 m on, and stops some 140 m on and 30 m to the side, so the
    // ride starts on the open moor of Ashby Fields, heading west: nothing solid within 14 m of
    // either turn's way. It started in the back gardens of Carr Lane Estate, through whose
    // fences it rode to the rec until they were made solid, and then hit the first)
    let ride = |turn: u32| {
        vec![Cmd("time 7.5"), Cmd("tp -1310 1300 -1.5708"), Cmd("deserted"), Cmd("moto ride 0"), Wait(1.0), Begin, Mark("go"), Down(K_W), Wait(2.5), Mark("cruise"), Wait(1.5), Mark("turn"), Down(turn), Wait(1.2), Up(turn), Wait(0.6), Mark("brake"), Up(K_W), Down(K_S), Wait(2.0), Up(K_S), Mark("stopped"), Wait(1.5), Mark("end")]
    };
    p.push(play(
        "moto-ride",
        ride(K_A),
        Who::Player,
        Prop::Moto,
        vec![
            v("moto.pull_away", "go", "cruise", Ride),
            v("moto.cruise", "cruise", "turn", Ride),
            v("moto.turn.left", "turn", "brake", Ride),
            v("moto.brake", "brake", "stopped", Ride),
            View { settle: Some("stopped"), ..v("moto.stop.foot_down", "stopped", "end", Ride) },
        ],
    ));
    p.push(play("moto-ride-right", ride(K_D), Who::Player, Prop::Moto, vec![v("moto.turn.right", "turn", "brake", Ride)]));
    p.push(play(
        "moto-weave",
        wrap(vec![Cmd("time 7.5"), Cmd("tp -672 25 3.1416"), Cmd("deserted"), Cmd("moto ride 0"), Wait(1.0)], vec![Down(K_W), Wait(2.5), Mark("weave"), Down(K_A), Wait(0.6), Up(K_A), Down(K_D), Wait(0.6), Up(K_D), Down(K_A), Wait(0.6), Up(K_A), Down(K_D), Wait(0.6), Up(K_D), Mark("done"), Up(K_W), Wait(1.0)]),
        Who::Player,
        Prop::Moto,
        vec![v("moto.weave", "weave", "done", Ride)],
    ));
    p.push(play(
        "moto-skid",
        wrap(vec![Cmd("time 7.5"), Cmd("tp -672 25 3.1416"), Cmd("deserted"), Cmd("moto ride 0"), Wait(1.0)], vec![Down(K_W), Wait(3.0), Mark("skid"), Up(K_W), Down(K_SPACE), Wait(1.8), Up(K_SPACE), Mark("done"), Wait(1.0)]),
        Who::Player,
        Prop::Moto,
        vec![v("moto.rear_brake_skid", "skid", "end", Ride)],
    ));
    p.push(play(
        "moto-wheelie",
        wrap(vec![Cmd("time 7.5"), Cmd("tp -672 25 3.1416"), Cmd("deserted"), Cmd("moto ride 0"), Wait(1.0)], vec![Down(K_W), Wait(1.0), Mark("up"), Down(K_SHIFT), Wait(2.0), Mark("down"), Up(K_SHIFT), Wait(1.5), Up(K_W), Wait(0.5)]),
        Who::Player,
        Prop::Moto,
        vec![v("moto.wheelie", "up", "end", Ride)],
    ));
    p.push(play(
        "moto-hop",
        wrap(vec![Cmd("time 7.5"), Cmd("tp -672 25 3.1416"), Cmd("deserted"), Cmd("moto ride 0"), Wait(1.0)], vec![Down(K_W), Wait(0.6), Up(K_W), Wait(0.3), Mark("hop"), Tap(K_USE), UntilP(Probe::Afoot, 4.0), Mark("afoot"), Wait(1.5)]),
        Who::Player,
        Prop::Moto,
        vec![View { edges: &["hop", "afoot"], spans: &[("hop", "afoot", "hop_off")], settle: Some("afoot"), ..v("moto.hop_off", "hop", "end", Board) }],
    ));
    p.push(play(
        "moto-lads",
        wrap(vec![Cmd("time 12"), Cmd("moto rec 0 150"), Wait(2.0), Cmd("moto rec 0 45"), Wait(3.0)], vec![Mark("go"), Wait(6.0)]),
        Who::MotoRider,
        Prop::Moto,
        vec![v("moto.npc.lad_riding", "go", "end", Ride)],
    ));
    // ---------------------------------------------------------------- the mobility scooter
    p.push(play(
        "scooter-ride",
        wrap(
            vec![Cmd("tp 160 -1010 0"), Cmd("goto open 20"), Cmd("look 0 0.28"), Wait(0.5), Cmd("scooter ride"), Wait(1.0)],
            vec![
                Mark("go"),
                Down(K_W),
                Wait(2.5),
                Mark("cruise"),
                Wait(2.0),
                Mark("left"),
                Down(K_A),
                Wait(2.0),
                Up(K_A),
                Wait(0.5),
                Mark("right"),
                Down(K_D),
                Wait(2.0),
                Up(K_D),
                Wait(0.5),
                Mark("stop"),
                Up(K_W),
                Wait(2.0),
                Mark("still"),
                Wait(2.0),
            ],
        ),
        Who::Player,
        Prop::Scooter,
        vec![
            v("scooter.pull_away", "go", "cruise", Ride),
            v("scooter.cruise", "cruise", "left", Ride),
            v("scooter.turn.left", "left", "right", Ride),
            v("scooter.turn.right", "right", "stop", Ride),
            View { settle: Some("stop"), ..v("scooter.hard_stop", "stop", "still", Ride) },
            v("scooter.sat_still", "still", "end", Ride),
        ],
    ));
    p.push(play(
        "scooter-mount",
        wrap(vec![Cmd("tp 160 -1010 0"), Cmd("goto open 20"), Wait(0.5), Cmd("scooter park 2.5 0 90"), Wait(1.0)], vec![Mark("on"), Tap(K_USE), UntilP(Probe::Seated, 8.0), Mark("seated"), Wait(1.0), Mark("off"), Tap(K_USE), UntilP(Probe::Afoot, 8.0), Mark("afoot"), Wait(1.5)]),
        Who::Player,
        Prop::Scooter,
        vec![
            View { edges: &["on", "seated"], spans: &[("on", "seated", "get_on")], settle: Some("seated"), ..v("scooter.get_on", "on", "off", Board) },
            View { edges: &["off", "afoot"], spans: &[("off", "afoot", "get_off")], settle: Some("afoot"), ..v("scooter.get_off", "off", "end", Board) },
        ],
    ));
    p.push(play(
        "scooter-npc",
        wrap(vec![Cmd("tp -744.9 -560.0 1.572"), Cmd("look 1.572"), Cmd("scooter rider 16 0 180 8"), Wait(0.5)], vec![Mark("go"), Wait(5.0)]),
        Who::ScooterRider,
        Prop::Scooter,
        vec![v("scooter.npc.rider", "go", "end", Ride)],
    ));
    // ---------------------------------------------------------------- the farm's machines
    for (what, name_on, name_off, name_ride) in [("tractor", "farm.tractor.get_on", "farm.tractor.get_off", "farm.tractor.drive"), ("quad", "farm.quad.get_on", "farm.quad.get_off", "farm.quad.ride")] {
        let by: &'static str = Box::leak(format!("farm by {what}").into_boxed_str());
        p.push(play(
            Box::leak(format!("farm-{what}").into_boxed_str()),
            wrap(
                vec![Cmd("place high rigg farm"), Wait(1.0), Cmd(by), Wait(1.0)],
                vec![Mark("on"), Tap(K_USE), UntilP(Probe::Seated, 8.0), Mark("seated"), Wait(1.0), Mark("go"), Down(K_W), Wait(2.0), Down(K_A), Wait(1.0), Up(K_A | K_W), Wait(1.5), Mark("off"), Tap(K_USE), UntilP(Probe::Afoot, 8.0), Mark("afoot"), Wait(1.5)],
            ),
            Who::Player,
            Prop::Car,
            vec![
                View { edges: &["on", "seated"], spans: &[("on", "seated", "get_on")], ..v(name_on, "on", "go", Board) },
                v(name_ride, "go", "off", Ride),
                View { edges: &["off", "afoot"], spans: &[("off", "afoot", "get_off")], settle: Some("afoot"), ..v(name_off, "off", "end", Board) },
            ],
        ));
    }
    // ---------------------------------------------------------------- horse and trap
    p.push(play(
        "trap-board",
        wrap(vec![Cmd("tp -40 -30 0"), Cmd("spawn trap"), Wait(0.5), Cmd("tp -40 -26.5 0"), Wait(1.0)], vec![Mark("up"), Tap(K_USE), UntilP(Probe::Seated, 10.0), Mark("seated"), Wait(1.2), Mark("down"), Tap(K_USE), UntilP(Probe::Afoot, 10.0), Mark("afoot"), Wait(1.5)]),
        Who::Player,
        Prop::Trap,
        vec![
            View { edges: &["up", "seated"], spans: &[("up", "seated", "get_up")], settle: Some("seated"), ..v("trap.get_up", "up", "down", Board) },
            View { edges: &["down", "afoot"], spans: &[("down", "afoot", "get_down")], settle: Some("afoot"), ..v("trap.get_down", "down", "end", Board) },
        ],
    ));
    p.push(play(
        "trap-drive",
        wrap(
            vec![Cmd("tp -1310 -548 1.57"), Cmd("spawn trap 2"), Wait(0.5), Cmd("mount"), Wait(1.5)],
            vec![
                Mark("walk"),
                Down(K_W),
                Wait(3.0),
                Mark("trot"),
                Wait(4.0),
                Mark("push"),
                Down(K_SHIFT),
                Wait(3.0),
                Up(K_SHIFT),
                Mark("turn"),
                Down(K_A),
                Wait(2.0),
                Up(K_A),
                Mark("pull"),
                Up(K_W),
                Down(K_SPACE),
                Wait(3.0),
                Up(K_SPACE),
                Mark("stood"),
                Wait(1.5),
            ],
        ),
        Who::Player,
        Prop::Trap,
        vec![
            v("trap.drive.move_off", "walk", "trot", Shafts),
            v("trap.drive.trot", "trot", "push", Shafts),
            v("trap.drive.push", "push", "turn", Shafts),
            v("trap.drive.turn", "turn", "pull", Shafts),
            v("trap.drive.pull_up", "pull", "stood", Shafts),
        ],
    ));
    p.push(play(
        "ride-along",
        wrap(vec![Cmd("traffic trap 2"), Until("traps", ">", "0", 5.0), Cmd("ride meet"), Wait(0.5)], vec![Mark("up"), Tap(K_USE), Until("riding", "==", "true", 10.0), Mark("sat"), Wait(4.0), Mark("down"), Tap(K_USE), Until("riding", "==", "false", 12.0), UntilP(Probe::Afoot, 5.0), Mark("afoot"), Wait(1.5)]),
        Who::Player,
        Prop::Trap,
        vec![
            View { edges: &["up", "sat"], spans: &[("up", "sat", "get_up")], ..v("trap.ride_along.get_up", "up", "sat", Board) },
            v("trap.ride_along.sat", "sat", "down", Seated),
            View { edges: &["down", "afoot"], spans: &[("down", "afoot", "get_down")], settle: Some("afoot"), ..v("trap.ride_along.get_down", "down", "end", Board) },
        ],
    ));
    p.push(play(
        "trap-driver",
        wrap(vec![Cmd("traffic trap 2"), Until("traps", ">", "0", 5.0), Cmd("ride meet"), Wait(0.5)], vec![Mark("go"), Wait(8.0)]),
        Who::Driver,
        Prop::Trap,
        vec![v("trap.npc.driver_and_horse", "go", "end", Shafts)],
    ));
    // ---------------------------------------------------------------- people about
    p.push(play(
        "walkers",
        wrap(vec![Cmd("tp -40 -30 0"), Cmd("look 0 0.28"), Wait(1.0), Cmd("ped 0"), Cmd("ped 11"), Cmd("ped 24"), Cmd("ped 76"), Wait(2.0)], vec![Mark("go"), Wait(8.0)]),
        Who::LastPed,
        Prop::None,
        vec![v("npc.walker", "go", "end", Foot)],
    ));
    for (who, name) in [("pensioner", "npc.folk.pensioner"), ("mum", "npc.folk.mum_pram"), ("postie", "npc.folk.postie"), ("busker", "npc.folk.busker_guitar"), ("scooter", "npc.folk.scooter_rider")] {
        let cmd: &'static str = Box::leak(format!("ped folk {who}").into_boxed_str());
        p.push(play(
            Box::leak(format!("folk-{who}").into_boxed_str()),
            wrap(vec![Cmd("tp -40 -30 0"), Cmd("look 0 0.28"), Cmd("deserted"), Wait(0.5), Cmd(cmd), Wait(1.5)], vec![Mark("go"), Wait(6.0)]),
            Who::LastPed,
            if who == "scooter" { Prop::Scooter } else { Prop::None },
            vec![v(name, "go", "end", if who == "scooter" { Ride } else { Foot })],
        ));
    }
    // ---------------------------------------------------------------- animals
    p.push(play("horse", wrap(vec![Cmd("tp -40 -30 0"), Cmd("goto loose"), Wait(2.0)], vec![Mark("go"), Wait(8.0)]), Who::Nobody, Prop::Horse, vec![v("animal.horse.loose", "go", "end", Animal)]));
    p.push(play(
        "course",
        wrap(vec![Cmd("goto course"), Wait(2.5), Until("course", "==", "wait", 40.0)], vec![Mark("slip"), Cmd("course"), Until("course", "==", "run", 25.0), Mark("run"), Wait(6.0), Mark("end_run")]),
        Who::Nobody,
        Prop::Course,
        vec![v("animal.dog.course_run", "run", "end_run", Animal), v("animal.dog.slipped", "slip", "run", Animal)],
    ));
    p.push(play(
        "strays",
        wrap(vec![Cmd("time 13"), Cmd("goto strays"), Wait(2.0), Cmd("strays meet 28"), Wait(0.5)], vec![Mark("trot"), Cmd("strays trot"), Wait(3.0), Mark("sniff"), Cmd("strays sniff"), Wait(2.0), Mark("sit"), Cmd("strays sit"), Wait(2.5), Mark("scratch"), Cmd("strays scratch"), Wait(2.5), Mark("lie"), Cmd("strays lie"), Wait(2.5)]),
        Who::Nobody,
        Prop::Stray,
        vec![
            v("animal.stray.trot", "trot", "sniff", Animal),
            v("animal.stray.sniff", "sniff", "sit", Animal),
            View { edges: &["sit"], ..v("animal.stray.sit", "sit", "scratch", Animal) },
            View { edges: &["scratch"], ..v("animal.stray.scratch", "scratch", "lie", Animal) },
            View { edges: &["lie"], ..v("animal.stray.lie", "lie", "end", Animal) },
        ],
    ));
    p.push(play(
        "sheep",
        wrap(vec![Cmd("goto sheep"), Wait(3.0)], vec![Mark("graze"), Wait(3.0), Mark("walk"), Cmd("sheep walk"), Wait(4.0)]),
        Who::Nobody,
        Prop::Sheep,
        vec![v("animal.sheep.graze", "graze", "walk", Animal), v("animal.sheep.walk", "walk", "end", Animal)],
    ));
    p
}

/// A bus stood 5 m in front of him with nobody in it, turned as `spawn` turns a car.
fn park_a_bus(a: &mut App) {
    use crate::sim::Known;
    let h = a.sim.him();
    a.sim.spawn_car(crate::sim::CarKind::Bus, h.x + h.heading.sin() * 5.0, h.z + h.heading.cos() * 5.0, h.heading + 1.2, crate::sim::bus::BUS_COLOR);
}

/// A driver at the wheel of the car nearest him (a carjack: he pulls him out).
fn put_a_driver_in(a: &mut App) {
    use crate::sim::Known;
    let (x, z) = (a.sim.him().x, a.sim.him().z);
    let near = a.sim.cars().iter().filter(|c| !c.is_moto()).min_by(|p, q| (p.x - x).hypot(p.z - z).total_cmp(&(q.x - x).hypot(q.z - z))).map(|c| c.id);
    if let Some(id) = near {
        if let Some(c) = a.sim.rig().vehicles.iter_mut().find(|c| c.id == id) {
            c.driver = crate::sim::Driver::Ai;
        }
    }
}
