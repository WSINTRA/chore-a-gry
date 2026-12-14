//! The police armed by the heat (the rule `arms`, `compare.rs`; docs/research/uk-police-arms.md).
//! From one star to four the officers on foot carry the wooden truncheon, nothing else: drawn
//! as they close in on him (`sim::DRAWN`), and once one is up to him on foot he fights with it
//! through the fight's own blows (`fight.rs`): a fighter of the style `Constable` (`boxing.rs`:
//! the stick reaches `STICK` further than a fist and hurts more), marked `law` so that the
//! street fight's rules for the lads are not his. A man his truncheon puts on the floor is
//! nicked (`Sim::floored_by_the_police`). Nobody shoots below five stars; at five the armed
//! response team comes in its own kit, with pistols and carbines, and only they fire
//! (`sim/police.rs`).
//!
//! Its only state is the fight's (`Fighter::law`): this file says who is taken on as a fighter
//! and who is let go back to the chase, each step, and what each officer has in his hand for
//! the picture (`in_hand`).
use crate::boxing::{Fighter, Style};
use crate::compare::{self, Rule};
use crate::math::{v3, V3};
use crate::sim::{HKind, Known, Phase, Sim, Step};

/// An officer this near him, on foot, squares up to him with his truncheon, metres.
pub(crate) const ENGAGE: f32 = 4.5;
/// An officer fighting him who is left this far behind goes back to chasing him, metres (he
/// fights at a walk, `Style::Constable`; he chases at a run, `Sim::cop_update`).
pub(crate) const LET_GO: f32 = 9.0;

pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, _| up_to_him(s))];

/// Takes on as fighters the officers up to him, and lets go those he has left behind (or all
/// of them, when there is no heat, he is in something, or the rule is off).
fn up_to_him(s: &mut Sim) {
    let on = compare::on(Rule::Arms);
    let lvl = s.wanted();
    let him = s.him();
    let free = on && lvl > 0 && him.car.is_none() && !him.dead && !s.shielded();
    let mut take = vec![];
    let mut free_of = vec![];
    for h in s.people() {
        if h.kind != HKind::Cop {
            continue;
        }
        let d = (h.x - him.x).hypot(h.z - him.z);
        match crate::fight::of(s).fighter(h.id) {
            Some(f) if f.law => {
                if !free || h.dead || h.actor || d > LET_GO && h.rag.is_none() {
                    free_of.push(h.id);
                }
            }
            // (somebody else's fight: a story scene's, the harness's)
            Some(_) => {}
            None => {
                if free && !him.down && !h.dead && !h.actor && !h.posted && h.rag.is_none() && d < ENGAGE {
                    take.push(h.id);
                }
            }
        }
    }
    // (the rule `cordon`: no more than `sim::AT_HIM` square up to him, the nearest first; the
    // rest keep the ring, `sim/response.rs`)
    if compare::on(Rule::Cordon) {
        let fighting = s.people().iter().filter(|h| !free_of.contains(&h.id) && crate::fight::of(s).fighter(h.id).is_some_and(|f| f.law && !f.out && !f.leave)).count();
        let d = |id: u32| s.person(id).map_or(f32::MAX, |h| (h.x - him.x).hypot(h.z - him.z));
        take.sort_by(|a, b| d(*a).total_cmp(&d(*b)));
        take.truncate(crate::sim::AT_HIM.saturating_sub(fighting));
    }
    if take.is_empty() && free_of.is_empty() {
        return;
    }
    crate::fight::with(s, |b, _| {
        for id in free_of {
            b.boxing_release(id);
        }
        for id in take {
            let mut f = Fighter::hostile(Style::Constable);
            f.law = true;
            f.name = "officer";
            b.set_fighter(id, Some(Box::new(f)));
        }
    });
}

/// Which of the things his model carries an officer has in his hand when he has it out
/// (`render/people.rs`, `Render::person`, which gives the police models their lists: a bobby
/// the pistol and the truncheon; armed response the old SMG, the carbine and the pistol). By
/// the rule `arms` a bobby's truncheon and an armed officer's carbine (one in three his
/// pistol); off, the first, as before.
pub(crate) fn in_hand(kind: HKind, id: u32) -> usize {
    if !compare::on(Rule::Arms) {
        return 0;
    }
    match kind {
        HKind::Cop => 1,
        HKind::Swat if id % 3 == 0 => 2,
        HKind::Swat => 1,
        _ => 0,
    }
}

