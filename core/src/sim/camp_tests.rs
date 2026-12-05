//! The camp at Raven Gill is solid where it is drawn (`map/src/town/camp.rs`, task T6 of
//! `harness/tasks/visual/solid-walks-camp-ride.md`): he walked through its wagons, its seats,
//! its rail, its caravan and the cob on a tether west of its tile's edge, and the hearth, the
//! chair, the water carrier and the gas bottle had no box at all.
use super::*;
use crate::world::ground_y;

/// The camp's point and the way it faces.
fn camp() -> (f32, f32, [f32; 2]) {
    let pl = crate::roads::net().layout.places.iter().find(|p| p.kind == "hide").expect("no camp");
    (pl.x, pl.z, pl.face)
}

/// A town with only him in it, built round the camp.
fn at_the_camp() -> Sim {
    let (x, z, _) = camp();
    let mut s = Sim::new(7);
    // (him there too: the town is kept round him as he goes)
    s.player.x = x;
    s.player.z = z;
    s.player.y = ground_y(x, z);
    s.world.ensure(x, z, 10_000);
    s.absorb_fresh_cells();
    s.cars.clear();
    s.humans.clear();
    s.props.clear();
    s
}

/// A solid thing: its middle, its axes, half sizes and top.
#[derive(Clone, Copy, Debug)]
struct Solid {
    cx: f32,
    cz: f32,
    ax: f32,
    az: f32,
    hx: f32,
    hz: f32,
    h: f32,
}

impl Solid {
    fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.cx, z - self.cz);
        (dx * self.ax + dz * self.az, -dx * self.az + dz * self.ax)
    }
    fn world(&self, lx: f32, lz: f32) -> (f32, f32) {
        (self.cx + lx * self.ax - lz * self.az, self.cz + lx * self.az + lz * self.ax)
    }
}

/// Every solid thing within `r` of a point that he cannot step up onto.
fn solids_near(s: &Sim, x: f32, z: f32, r: f32) -> Vec<Solid> {
    let mut v = vec![];
    for c in s.world.cells.values() {
        for k in &c.colliders {
            let (cx, cz) = ((k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5);
            v.push(Solid { cx, cz, ax: 1.0, az: 0.0, hx: (k.max_x - k.min_x) * 0.5, hz: (k.max_z - k.min_z) * 0.5, h: k.h });
        }
        for o in &c.obbs {
            v.push(Solid { cx: o.cx, cz: o.cz, ax: o.ax, az: o.az, hx: o.hx, hz: o.hz, h: o.h });
        }
    }
    v.retain(|k| (k.cx - x).hypot(k.cz - z) < r && k.h > ground_y(k.cx, k.cz) + 0.3);
    v
}

/// Everything drawn at the camp that a man cannot walk through stands in something solid: the
/// hearth, the log seats, both wagons, the caravan and its drawbar, the harness rail, the wood
/// pile, the milk crates, the chair, the water carrier, the gas bottle, and the cobs on their
/// tethers, as the town is built and once the animals are about.
#[test]
fn everything_at_the_camp_is_solid() {
    let (x, z, face) = camp();
    let mut s = at_the_camp();
    for _ in 0..30 {
        s.step(&Input::default(), 1.0 / 30.0);
    }
    let mut things: Vec<(&str, f32, f32)> = crate::town::camp_solid_things(x, z, face);
    let cobs: Vec<(f32, f32)> = s.world.cells.values().flat_map(|c| c.horses.iter()).filter(|h| h.roam == 0.0 && (h.x - x).hypot(h.z - z) < 40.0).map(|h| (h.x, h.z)).collect();
    assert_eq!(cobs.len(), 2, "the camp's two cobs on tethers");
    things.extend(cobs.iter().map(|&(cx, cz)| ("cob on a tether", cx, cz)));
    let open: Vec<String> = things.iter().filter(|t| !s.world.blocked(t.1, t.2, 0.05)).map(|t| format!("{} at {:.1}, {:.1}", t.0, t.1, t.2)).collect();
    assert!(open.is_empty(), "walked through at the camp: {open:?}");
}

/// He walks at every solid thing at the camp (within 30 m of its point) from each of its four
/// sides, from 1.2 m out at the middle of the side, for two seconds, and is never inside it (up
/// on top of a low one is not inside it).
#[test]
fn he_walks_at_everything_at_the_camp_from_four_sides_and_never_into_it() {
    let (x, z, _) = camp();
    let base = at_the_camp();
    let solids = solids_near(&base, x, z, 30.0);
    assert!(solids.len() >= 16, "only {} solid things at the camp", solids.len());
    let mut bad = vec![];
    let mut walked = 0;
    for (n, k) in solids.iter().enumerate() {
        for (sx, sz) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let (lx, lz) = (sx * (k.hx + 1.2), sz * (k.hz + 1.2));
            let (px, pz) = k.world(lx, lz);
            // (from where he can stand: not hard against something else)
            if base.world.blocked(px, pz, 0.4) {
                continue;
            }
            let mut s = at_the_camp();
            let (tx, tz) = (k.cx - px, k.cz - pz);
            let heading = tx.atan2(tz);
            s.player.x = px;
            s.player.z = pz;
            s.player.y = ground_y(px, pz);
            s.player.heading = heading;
            s.cam.yaw = heading;
            walked += 1;
            let mut worst: Option<(f32, f32, f32)> = None;
            for _ in 0..240 {
                s.cars.clear();
                s.humans.clear();
                s.step(&Input { fwd: 1.0, ..Default::default() }, 1.0 / 120.0);
                let (qx, qz) = k.local(s.player.x, s.player.z);
                let into = (k.hx - qx.abs()).min(k.hz - qz.abs());
                if into > 0.02 && s.player.y < k.h - 0.05 && worst.is_none_or(|w| into > w.0) {
                    worst = Some((into, s.player.x, s.player.z));
                }
            }
            if let Some((d, px, pz)) = worst {
                bad.push(format!("#{n} at {:.1}, {:.1} ({:.1} x {:.1}, top {:.2}) from side {sx},{sz}: {d:.2} m into it at {px:.2}, {pz:.2}", k.cx, k.cz, k.hx * 2.0, k.hz * 2.0, k.h - ground_y(k.cx, k.cz)));
            }
        }
    }
    println!("{} solid things, {walked} walks at them", solids.len());
    assert!(walked >= solids.len() * 2, "too few walks: {walked}");
    assert!(bad.is_empty(), "walked into:\n{}", bad.join("\n"));
}

