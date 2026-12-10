use super::*;
use crate::compare::{set, Rule};
use crate::sim::Input;

/// The vehicles F gets him into, and a tractor with its trailer behind it.
const KINDS: &[(&str, CarKind)] = &[
    ("hatch", CarKind::Hatch),
    ("mini", CarKind::Mini),
    ("sedan", CarKind::Sedan),
    ("sedan parked in", CarKind::Sedan),
    ("sedan, van at its door", CarKind::Sedan),
    ("sedan rolling", CarKind::Sedan),
    ("sports", CarKind::Sports),
    ("police", CarKind::Police),
    ("jeep", CarKind::Jeep),
    ("pickup", CarKind::Pickup),
    ("van", CarKind::Van),
    ("swat", CarKind::Swat),
    ("horsebox", CarKind::Horsebox),
    ("bus", CarKind::Bus),
    ("trap", CarKind::Trap),
    ("tractor", CarKind::Tractor),
    ("tractor+trailer", CarKind::Tractor),
    ("quad", CarKind::Quad),
    ("dumper", CarKind::Dumper),
    ("scooter", CarKind::Scooter),
    ("moto", CarKind::Moto),
];

/// What one try came to: how far into the vehicle on the way to the door, where he was put
/// getting out, into anything else on the way; seconds to get in; the side he got in by; in.
struct Try {
    walk: f32,
    out: f32,
    by: f32,
    secs: f32,
    side: f32,
    seated: bool,
    /// the fastest he turned on his feet, in and out, degrees a second
    turn: f32,
}

/// A quiet open spot (the horsebox's tests' own), one vehicle of `kind` stood at it facing a
/// little east of north (and, by name, what stands round it); him stood at point `k` of eight
/// round it (`goto round`'s points: 0 before its front, 2 off its right, 4 behind, 6 off its
/// left), 0.8 m off its footprint and within F's reach; F, and in, and F, and out.
fn try_one(s: &mut Sim, name: &str, kind: CarKind, k: usize) -> Try {
    let (x0, z0, h) = (-80.0f32, -92.0f32, 0.3f32);
    s.rig().vehicles.clear();
    s.rig().people.clear();
    (s.player.car, s.player.board, s.player.rag) = (None, None, None);
    let id = s.spawn_car(kind, x0, z0, h, 2);
    let i = s.car_index(id).unwrap();
    let c = &s.cars[i];
    let (sh, ch) = (h.sin(), h.cos());
    let behind = |d: f32| (x0 - sh * d, z0 - ch * d);
    match name {
        "tractor+trailer" => {
            let pin = trailer::pin_at(c).unwrap();
            let ring = trailer::ring_axle().0;
            let t = s.spawn_car(CarKind::Trailer, pin.0 - ring * sh, pin.1 - ring * ch, h, 0);
            let j = s.car_index(t).unwrap();
            s.cars[j].unhitched = true;
        }
        // (a car at the kerb with others a metre off its bumpers)
        "sedan parked in" => {
            let l = (kind.spec().len + CarKind::Hatch.spec().len) / 2.0 + 1.0;
            for d in [l, -l] {
                let (x, z) = behind(d);
                s.spawn_car(CarKind::Hatch, x, z, h, 1);
            }
        }
        // (a van stood half a metre off its driver's side)
        "sedan, van at its door" => {
            let (x, z) = c.local(kind.spec().w / 2.0 + 0.5 + CarKind::Van.spec().w / 2.0, 0.0);
            s.spawn_car(CarKind::Van, x, z, h, 1);
        }
        // (somebody driving it, rolling at 20 km/h: he pulls them out)
        "sedan rolling" => {
            let c = &mut s.cars[i];
            (c.driver, c.ai, c.vx, c.vz, c.hb) = (Driver::Ai, Some(Ai::default()), sh * 5.5, ch * 5.5, false);
        }
        _ => {}
    }
    let c = &s.cars[s.car_index(id).unwrap()];
    let fp = footprint(c);
    const AROUND: [(f32, f32); 8] = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (1.0, -1.0), (0.0, -1.0), (-1.0, -1.0), (-1.0, 0.0), (-1.0, 1.0)];
    let (ur, uf) = AROUND[k];
    let cl = 0.8 * if ur != 0.0 && uf != 0.0 { std::f32::consts::FRAC_1_SQRT_2 } else { 1.0 };
    let edge = |u: f32, lo: f32, hi: f32| if u > 0.0 { hi + cl } else if u < 0.0 { lo - cl } else { (lo + hi) / 2.0 };
    let (r, f) = (edge(ur, fp[0], fp[1]), edge(uf, fp[2], fp[3]));
    let q = (4.3 / r.hypot(f)).min(1.0);
    let (x, z) = c.local(r * q, f * q);
    s.stand(x, z, (c.x - x).atan2(c.z - z));
    let dt = 1.0 / 60.0;
    s.step(&Input { use_pressed: true, ..Default::default() }, dt);
    let side = s.player.board.as_ref().map_or(0.0, |b| b.side);
    let mut secs = 0.0;
    let mut turn = 0.0f32;
    let mut was_h = s.player.heading;
    let look = |s: &Sim, turn: &mut f32, was_h: &mut f32| {
        let h = s.player.heading;
        if s.player.car.is_none() {
            let d = (h - *was_h + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            *turn = turn.max(d.abs().to_degrees() / dt);
        }
        *was_h = h;
    };
    while s.player.board.is_some() && secs < 6.0 {
        s.step(&Input::default(), dt);
        look(s, &mut turn, &mut was_h);
        secs += dt;
    }
    let seated = s.player.car == Some(id);
    let walk = s.player.through.walk;
    let mut out = 0.0;
    if seated {
        s.step(&Input { use_pressed: true, ..Default::default() }, dt);
        let mut t = 0.0;
        was_h = s.player.heading;
        while s.player.board.is_some() && t < 6.0 {
            s.step(&Input::default(), dt);
            look(s, &mut turn, &mut was_h);
            t += dt;
        }
        // (a moment on his feet)
        for _ in 0..10 {
            s.step(&Input::default(), dt);
        }
        out = s.player.through.out;
    }
    let by = s.player.through.by;
    Try { walk, out, by, secs, side, seated, turn }
}