/// The officer's ready stance with his truncheon out, squared up (the rule `truncheon`; the
/// fight's `boxing::pose` asks for it of a `Style::Constable`): his free left hand an open guard
/// in front of his chest, his right fist raised by his shoulder, out from it and a forearm's
/// width ahead of it, so that the stick (`READY`) goes up and back over his shoulder clear of
/// his head and helmet. (Not tucked in beside the shoulder: there the arm is folded so tight
/// that the shoulder's own sway in the fight, and a blow's wind-up, swing the line from the
/// shoulder to the fist right round, and the arm's solve flips the elbow over in a frame.) Holding
/// his guard up tight (`block`) both hands come up in front of his brow with the stick across
/// them. In his own space (feet at the origin, +x his left, +z ahead), left then right.
pub(crate) fn guard(block: bool) -> (V3, V3) {
    if block {
        (v3(0.13, 1.5, 0.36), v3(-0.17, 1.5, 0.36))
    } else {
        (v3(0.15, 1.22, 0.36), v3(-0.33, 1.34, 0.2))
    }
}

/// What an officer put down by fists goes down from (`ragdoll::fall::Fall::body_from`): his
/// truncheon's ready stance (`guard`) as he stood in it, not the boxer's guard the fall's first
/// key has, which his right arm snapped to on the blow's frame. None for anybody else, or with
/// the rule `truncheon` off.
pub(crate) fn floored_from(f: Option<&Fighter>) -> Option<crate::ragdoll::fall::Body> {
    let f = f.filter(|f| f.style == Style::Constable && compare::on(Rule::Truncheon))?;
    let (l, r) = guard(f.block);
    Some(crate::ragdoll::fall::stand_with([l, r]))
}

/// The way the truncheon points from his fist, in his own space, squared up: up, out to his
/// right and back over the shoulder (`guard`), and further back as a blow is wound up.
fn ready() -> V3 {
    v3(-0.4, 0.55, -0.72).normalize()
}

fn wound() -> V3 {
    v3(-0.3, 0.62, -0.75).normalize()
}

/// The blow's end: out ahead of him and down at the man.
fn strike() -> V3 {
    v3(0.05, -0.45, 0.89).normalize()
}

/// Across in front of him, from his right fist to his left hand and a little ahead, so that it
/// lies over that hand's palm in front of its wrist (a block, a push).
fn across() -> V3 {
    v3(1.0, 0.05, 0.25).normalize()
}

/// Out ahead of him, up and to his right: the way the stick goes from over his shoulder to
/// across his hands, so that it comes forward and round and never back over his head.
fn ahead() -> V3 {
    v3(-0.3, 0.3, 0.9).normalize()
}

/// Between two ways (normalised as they go: the blow comes round the side, not through him).
fn turn_to(a: V3, b: V3, k: f32) -> V3 {
    (a + (b - a) * k).try_normalize(1e-4).unwrap_or(b)
}

/// The way his truncheon points squared up (`guard`), with `mv` on its way: `pre` how far it is
/// wound up, `ext` how far it has gone out (`boxing::swing`). The right hand's blows swing it
/// from over the shoulder round and down at him; the push and the block hold it across both
/// hands; the left hand's leave it where it was.
pub(crate) fn stick(mv: Option<crate::boxing::Move>, pre: f32, ext: f32, block: bool) -> V3 {
    use crate::boxing::Move;
    let rest = if block { across() } else { ready() };
    match mv {
        Some(Move::Cross | Move::Body) => turn_to(turn_to(rest, wound(), pre), strike(), crate::math::smooth01(ext)),
        Some(Move::Shove) => turn_to(turn_to(rest, ahead(), (2.0 * ext).min(1.0)), across(), (2.0 * ext - 1.0).max(0.0)),
        _ => rest,
    }
}

/// How the truncheon lies across his fist when it is not squared up to anybody: out of the
/// thumb side, forward and down, and a little out from his leg, in his right forearm's own
/// frame (`render/people.rs`: the forearm along -y, the thumb side +z, his left +x).
pub(crate) fn carried() -> V3 {
    v3(-0.3, -0.55, 0.75).normalize()
}

