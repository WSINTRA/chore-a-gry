use super::*;
use crate::roads::{self, dist, sub, P};
use crate::sim::Input;

/// A horsebox stood on its own at a point of an empty town, facing `h`; its id.
fn stood(s: &mut Sim, x: f32, z: f32, h: f32) -> u32 {
    (s.rig().him.x, s.rig().him.z) = (x, z);
    s.make_town_at(x, z);
    s.rig().vehicles.clear();
    s.rig().people.clear();
    s.spawn_t = 1.0e9;
    s.dispatch_t = 1.0e9;
    s.spawn_car(CarKind::Horsebox, x, z, h, 4)
}

fn car(s: &Sim, id: u32) -> &Car {
    s.cars().iter().find(|c| c.id == id).unwrap()
}

/// The ramp let down meets the ground at its end and the box's floor at its hinge, at the slope
/// the model was built to (`RAMP_ANGLE`, the model's `ramp_deg`), and comes down and up again in
/// `RAMP_SECS`; laid down, a foot on it stands on its battens, and a foot in the box on its
/// floor.
#[test]
fn the_ramp_lets_down_to_the_ground_and_is_stood_on() {
    assert!(crate::meshgen::car_info(CarKind::Horsebox as usize).is_some(), "the horsebox's model is not listed");
    let mut s = Sim::new(5);
    let (x, z) = (-80.0, -92.0);
    let id = stood(&mut s, x, z, 0.0);
    s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().trim |= RAMP_DOWN;
    for _ in 0..(RAMP_SECS * 60.0) as usize + 10 {
        s.step(&Input::default(), 1.0 / 60.0);
    }
    let c = car(&s, id);
    assert!(ramp_down(c), "the ramp is at {}", c.tip);
    // the end of the ramp on the ground; the hinge at the floor
    let (down, n) = ramp_axes(open_angle(c));
    let fr = frame(c);
    let end = world(&fr, v3(HINGE_X, FLOOR, 0.0) + down * RAMP_LEN);
    let ground = crate::footing::at(end.x, end.z, Asker::Wheel, Hint::NONE).y;
    // (the walking face's end; its underside's edge, RT behind it, is what touches)
    let under = world(&fr, v3(HINGE_X, FLOOR, 0.0) + down * RAMP_LEN - n * 0.07);
    assert!((under.y - ground).abs() < 0.05, "the ramp's end is {:.3} m off the ground", under.y - ground);
    let slope = (down.y / down.x).atan().abs().to_degrees();
    assert!((20.0..26.0).contains(&slope), "the ramp slopes {slope:.1} degrees");
    // a foot half way up it stands on it
    let mid = world(&fr, v3(HINGE_X, FLOOR, 0.4) + down * RAMP_LEN * 0.5 + n * BATTEN);
    let f = crate::footing::at(mid.x, mid.z, Asker::Feet, Hint::NONE);
    assert!((f.y - mid.y).abs() < 0.01, "half way up the ramp a foot stands {:.3} m off it", f.y - mid.y);
    assert!(on_ramp(c, mid.x, mid.z));
    // in the box, on its floor
    let (sx, sz, _) = stall(c, 0);
    let f = crate::footing::at(sx, sz, Asker::Feet, Hint::NONE);
    assert!((f.y - (c.y() + FLOOR)).abs() < 0.05, "in the stall a foot stands at {:.2}, the floor is at {:.2}", f.y, c.y() + FLOOR);
    // put up again: nothing laid on the ground behind it
    s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().trim &= !RAMP_DOWN;
    for _ in 0..(RAMP_SECS * 60.0) as usize + 10 {
        s.step(&Input::default(), 1.0 / 60.0);
    }
    assert!(shut(car(&s, id)));
    let f = crate::footing::at(mid.x, mid.z, Asker::Feet, Hint::NONE);
    assert!((f.y - ground).abs() < 0.3, "with the ramp up a foot behind the box stands at {:.2}", f.y);
}