/// Prints the steps of `harness/scenarios/camp-solid.hw` that walk him at each solid thing at the
/// camp: from two clear sides, 1.85 m out from the middle of the side of its box, two seconds
/// straight at it along the follow camera, and where he
/// must have stopped short of it. Run it again (and paste) if the camp is laid out anew:
/// `cargo test -p chore_core --release --lib camp_solid_steps -- --ignored --nocapture`.
#[test]
#[ignore]
fn camp_solid_steps() {
    let (x, z, face) = camp();
    let mut s = at_the_camp();
    for _ in 0..30 {
        s.step(&Input::default(), 1.0 / 30.0);
    }
    let solids = solids_near(&s, x, z, 30.0);
    let mut things: Vec<(&str, f32, f32)> = crate::town::camp_solid_things(x, z, face);
    let cobs: Vec<(f32, f32)> = s.world.cells.values().flat_map(|c| c.horses.iter()).filter(|h| h.roam == 0.0 && (h.x - x).hypot(h.z - z) < 40.0).map(|h| (h.x, h.z)).collect();
    things.extend(cobs.iter().map(|&(cx, cz)| ("cob on a tether", cx, cz)));
    let mut shots: std::collections::BTreeMap<String, u32> = Default::default();
    for (name, tx, tz) in things {
        let inside = |k: &&Solid| {
            let (lx, lz) = k.local(tx, tz);
            lx.abs() <= k.hx && lz.abs() <= k.hz
        };
        let Some(k) = solids.iter().filter(inside).min_by(|a, b| (a.hx * a.hz).total_cmp(&(b.hx * b.hz))) else {
            println!("# {name} at {tx:.1}, {tz:.1}: nothing solid");
            continue;
        };
        println!("# {name}: a box {:.2} x {:.2} about {:.2}, {:.2}", k.hx * 2.0, k.hz * 2.0, k.cx, k.cz);
        let mut n = 0;
        // (square at the middle of each side of its box, along its own axes, so that he meets it
        // head on and does not slide off round it; its long sides first)
        let (across, along) = ([(-1.0f32, 0.0f32), (1.0, 0.0)], [(0.0f32, -1.0f32), (0.0, 1.0)]);
        let sides = if k.hx > k.hz + 0.1 { [along, across].concat() } else { [across, along].concat() };
        for (lx, lz) in sides {
            let half = if lx != 0.0 { k.hx } else { k.hz };
            let (sx, sz) = k.world(lx * (half + 1.85), lz * (half + 1.85));
            let (fx, fz) = k.world(lx * half, lz * half);
            let (dx, dz) = (fx - sx, fz - sz);
            // (from open ground, with nothing else between)
            if s.world.blocked(sx, sz, 0.45) || (0..10).any(|i| {
                let t = 0.4 + i as f32 * 0.15;
                let (px, pz) = k.world(lx * (half + t), lz * (half + t));
                s.world.blocked(px, pz, 0.3)
            }) {
                continue;
            }
            let heading = dx.atan2(dz);
            let from = match (dx.abs() > dz.abs(), dx + dz > 0.0) {
                (true, true) => "west",
                (true, false) => "east",
                (false, true) => "north",
                (false, false) => "south",
            };
            // (the face's coordinate along the way he walks most: he stops short of it)
            let (axis, op, bound) = if dx.abs() > dz.abs() { ("x", if dx > 0.0 { "<" } else { ">" }, fx) } else { ("z", if dz > 0.0 { "<" } else { ">" }, fz) };
            println!("# {name}, from the {from}");
            // (W walks him the way the follow camera looks: the orbiting camera for the picture only
            // once he has stopped)
            println!("orbit off\ntp {sx:.2} {sz:.2} {heading:.3}\nlook {heading:.3} 0.28\nwait 0.4\nkey w down\nwait 2\nkey w up\norbit 60 3.2 1.8 0.9\nwait 0.3\nexpect {axis} {op} {bound:.2}");
            let shot = format!("{}-{from}", name.replace(['\'', ' '], "-"));
            let k = shots.entry(shot.clone()).or_insert(0);
            *k += 1;
            println!("shot {shot}{}", if *k > 1 { format!("-{k}") } else { String::new() });
            n += 1;
            if n == 2 {
                break;
            }
        }
        if n == 0 {
            println!("# {name}: no clear side");
        }
    }
}