/// How the police about him stand, for the harness (`harness/docs/police.md`, scenario
/// `cop-swarm`) and the tests: police vehicles near him, vehicles near him whose bodies are in each
/// other, officers on foot near him, officers whose bodies are inside a vehicle, and of those near
/// him the ones stood still doing nothing (not their turn at him, not aiming) and the ones at him.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct Swarm {
    /// Police vehicles (not wrecks) within `NEAR_CARS` of him.
    pub(crate) cars: usize,
    /// Pairs of vehicles within `NEAR_CARS` of him, one of them the police's, whose footprints
    /// overlap.
    pub(crate) overlap: usize,
    /// Officers on foot (alive) within `NEAR_COPS` of him.
    pub(crate) near: usize,
    /// Officers on foot (alive, on their feet) whose body is inside the footprint of a vehicle
    /// standing still (one on the move knocks them aside, or down).
    pub(crate) in_cars: usize,
    /// Of those within `NEAR_IDLE` of him, on their feet: stood still (under 0.25 m/s), not
    /// having their turn at him and not aiming.
    pub(crate) idle: usize,
    /// Officers having their turn at him (fighters of the fight's, `law`, with the turn).
    pub(crate) striking: usize,
}

/// What `Swarm` counts as near him, metres: vehicles, officers, the idle.
pub(crate) const NEAR_CARS: f32 = 40.0;
pub(crate) const NEAR_COPS: f32 = 30.0;
pub(crate) const NEAR_IDLE: f32 = 20.0;

/// Whether two vehicles' footprints (`sim::doors::footprint`, turned by their headings) overlap,
/// by more than `slack` metres along every axis that could part them.
pub(crate) fn bodies_meet(a: &crate::sim::Car, b: &crate::sim::Car, slack: f32) -> bool {
    // (the corners of one in the other's frame, each way: separating axes)
    let parts = |p: &crate::sim::Car, q: &crate::sim::Car| {
        let fp = crate::sim::doors::footprint(p);
        let fq = crate::sim::doors::footprint(q);
        let (s, c) = q.h.sin_cos();
        let corners = [(fq[0], fq[2]), (fq[1], fq[2]), (fq[0], fq[3]), (fq[1], fq[3])].map(|(r, f)| {
            // (q's frame to the world, `Car::to_local` undone: right is (-cos, sin), ahead (sin, cos))
            let (x, z) = (q.x - r * c + f * s, q.z + r * s + f * c);
            p.to_local(x, z)
        });
        let (r0, r1) = corners.iter().fold((f32::MAX, f32::MIN), |m, k| (m.0.min(k.0), m.1.max(k.0)));
        let (f0, f1) = corners.iter().fold((f32::MAX, f32::MIN), |m, k| (m.0.min(k.1), m.1.max(k.1)));
        r1 < fp[0] + slack || r0 > fp[1] - slack || f1 < fp[2] + slack || f0 > fp[3] - slack
    };
    !parts(a, b) && !parts(b, a)
}

/// The police about him now (`Swarm`).
pub(crate) fn swarm(s: &dyn Known) -> Swarm {
    let him = s.him();
    let near = |x: f32, z: f32, r: f32| (x - him.x).hypot(z - him.z) < r;
    let cars: Vec<&crate::sim::Car> = s.cars().iter().filter(|c| !c.dead && near(c.x, c.z, NEAR_CARS) && !c.is_moto()).collect();
    let mut w = Swarm { cars: cars.iter().filter(|c| c.kind.is_cop() && !c.wreck).count(), ..Default::default() };
    for (k, a) in cars.iter().enumerate() {
        for b in &cars[k + 1..] {
            if (a.kind.is_cop() || b.kind.is_cop()) && a.upper == b.upper && bodies_meet(a, b, 0.05) {
                w.overlap += 1;
            }
        }
    }
    let fight = crate::fight::of(s);
    for h in s.people().iter().filter(|h| !h.dead && matches!(h.kind, HKind::Cop | HKind::Swat)) {
        let d = (h.x - him.x).hypot(h.z - him.z);
        if d < NEAR_COPS {
            w.near += 1;
        }
        if h.rag.is_some() {
            continue;
        }
        if s.cars().iter().any(|c| !c.dead && !c.is_moto() && c.speed() < 0.5 && (c.x - h.x).abs() < 4.0 && (c.z - h.z).abs() < 4.0 && crate::sim::doors::depth(c, h.x, h.z) > 0.05) {
            w.in_cars += 1;
        }
        let turn = fight.fighter(h.id).is_some_and(|f| f.law && f.token);
        if turn {
            w.striking += 1;
        }
        if d < NEAR_IDLE && h.speed < 0.25 && !turn && !h.aiming {
            w.idle += 1;
        }
    }
    w
}