/// How it goes on a straight, against the van: its top speed, the seconds to 30 mph, the metres
/// to stop from it, and the tightest circle at a crawl (printed: the numbers its feel is set by).
#[test]
fn it_drives_as_a_heavy_lorry() {
    let run = |kind: CarKind| {
        let dt = 1.0 / 60.0;
        // (on its own, on flat ground: what the drive function does with it, not the town)
        let mut c = Car { kind, hp: kind.spec().hp, ..Default::default() };
        let step = |c: &mut Car, th: f32, steer: f32, vf: f32| -> f32 {
            c.steer = steer;
            if kind == CarKind::Horsebox {
                drive(c, th, vf, 0.0, false, dt).0
            } else {
                // (the van as `car_physics` has a car)
                let sp = kind.spec();
                let mut vf = vf;
                if th > 0.0 && vf < sp.max {
                    vf += th * sp.acc * dt;
                } else if th < 0.0 && vf > 1.0 {
                    vf += th * 30.0 * dt;
                }
                vf -= vf * if th == 0.0 { 0.7 } else { 0.25 } * dt;
                let sf = (vf / 7.0).clamp(-1.0, 1.0) / (1.0 + vf.abs() / 45.0);
                c.yaw_rate = steer * 2.4 * sf;
                vf
            }
        };
        let (mut v, mut t, mut to30) = (0.0f32, 0.0f32, 0.0f32);
        while t < 60.0 {
            v = step(&mut c, 1.0, 0.0, v);
            t += dt;
            if to30 == 0.0 && v >= 13.4 {
                to30 = t;
            }
        }
        let top = v;
        let (mut v, mut stop) = (13.4f32, 0.0f32);
        while v > 0.05 {
            v = step(&mut c, -1.0, 0.0, v);
            stop += v * dt;
        }
        step(&mut c, 0.2, 1.0, 2.0);
        let r = 2.0 / c.yaw_rate.abs();
        step(&mut c, 0.2, 1.0, 13.4);
        let r30 = 13.4 / c.yaw_rate.abs();
        (top, to30, stop, r, r30)
    };
    let hb = run(CarKind::Horsebox);
    let van = run(CarKind::Van);
    println!("            top m/s   0-30 mph s   stop from 30 m   circle at a crawl m   at 30 mph m");
    for (name, (top, to30, stop, r, r30)) in [("horsebox", hb), ("van", van)] {
        println!("{name:10}  {top:7.1}   {to30:10.1}   {stop:14.1}   {r:19.1}   {r30:11.1}");
    }
    assert!(hb.0 < van.0 && hb.0 > 15.0, "top speed {:.1}", hb.0);
    assert!(hb.1 > 1.5 * van.1, "to 30 mph in {:.1} s, the van {:.1}", hb.1, van.1);
    assert!(hb.2 > 1.8 * van.2, "stops from 30 mph in {:.1} m, the van {:.1}", hb.2, van.2);
    assert!(hb.3 > 2.0 * van.3 && hb.3 < 9.0, "turns at a crawl in {:.1} m, the van {:.1}", hb.3, van.3);
}