/// T-D1 and T-D2 (harness/tasks/visual/solid-walks-camp-ride.md, D): for every vehicle F gets
/// him into (and a sedan with cars a metre off both its bumpers, one with a van half a metre off
/// its driver's door, one rolling with somebody at its wheel, a tractor with its trailer behind
/// it), from eight points round it, how far his body goes into it on his way to the door, where
/// he is put getting out, and into anything else on the way or getting out: printed as it was
/// before the rule `doors` and with it. With it, none (a centimetre), and no walk to a door takes
/// more than 2.5 s (round the 9 m bus, 3).
#[test]
fn he_walks_round_a_vehicle_to_its_door_not_through_it() {
    let mut s = Sim::new(5);
    let (x0, z0) = (-80.0f32, -92.0f32);
    (s.rig().him.x, s.rig().him.z) = (x0, z0);
    s.make_town_at(x0, z0);
    s.spawn_t = 1.0e9;
    s.dispatch_t = 1.0e9;
    let mut bad = vec![];
    println!("{:<16} {:>2} | {:>6} {:>6} {:>6} {:>5} | {:>6} {:>6} {:>6} {:>5} {:>5}", "vehicle", "k", "walk", "out", "by", "secs", "walk", "out", "by", "secs", "door");
    println!("(and the fastest he turned, degrees a second, before -> with)");
    let mut worst: Vec<(&str, f32, f32, f32, f32)> = vec![];
    for (name, kind) in KINDS {
        let mut w = (*name, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for k in 0..8 {
            // (before, behind or at a corner of a car parked in he is nearer the next, and off
            // the side the van is on he would be in it; the bus is longer than F reaches from
            // its ends)
            if k % 4 == 0 && matches!(*name, "sedan parked in" | "bus") || k % 2 == 1 && *name == "sedan parked in" || (1..=3).contains(&k) && *name == "sedan, van at its door" {
                continue;
            }
            set(Rule::Doors, false);
            let was = try_one(&mut s, name, *kind, k);
            set(Rule::Doors, true);
            let now = try_one(&mut s, name, *kind, k);
            println!(
                "{:<16} {:>2} | {:>6.3} {:>6.3} {:>6.3} {:>5.2} | {:>6.3} {:>6.3} {:>6.3} {:>5.2} {:>5}",
                name, k, was.walk, was.out, was.by, was.secs, now.walk, now.out, now.by, now.secs,
                if !now.seated { "-" } else if now.side > 0.0 { "right" } else { "left" }
            );
            println!("{:>19} turn {:>5.0} -> {:>5.0}", "", was.turn, now.turn);
            w.1 = w.1.max(was.walk.max(was.out));
            w.2 = w.2.max(now.walk.max(now.out));
            w.3 = w.3.max(was.by);
            w.4 = w.4.max(now.by);
            if !now.seated {
                bad.push(format!("{name} from {k}: not in"));
            } else if now.walk > 0.01 || now.out > 0.01 || now.by > 0.01 || now.secs > if *kind == CarKind::Bus { 3.0 } else { 2.5 } {
                bad.push(format!("{name} from {k}: {:.3} m into it on the way, {:.3} getting out, {:.3} into another, {:.2} s", now.walk, now.out, now.by, now.secs));
            }
        }
        worst.push(w);
    }
    println!("worst into it (in or out) / into another, before -> with the rule:");
    for (name, a, b, c, d) in worst {
        println!("  {name:<16} {a:.2} -> {b:.2}   {c:.2} -> {d:.2}");
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The way round a footprint: straight when nothing is between, else by the corners the
/// shorter way, never through it.
#[test]
fn the_way_round_goes_by_the_corners_the_shorter_way() {
    let fp = [-0.9, 0.9, -2.2, 2.2];
    // beside the left, to a door on the right: round the front, two corners
    let (p, n, l) = round(fp, KEEP, (-2.0, 1.0), (1.35, 0.6));
    assert_eq!(n, 4, "{p:?}");
    assert!(p[1].1 > 2.2 && p[2].1 > 2.2, "{p:?}");
    assert!((1..n).all(|k| !crosses(fp, p[k - 1], p[k])), "{p:?}");
    assert!(l < 8.0, "{l}");
    // on the right already: straight
    let (_, n, _) = round(fp, KEEP, (2.0, -1.5), (1.35, 0.6));
    assert_eq!(n, 2);
    // behind it, to the right-hand door: by the back right corner
    let (p, n, _) = round(fp, KEEP, (0.0, -3.5), (1.35, 0.6));
    assert_eq!(n, 3, "{p:?}");
    assert!(p[1].0 > 0.9 && p[1].1 < -2.2, "{p:?}");
}