/// The shell's handle on it: its snapshot fields (no commands: the heat is the harness's
/// `heat`, the officers its `ped cop`, `ped swat`, the rule `rule arms 0|1`).
pub(crate) struct Arms;

impl crate::feature::Feature for Arms {
    fn name(&self) -> &'static str {
        "arms"
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["cops_truncheon", "cops_squared", "cops_aiming", "armed_officers", "cop_cars_near", "cop_cars_overlap", "cops_near", "cops_in_cars", "cops_idle", "cops_striking"]
    }

    /// `cops_truncheon`: officers on foot with a truncheon out (the rule `arms`); `cops_squared`:
    /// of those, squared up to him (fighters of the fight's, `law`); `cops_aiming`: officers on
    /// foot aiming a gun at him; `armed_officers`: armed response on foot. The rest are `Swarm`'s:
    /// `cop_cars_near`, `cop_cars_overlap`, `cops_near`, `cops_in_cars`, `cops_idle`,
    /// `cops_striking`.
    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        let live = || sim.people().iter().filter(|h| !h.dead && h.kind != HKind::Ped);
        let on = compare::on(Rule::Arms);
        let truncheon = live().filter(|h| on && h.kind == HKind::Cop && h.armed).count();
        let squared = live().filter(|h| crate::fight::of(sim).fighter(h.id).is_some_and(|f| f.law)).count();
        let aiming = live().filter(|h| h.aiming).count();
        let armed = live().filter(|h| h.kind == HKind::Swat).count();
        let w = swarm(sim);
        format!(
            ",\"cops_truncheon\":{truncheon},\"cops_squared\":{squared},\"cops_aiming\":{aiming},\"armed_officers\":{armed},\"cop_cars_near\":{},\"cop_cars_overlap\":{},\"cops_near\":{},\"cops_in_cars\":{},\"cops_idle\":{},\"cops_striking\":{}",
            w.cars, w.overlap, w.near, w.in_cars, w.idle, w.striking
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;
    use crate::world::ground_y;

    /// The Green, open and empty, him stood at (-30, -45), the heat at `level` and the police
    /// told where he is.
    fn sim(level: u8) -> Sim {
        let mut s = Sim::new(7);
        s.rig().people.clear();
        s.rig().vehicles.clear();
        s.rig().him.x = -30.0;
        s.rig().him.z = -45.0;
        s.rig().him.y = ground_y(-30.0, -45.0);
        s.rig().him.heading = 0.0;
        s.step(&Input::default(), 1.0 / 60.0);
        s.rig().people.clear();
        s.rig().vehicles.clear();
        s.crime(0.0, level);
        s.reported(600.0);
        s
    }

    /// Steps `secs` seconds; the cars the heat sends are taken away (the officers on foot here
    /// are the test's), and so is the town's population coming back, but not the police.
    fn run(s: &mut Sim, secs: f32, mut each: impl FnMut(&Sim, usize)) {
        for _ in 0..(secs * 60.0) as u32 {
            s.step(&Input::default(), 1.0 / 60.0);
            s.rig().vehicles.clear();
            s.rig().people.retain(|h| h.kind != HKind::Ped);
            let shots = s.take_shown().iter().filter(|f| matches!(f, crate::sim::Fx::Tracer { cop: true, .. })).count();
            each(s, shots);
        }
    }

    /// Below five stars nobody fires at him, from one officer stood at 8 m to a crowd of them
    /// round him (cop and armed alike): no shot is heard and he takes no harm from a gun; at
    /// five the armed officers fire and the bobbies still do not.
    #[test]
    fn no_police_firearm_below_five_stars() {
        for level in 1..=4u8 {
            let mut s = sim(level);
            for k in 0..3 {
                let a = k as f32 * 2.1;
                s.spawn_human(HKind::Cop, -30.0 + 8.0 * a.sin(), -45.0 + 8.0 * a.cos());
                s.spawn_human(HKind::Swat, -30.0 + 14.0 * a.cos(), -45.0 + 14.0 * a.sin());
            }
            let mut shots = 0;
            run(&mut s, 6.0, |s, n| {
                assert!(s.people().iter().all(|h| !h.aiming), "nobody aims at {level} stars");
                shots += n;
            });
            assert_eq!(shots, 0, "no police shot at {level} stars");
            assert!(s.people().iter().filter(|h| h.kind == HKind::Cop).all(|h| !crate::sim::fires(h.kind, level)));
        }
        let mut s = sim(5);
        let armed = s.spawn_human(HKind::Swat, -30.0, -33.0);
        let bobby = s.spawn_human(HKind::Cop, -30.0, -57.0);
        let (aid, bid) = (s.people()[armed].id, s.people()[bobby].id);
        let mut shots = 0;
        let mut bobby_aimed = false;
        run(&mut s, 4.0, |s, n| {
            shots += n;
            bobby_aimed |= s.person(bid).is_some_and(|h| h.aiming);
        });
        assert!(shots > 0, "the armed officer fires at five stars");
        assert!(!bobby_aimed && s.person(aid).is_some());
    }

    /// The heat raised to five brings the armed response team: the first car the police send
    /// at five is an armed one, and its officers get out in their own kit.
    #[test]
    fn armed_officers_appear_at_five() {
        let mut s = Sim::new(11);
        s.rig().him.x = -30.0;
        s.rig().him.z = -45.0;
        s.rig().him.y = ground_y(-30.0, -45.0);
        s.step(&Input::default(), 1.0 / 60.0);
        s.rig().vehicles.retain(|c| !c.kind.is_cop());
        s.rig().people.retain(|h| h.kind == HKind::Ped);
        s.crime(0.0, 5);
        s.reported(600.0);
        let mut team = false;
        for _ in 0..60 * 4 {
            s.step(&Input::default(), 1.0 / 60.0);
            if s.cars().iter().any(|c| c.kind == crate::sim::CarKind::Swat) {
                team = true;
                break;
            }
        }
        assert!(team, "an armed response car is sent at five stars");
        let car = s.cars().iter().find(|c| c.kind == crate::sim::CarKind::Swat).unwrap();
        assert_eq!(car.officers, 4, "four armed officers in it");
        // (who gets out of it: `Sim::bail_out`, an officer of armed response)
        let i = s.spawn_human(HKind::Swat, -30.0, -40.0);
        let h = &s.people()[i];
        assert!(matches!(h.look, crate::look::Look::Armed(_)), "in armed response's kit");
        assert!(in_hand(h.kind, h.id) != 0, "with a carbine or the pistol, not the old SMG");
    }

    /// An officer up to him squares up with his truncheon (a fighter of the fight's, `law`),
    /// swings it, and a blow lands on him through the fight's own reckoning (`punch_lands`):
    /// counted as taken, the fight's last blow one of the stick's, and he is hurt by it (dazed
    /// or put down). Put down with the officer by him, he is nicked.
    #[test]
    fn a_truncheon_blow_lands_through_the_fight() {
        let mut s = sim(2);
        let i = s.spawn_human(HKind::Cop, -30.0, -42.0);
        let id = s.people()[i].id;
        s.rig().people[i].heading = std::f32::consts::PI;
        let mut squared = false;
        let mut taken = 0;
        let mut last = String::new();
        let mut nicked = false;
        let mut floored = false;
        run(&mut s, 30.0, |s, _| {
            floored |= s.him().down && !nicked;
            let b = crate::fight::of(s);
            squared |= b.fighter(id).is_some_and(|f| f.law && f.style == Style::Constable && f.hostile);
            if b.taken > taken {
                taken = b.taken;
                last = b.last.clone();
            }
            // (taken: out of the game with the arrest's clock run out, not only begun)
            nicked |= s.him().dead && s.heat.bust_t > 1.3;
        });
        assert!(squared, "the officer squares up to him with his truncheon");
        assert!(taken > 0, "a truncheon blow lands on him");
        assert!(last.starts_with("hook") || last.starts_with("cross") || last.starts_with("shove"), "one of the stick's blows: {last}");
        // (he stands and takes it: a blow puts him down in the end, and the officer is by him)
        assert!(floored, "the blows put him on the floor");
        assert!(nicked, "put down with an officer over him, he is nicked");
    }

    /// Steps `secs` seconds with nothing pressed; whether he was nicked in them (the arrest's
    /// message, `Sim::end_run`).
    fn nicked_within(s: &mut Sim, secs: f32) -> bool {
        let mut nicked = false;
        for _ in 0..(secs * 60.0) as u32 {
            s.step(&Input::default(), 1.0 / 60.0);
            s.rig().vehicles.clear();
            nicked |= s.take_shown().iter().any(|f| matches!(f, crate::sim::Fx::Big(h, _) if h == "NICKED"));
        }
        nicked
    }

    /// Put on the floor by the police at two stars with an officer stood over him, he is
    /// nicked while he lies there (the arrest's clock runs on past its 1.3 s, not asked for one
    /// step and forgotten). Put down by anything else with the officer as near, or by the
    /// police with none of them near, he is not.
    #[test]
    fn put_down_by_the_police_he_is_nicked() {
        let floored = |officer: bool, by_police: bool| {
            let mut s = sim(2);
            if officer {
                s.spawn_human(HKind::Cop, -30.0, -43.5);
            }
            s.knock_player(3.8);
            if by_police {
                s.floored_by_the_police();
            }
            nicked_within(&mut s, 3.0)
        };
        assert!(floored(true, true), "put down by the police with an officer by him, he is nicked");
        assert!(!floored(true, false), "put down by something else, the officer by him does not nick him for it");
        assert!(!floored(false, true), "put down by the police with none of them near, he is not nicked");
    }

    /// Him stood still on The Green at `level` stars throwing a punch every 0.6 s for `secs`,
    /// nothing hurting him and never nicked (the run would end: it is the police about him that
    /// is looked at), the town as it is; the police about him once a second (`Swarm`), and the
    /// prompt the use key shows each second.
    pub(super) fn stand_and_fight(seed: u32, level: u8, secs: f32) -> Vec<(Swarm, &'static str)> {
        let mut s = Sim::new(seed);
        s.rig().him.x = -30.0;
        s.rig().him.z = -45.0;
        s.rig().him.y = ground_y(-30.0, -45.0);
        s.step(&Input::default(), 1.0 / 60.0);
        s.rig().vehicles.retain(|c| !c.kind.is_cop());
        s.rig().people.retain(|h| h.kind == HKind::Ped);
        s.asked.unhurt = true;
        s.crime(0.0, level);
        s.reported(600.0);
        let mut out = vec![];
        for f in 0..(secs * 60.0) as u32 {
            let inp = Input { fire: f % 36 < 6, ..Default::default() };
            s.step(&inp, 1.0 / 60.0);
            s.heat.busting = false;
            s.heat.bust_t = 0.0;
            s.heat.told = s.heat.told.max(30.0);
            if f % 60 == 59 {
                out.push((swarm(&s), s.prompt));
            }
        }
        out
    }

    /// Stood fighting the police on foot at four and five stars for a minute (two towns' dice),
    /// the rule `cordon` on: no more police cars near him than the heat sends, none in another
    /// vehicle's body, the officers near him kept to the heat's number, none inside a vehicle,
    /// most of those near him moving or at him, and the use key's prompt never up.
    #[test]
    fn the_police_about_him_stay_few_apart_and_moving() {
        for level in [4u8, 5] {
            for seed in [7u32, 11] {
                let r = stand_and_fight(seed, level, 60.0);
                let at = |t: usize| format!("{level} stars, town {seed}, {}s: {:?}", t + 1, r[t]);
                for (t, (w, p)) in r.iter().enumerate() {
                    assert!(w.cars <= 7, "no more cars than the heat sends: {}", at(t));
                    assert_eq!(w.overlap, 0, "no car in another's body: {}", at(t));
                    assert!(w.near <= 10, "the officers kept to the heat's number: {}", at(t));
                    assert_eq!(w.in_cars, 0, "nobody inside a car: {}", at(t));
                    assert!(p.is_empty(), "no prompt to get in through the fight: {}", at(t));
                }
                let idle: usize = r.iter().map(|(w, _)| w.idle).sum();
                let near: usize = r.iter().map(|(w, _)| w.near).sum();
                assert!(near > 0 && (idle as f32) < 0.3 * near as f32, "most of them moving or at him ({level} stars, town {seed}): {idle} of {near}");
                assert!(r.iter().any(|(w, _)| w.striking > 0), "somebody at him ({level} stars, town {seed})");
            }
        }
    }

    /// (a report, not a check: `cargo test -p chore_core --release swarm_report -- --ignored
    /// --nocapture`) the police about him a second at a time, the rule `arms` on, at four and
    /// five stars.
    #[test]
    #[ignore]
    fn swarm_report() {
        for cordon in [false, true] {
        compare::set(Rule::Cordon, cordon);
        for level in [4u8, 5] {
            for seed in [7u32, 11] {
                let r = stand_and_fight(seed, level, 90.0);
                println!("cordon {cordon} level {level} seed {seed}");
                for (t, (w, p)) in r.iter().enumerate() {
                    println!("  {:>2}s cars {:>2} overlap {:>2} near {:>2} in_cars {:>2} idle {:>2} striking {} prompt {:?}", t + 1, w.cars, w.overlap, w.near, w.in_cars, w.idle, w.striking, p);
                }
                let n = r.len() as f32;
                let sum = |f: fn(&Swarm) -> usize| r.iter().map(|(w, _)| f(w)).sum::<usize>() as f32 / n;
                let max = |f: fn(&Swarm) -> usize| r.iter().map(|(w, _)| f(w)).max().unwrap_or(0);
                println!(
                    "  SUMMARY cordon {cordon} level {level} seed {seed}: cars mean {:.1} max {} | overlap mean {:.1} max {} | officers near mean {:.1} max {} | in cars mean {:.2} max {} | idle mean {:.1} ({:.0}% of near) | striking mean {:.1} | prompt up {}/{} s",
                    sum(|w| w.cars), max(|w| w.cars), sum(|w| w.overlap), max(|w| w.overlap), sum(|w| w.near), max(|w| w.near), sum(|w| w.in_cars), max(|w| w.in_cars),
                    sum(|w| w.idle), 100.0 * sum(|w| w.idle) / sum(|w| w.near).max(0.01), sum(|w| w.striking), r.iter().filter(|(_, p)| !p.is_empty()).count(), r.len()
                );
            }
        }
        }
        compare::set(Rule::Cordon, true);
    }

    /// The rule off, the officers are as they were: a pistol out from two stars, and no
    /// truncheon fight.
    #[test]
    fn the_rule_off_is_the_police_as_before() {
        compare::set(Rule::Arms, false);
        let mut s = sim(2);
        let i = s.spawn_human(HKind::Cop, -30.0, -30.0);
        let id = s.people()[i].id;
        let mut aimed = false;
        let mut fought = false;
        run(&mut s, 4.0, |s, _| {
            aimed |= s.person(id).is_some_and(|h| h.aiming);
            fought |= crate::fight::of(s).fighter(id).is_some();
        });
        compare::set(Rule::Arms, true);
        assert!(aimed && !fought);
        assert_eq!(in_hand(HKind::Cop, id), 1);
    }

    /// An officer's truncheon stance keeps his right fist out from his shoulder (folded in
    /// beside it the arm's solve flipped the elbow over in a frame as the shoulder swayed), and
    /// knocked down he goes down from it, not from the boxer's guard (his right arm snapped
    /// 27 cm to it on the blow's frame); anybody else, or with the rule `truncheon` off, from
    /// the boxer's.
    #[test]
    fn an_officer_squares_up_and_goes_down_from_his_own_stance() {
        use crate::models::{SHOULDER_X, SHOULDER_Y};
        let (_, r) = guard(false);
        let off = r - v3(-SHOULDER_X, SHOULDER_Y, 0.0);
        assert!(off.norm() > 0.2 && off.z > 0.15, "the fist {off:?} off his shoulder");
        let mut f = Fighter::hostile(Style::Constable);
        f.stance = 1.0;
        let stood = crate::boxing::pose(&f, 0.0).unwrap();
        let fall = crate::ragdoll::fall::Fall::new(crate::ragdoll::fall::FallKind::Back, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0);
        let first = |from: Option<&crate::ragdoll::fall::Body>| crate::boxing::body_pose(&fall.body_from(9.0, from)).hands;
        let from = floored_from(Some(&f));
        for k in 0..2 {
            let d = (first(from.as_ref())[k] - stood.hands[k]).norm();
            assert!(d < 0.03, "hand {k}: the fall starts {d} m from his stance");
        }
        assert!((first(None)[1] - stood.hands[1]).norm() > 0.15, "the boxer's guard is not his");
        assert!(floored_from(Some(&Fighter::hostile(Style::Brawler))).is_none());
        compare::set(Rule::Truncheon, false);
        let off = floored_from(Some(&f));
        compare::set(Rule::Truncheon, true);
        assert!(off.is_none());
    }
}