/// A horse led to the box walks up the ramp into a free stall: the way is lined up behind the
/// ramp on the stall's line, its points on the ramp are over it, and the two stalls are apart.
#[test]
fn the_way_up_the_ramp_is_on_the_stalls_line() {
    let mut s = Sim::new(3);
    let id = stood(&mut s, -80.0, -92.0, 0.7);
    s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().tip = 1.0;
    let c = car(&s, id);
    for (k, from) in [(0, c.local(-6.0, 3.0)), (1, c.local(5.0, -14.0)), (1, c.local(0.5, 9.0))] {
        let way = load_way(c, k, from);
        let last = *way.last().unwrap();
        let (sx, sz, _) = stall(c, k);
        assert!((last.0 - sx).hypot(last.1 - sz) < 0.01);
        // the last three: onto the ramp, up it, in: on the stall's line
        for p in &way[way.len() - 3..] {
            let (r, _) = c.to_local(p.0, p.1);
            assert!((r - STALLS[k].1).abs() < 0.01, "a point {r:.2} m to its right");
        }
        assert!(on_ramp(c, way[way.len() - 3].0, way[way.len() - 3].1), "the point at the ramp's foot is not on the ramp");
        // nothing of the way before the ramp's foot goes through the box (it goes round)
        let before: Vec<(f32, f32)> = std::iter::once(from).chain(way[..way.len() - 2].iter().map(|p| (p.0, p.1))).collect();
        for w in before.windows(2) {
            for i in 0..=40 {
                let f = i as f32 / 40.0;
                let (r, a) = c.to_local(w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f);
                assert!(!(a.abs() < SPEC.len / 2.0 + 0.3 && r.abs() < SPEC.w / 2.0 + 0.3), "the way from {from:?} goes through the box at ({r:.1}, {a:.1})");
            }
        }
        assert!(serving(s.cars(), last.0, last.1).is_some());
    }
}

/// The scene's road (09): from Gill Head down to The Green, up Garth Road past Number 14, and on
/// up the moor to the camp at Raven Gill, driven as a player drives it (slowing for the bends,
/// steered for a point ahead): it gets there, nothing stops or knocks it, and it keeps near its
/// lane. Printed with the time each leg takes (`RIDE_TRACE=1` prints the way every 100 m).
#[test]
fn the_horsebox_is_driven_from_gill_head_to_the_camp() {
    let n = roads::net();
    let at = |name: &str| {
        let sp = crate::roads::named::find(name).unwrap_or_else(|| panic!("no place {name}"));
        n.nearest_junction(sp.cx, sp.cz)
    };
    let (farm, green, n14) = (at("Gill Head Farm"), at("The Green"), at("Number 14 Garth Road"));
    let (_, lane) = crate::ride_on::ways();
    let gate = *lane.first().expect("no lane to the camp");
    let legs: [(&str, Vec<u32>); 4] = [
        ("Gill Head to The Green", crate::ride_on::shortest(farm, green).unwrap_or_default()),
        ("The Green to Number 14", crate::ride_on::shortest(green, n14).unwrap_or_default()),
        ("Number 14 to the gate", crate::ride_on::shortest(n14, gate).unwrap_or_default()),
        ("down the lane to the camp", lane.clone()),
    ];
    let mut bad = vec![];
    for (name, nodes) in legs {
        assert!(nodes.len() >= 2, "{name}: no way by road");
        let pts = crate::ride_on::line(&nodes);
        let r = drive_line(&pts, 600.0);
        println!("{name:28} {:6.0} m  {:5.0} s  {:4.1} m off the line at worst{}", r.0, r.1, r.2, if r.3.is_empty() { String::new() } else { format!("\n    {}", r.3.join("\n    ")) });
        if !r.4 || r.3.iter().any(|e| e.starts_with("knock")) {
            bad.push(format!("{name}: {}", r.3.join("; ")));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Drives a horsebox along `pts`: (metres, seconds, furthest off the line, what it met, got there).
fn drive_line(pts: &[P], limit: f32) -> (f32, f32, f32, Vec<String>, bool) {
    // (a lorry keeps out from the kerb, half a metre nearer the crown than a car's lane)
    let pts: Vec<P> = (0..pts.len())
        .map(|i| {
            let d = sub(pts[(i + 1).min(pts.len() - 1)], pts[i.saturating_sub(1)]);
            let l = d[0].hypot(d[1]).max(1e-3);
            [pts[i][0] - d[1] / l * 0.5, pts[i][1] + d[0] / l * 0.5]
        })
        .collect();
    let pts = &pts[..];
    let mut s = Sim::new(11);
    let p0 = pts[0];
    let aim = sub(pts[2], p0);
    let id = stood(&mut s, p0[0], p0[1], aim[0].atan2(aim[1]));
    let c = s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap();
    c.driver = Driver::Player;
    c.hb = false;
    s.rig().him.car = Some(id);
    let cum = roads::cumlen(pts);
    let total = *cum.last().unwrap();
    let (mut k, mut slow_t, mut secs, mut off, mut v_was, mut next) = (0usize, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut ev: Vec<String> = vec![];
    let dt = 1.0 / 60.0;
    let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    let name_at = |x: f32, z: f32| roads::net().nearest(x, z, 30.0).map(|h| roads::net().name(h.edge).to_string()).unwrap_or_default();
    while secs < limit {
        let c = car(&s, id);
        let (x, z, h, v) = (c.x, c.z, c.h, c.fwd());
        while k + 1 < pts.len() && dist(pts[k + 1], [x, z]) <= dist(pts[k], [x, z]) {
            k += 1;
        }
        let here = cum[k];
        if total - here < 4.0 {
            return (here, secs, off, ev, true);
        }
        let d = roads::seg_dist([x, z], pts[k.saturating_sub(1)], pts[(k + 1).min(pts.len() - 1)]).0.min(dist(pts[k], [x, z]));
        off = off.max(d);
        let ahead = |m: f32| {
            let mut j = k;
            while j + 1 < pts.len() && cum[j] - here < m {
                j += 1;
            }
            pts[j]
        };
        // (steered for a point ahead on the line, the curve to it as tight as it will go at
        // this speed: `turn_r`)
        let look = 6.0 + v.abs() * 0.45;
        let t = sub(ahead(look), [x, z]);
        let err = wrap(t[0].atan2(t[1]) - h);
        let steer = (2.0 * err.sin() / look * turn_r(v)).clamp(-1.0, 1.0);
        // the bend ahead, as a lorry driver slows for it
        let bend = (0..4).map(|i| {
            let a = sub(ahead(10.0 + 10.0 * i as f32), ahead(4.0 + 10.0 * i as f32));
            wrap(a[0].atan2(a[1]) - h).abs()
        });
        let bend = bend.fold(0.0f32, f32::max);
        let want = if bend > 1.0 { 4.0 } else if bend > 0.6 { 6.5 } else if bend > 0.3 { 10.0 } else { 15.0 };
        let th = ((want - v) * 0.6).clamp(-1.0, 1.0);
        if v_was - v > 1.5 {
            let near: Vec<String> = s.world().solids_near(x, z, 5.0);
            ev.push(format!("knock: {v_was:.1} to {v:.1} m/s at ({x:.0}, {z:.0}) h {h:.2} on {}, bend {bend:.2}, {:.1} m off; {near:?}", name_at(x, z), d));
        }
        if d > 3.0 && (secs * 60.0) as u32 % 120 == 0 {
            ev.push(format!("{d:.1} m off the line at ({x:.0}, {z:.0}) on {}", name_at(x, z)));
        }
        slow_t = if v < 0.8 && secs > 4.0 { slow_t + dt } else { 0.0 };
        if slow_t > 5.0 {
            ev.push(format!("stuck at ({x:.0}, {z:.0}) on {}, {:.0} m along", name_at(x, z), here));
            return (here, secs, off, ev, false);
        }
        if here >= next {
            if std::env::var("RIDE_TRACE").is_ok() {
                println!("  {:5.0} m  {:6.1} s  ({x:7.1}, {z:7.1})  {v:4.1} m/s  {}", here, secs, name_at(x, z));
            }
            next += 100.0;
        }
        v_was = v;
        s.rig().vehicles.retain(|c| c.id == id);
        s.rig().people.clear();
        let inp = Input { fwd: th, strafe: -steer, ..Default::default() };
        s.step(&inp, dt);
        secs += dt;
    }
    ev.push("out of time".into());
    let here = cum[k];
    (here, secs, off, ev, false)
}

/// The model's glass is its windows only (the game finds glass by a pane's twin a few millimetres
/// behind it, `meshgen::split_glass`: a capping laid that far off a panel made half the box's side
/// see-through): the windscreen and the stalls' windows, both faces, and nothing of the box's sides.
#[test]
fn only_the_windows_of_the_model_are_glass() {
    let models = crate::meshgen::car_models(CarKind::Horsebox as usize);
    let body = models.iter().find(|m| m.name == "body").expect("no body");
    let (_, glass) = crate::meshgen::split_glass(&body.geo, body.pivot);
    let area: f32 = glass.t.iter().map(|t| (glass.v[t.0[1] as usize].position - glass.v[t.0[0] as usize].position).cross(&(glass.v[t.0[2] as usize].position - glass.v[t.0[0] as usize].position)).norm() * 0.5).sum();
    println!("horsebox body glass {area:.2} m2 in {} triangles", glass.t.len());
    assert!((2.0..7.0).contains(&area), "the body's glass is {area:.2} m2");
    // (none of it in the box but its windows)
    for t in &glass.t {
        for i in t.0 {
            let p = glass.v[i as usize].position;
            assert!(p.x > 3.0 || (p.y > 2.05 && p.y < 2.65), "glass in the box at {p:?}");
        }
    }
}

/// How near the edge of a step a hoof is not measured, metres.
const EDGE: f32 = 0.05;

/// A cob (and a smaller mare) led up the ramp into each stall and down it again as `animals.rs`
/// leads one (its way, its paces, slowing for the last point), from several places in its
/// stride, posed as the game poses it; every hoof held down (`Hooves::down`) on the ramp or the
/// box's floor and the furthest it stood off them (`footing::lay` is what the hooves stand on).
/// Printed: the worst, and where.
fn led_up_and_down(rule: bool) -> (u32, f32, String, f32, String) {
    use crate::beasts::{animate_horse, build_horse, rig_surf, HorseAnim};
    let mut s = Sim::new(3);
    let id = stood(&mut s, -80.0, -92.0, 0.4);
    s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().trim |= RAMP_DOWN;
    for _ in 0..(RAMP_SECS * 60.0) as usize + 10 {
        s.step(&Input::default(), 1.0 / 60.0);
    }
    let c = car(&s, id);
    assert!(ramp_down(c));
    crate::compare::set(crate::compare::Rule::Haunch, rule);
    let surf = rig_surf(crate::meshgen::horse_models());
    let dt = 1.0 / 60.0;
    let laid = lays(c);
    let (mut sink, mut float, mut on, mut off) = (0.0f32, 0.0f32, 0u32, 0u32);
    let (mut sink_at, mut float_at) = (String::new(), String::new());
    for (stall, scale) in [(0, 1.0f32), (1, 0.93)] {
        for phase in 0..8 {
            let mut scene = crate::gfx::Scene::new();
            let mut g = build_horse(&mut scene, 0, crate::coats::Marks::NONE, &surf, scale, 5.0, None);
            let start = c.local(-12.0 + phase as f32 * 0.37, -11.0);
            let up = load_way(c, stall, start);
            let ((sx, sz, sh), down) = unload_way(c, stall, c.local(-9.0, -16.0));
            // (up, stood a moment in the stall, turned, and down)
            let (mut x, mut z, mut h, mut v, mut stride) = (start.0, start.1, c.h, 0.0f32, phase as f32 * 0.125);
            // (the hooves and where the horse was the frame before: a hoof is down if it has not
            // moved while the horse has, as the game's measure has it, `render/traps.rs`)
            let mut was: Option<([V3; 4], f32, f32)> = None;
            let mut t = 0.0;
            for (leg, way) in [(0, up), (1, down)] {
                if leg == 1 {
                    (x, z, h, v) = (sx, sz, sh, 0.0);
                    was = None;
                }
                let mut k = 0;
                let t0 = t;
                while k < way.len() && t - t0 < 60.0 {
                    let (tx, tz, pace) = way[k];
                    let last = k + 1 == way.len();
                    let (dx, dz) = (tx - x, tz - z);
                    let d = dx.hypot(dz);
                    if d < if last { 0.12 } else { 0.45 } {
                        k += 1;
                        continue;
                    }
                    let err = crate::math::wrap_angle(dx.atan2(dz) - h);
                    h += err.clamp(-1.6 * dt, 1.6 * dt);
                    let top = if err.abs() > 0.6 { 0.45 } else { pace };
                    let top = if last { top.min(0.3 + d * 1.2) } else { top };
                    v += (top - v).clamp(-3.0 * dt, 1.5 * dt);
                    x += h.sin() * v * dt;
                    z += h.cos() * v * dt;
                    let len = crate::sim::horse_stride(v);
                    stride += v * dt / len;
                    t += dt;
                    let a = HorseAnim { x, z, level: crate::footing::Level::Ground, heading: h, speed: v, stride, stride_m: len, t, harness: false, turn: 0.0, feed: false, kept: 0.0, trot: false, tended: None };
                    let pts = animate_horse(&mut scene, &mut g, &a, dt);
                    if let Some((w, wx, wz)) = was.filter(|w| (x - w.1).hypot(z - w.2) > 0.002) {
                        let _ = (wx, wz);
                        for i in 0..4 {
                            let p = pts.hooves[i];
                            if (w[i] - p).norm() > 0.004 || !g.hooves.down[i] {
                                continue;
                            }
                            let Some(y) = laid.iter().rev().find_map(|l| l.y_at(p.x, p.z)) else { continue };
                            let (r, f) = c.to_local(p.x, p.z);
                            // (not one on the edge of the step at its head, its battens 3 cm over
                            // the floor; the foot, its face 10 cm over the road, is measured: the
                            // game's `ramp_sink` is)
                            if (f - HINGE_X).abs() < EDGE {
                                continue;
                            }
                            on += 1;
                            let feet = crate::footing::at(p.x, p.z, crate::footing::Asker::Feet, crate::footing::Hint::NONE).y;
                            let at = || format!("hoof {i} at ({r:.2}, {f:.2}) {}, stall {stall}, phase {phase}; laid {y:.3}, footing {feet:.3}, hoof {:.3}", if leg == 0 { "going up" } else { "coming down" }, p.y);
                            if y - p.y > sink {
                                sink = y - p.y;
                                sink_at = at();
                            }
                            if (p.y - y).abs() > 0.03 {
                                off += 1;
                            }
                            if p.y - y > float {
                                float = p.y - y;
                                float_at = at();
                            }
                        }
                    }
                    was = Some((pts.hooves, x, z));
                }
                assert_eq!(k, way.len(), "the cob did not get along its way");
            }
        }
    }
    crate::compare::set(crate::compare::Rule::Haunch, true);
    println!("{off} of {on} more than 3 cm off it");
    (on, sink, sink_at, float, float_at)
}

/// Every hoof planted on the ramp or the box's floor is within 3 cm of it, going up and coming
/// down. Printed: the worst, and where, without the rule `haunch` (the hind end let down to a
/// hoof on the ramp: it stood 19 cm off the top of it) and with it.
#[test]
fn a_cob_led_up_the_ramp_has_its_hooves_on_it() {
    let (on, sink, sink_at, float, float_at) = led_up_and_down(false);
    println!("without the rule: {on} planted hooves on the ramp or floor; deepest into it {sink:.3} m ({sink_at}), furthest off it {float:.3} m ({float_at})");
    let (on, sink, sink_at, float, float_at) = led_up_and_down(true);
    println!("with it: {on} planted hooves on the ramp or floor; deepest into it {sink:.3} m ({sink_at}), furthest off it {float:.3} m ({float_at})");
    assert!(on > 600, "{on} planted hooves on the ramp");
    assert!(sink < 0.03 && float < 0.03, "a hoof {sink:.3} m into the ramp ({sink_at}) or {float:.3} m off it ({float_at})");
}
