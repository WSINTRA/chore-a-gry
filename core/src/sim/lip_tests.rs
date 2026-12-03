//! A car driven over every place where the carriageway had a step in it: the 13 lips where one
//! road's surface ended over another's as they met on a slope, and the 26 places where two
//! roads were laid one over the other far apart in height (`map/src/roads/ground/meet.rs` lays
//! them at one height now). The roads themselves are held to it point by point in the map's
//! `town::graph::wheels`; this is the car.
use super::*;
use crate::footing::Level;
use crate::roads::{self, sub, Class};

/// Where the lips were, and where the roads lay far apart.
const PLACES: &[(f32, f32)] = &[
    (-1159.0, 413.0),
    (-2387.0, 963.0),
    (-81.0, 1868.0),
    (-321.0, -455.0),
    (-135.0, -732.0),
    (-41.0, 2495.0),
    (-3537.0, -5624.0),
    (-332.0, -391.0),
    (-2362.0, 213.0),
    (-706.0, 589.0),
    (-1145.0, -2901.0),
    (-3608.0, -601.0),
    (-116.0, -488.0),
    (-1176.0, 400.0),
    (-1071.0, 456.0),
    (-1129.0, 437.0),
    (-83.0, 1912.0),
    (-90.0, 1788.0),
    (-710.0, 588.0),
    (-55.0, 2142.0),
    (-2363.0, 993.0),
    (-83.0, 1848.0),
    (-640.0, 597.0),
    (-39.0, 2479.0),
    (-1703.0, -1051.0),
    (-1050.0, 581.0),
    (-317.0, -445.0),
    (-489.0, 288.0),
    (-1834.0, -1245.0),
    (-916.0, -1468.0),
    (-2361.0, 211.0),
    (-1861.0, 1163.0),
    (-841.0, -726.0),
    (-995.0, -2629.0),
    (-3852.0, 4575.0),
    (-603.0, -1410.0),
    (-922.0, 551.0),
];

/// How far either side of the place the car is driven, metres along the road.
const RUN: f32 = 45.0;
/// The most its height may change from one step to the next beyond what it changed in the step
/// before, at about 8 m/s (7 cm a step): the road's gradient changing takes a centimetre of
/// this at the sharpest; a lip took 17 to 43, and the roads laid apart as much as 175. (What
/// is left under it: seams of 5 to 8 cm at four of the places, where the surfaces of two
/// roads that leave a junction side by side part.)
const POP: f32 = 0.1;

/// A car is driven along the left-hand lane of every road within 25 m of each of those places,
/// each way, from `RUN` before the place to `RUN` beyond it (or the road's ends), by the
/// throttle and held to its lane by its heading. Step by step the height it stands at never
/// jumps, neither what is under its middle (`Car::footing`) nor the height it is drawn at, on
/// the kerbs under its four tyres (`Car::y`): no lip, no drop from one road onto the other, no
/// kerb in the carriageway. And it gets to
/// the end of every run (on Langrigg Road under the bypass it was stopped dead by the beam of
/// the reservation up on the bridge, a solid box with no underside).
#[test]
fn a_car_goes_over_every_former_lip_without_a_pop() {
    let n = roads::net();
    let (mut drives, mut steps) = (0, 0);
    let mut worst = (0.0f32, [0.0f32; 2], "");
    for &(px, pz) in PLACES {
        let mut near: Vec<(u32, f32, f32)> = vec![];
        n.segs_near(px, pz, 25.0, |e, k| {
            let ed = &n.edges[e as usize];
            let (d, t) = roads::seg_dist([px, pz], ed.pts[k as usize], ed.pts[k as usize + 1]);
            let s = ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * t;
            if ed.class == Class::Path || d > 25.0 {
                return;
            }
            match near.iter_mut().find(|v| v.0 == e) {
                Some(v) if d < v.1 => *v = (e, d, s),
                Some(_) => {}
                None => near.push((e, d, s)),
            }
        });
        assert!(!near.is_empty(), "no road by ({px}, {pz})");
        let mut s = Sim::new(7);
        for (e, _, s0) in near {
            let ed = &n.edges[e as usize];
            for fwd in [true, false] {
                let sign = if fwd { 1.0 } else { -1.0 };
                let (from, to) = ((s0 - sign * RUN).clamp(0.0, ed.len), (s0 + sign * RUN).clamp(0.0, ed.len));
                if (to - from).abs() < 15.0 {
                    continue;
                }
                let at = |along: f32| n.lane(e, along.clamp(0.0, ed.len), fwd).0;
                let p0 = at(from);
                let aim = sub(at(from + sign * 3.0), p0);
                s.cars.clear();
                s.humans.clear();
                s.props.clear();
                (s.player.x, s.player.z) = (p0[0], p0[1]);
                s.world.ensure(p0[0], p0[1], 10_000);
                s.absorb_fresh_cells();
                s.cars.clear();
                s.humans.clear();
                s.props.clear();
                let id = s.spawn_car(CarKind::Hatch, p0[0], p0[1], aim[0].atan2(aim[1]), 0xffffff);
                let c = s.cars.iter_mut().find(|c| c.id == id).unwrap();
                c.driver = Driver::Player;
                // (set off up on a bridge's deck, if that is where the road is)
                c.upper = footing::at(p0[0], p0[1], Asker::Wheel, Hint::on(Level::Upper)).level == Level::Upper;
                s.player.car = Some(id);
                let (mut was, mut climbed): (Option<f32>, Option<f32>) = (None, None);
                let (mut drawn_was, mut drawn_climbed): (Option<f32>, Option<f32>) = (None, None);
                let mut got = false;
                for _ in 0..120 * 40 {
                    let Some(c) = s.cars.iter_mut().find(|c| c.id == id) else { break };
                    let Some(hit) = n.nearest_where(c.x, c.z, 30.0, |k, _| k == e) else { break };
                    if (to - hit.s) * sign < 1.0 {
                        got = true;
                        break;
                    }
                    let aim = sub(at(hit.s + sign * 5.0), [c.x, c.z]);
                    c.h = aim[0].atan2(aim[1]);
                    let speed = c.vx.hypot(c.vz);
                    let y = c.footing().y;
                    if let Some(w) = was {
                        let up = y - w;
                        if let Some(before) = climbed {
                            if (up - before).abs() > worst.0.abs() {
                                worst = (up - before, [c.x, c.z], n.name(e));
                            }
                            assert!((up - before).abs() < POP, "on {} ({:?}) at ({:.1}, {:.1}), {} from ({px}, {pz}): the car went {:+.2} m in a step after {:+.2} in the one before", n.name(e), ed.class, c.x, c.z, if fwd { "forwards" } else { "back" }, up, before);
                        }
                        climbed = Some(up);
                    }
                    was = Some(y);
                    // (and as it is drawn, lifted by whatever kerb is under a tyre)
                    let drawn = c.y();
                    if let Some(w) = drawn_was {
                        let up = drawn - w;
                        if let Some(before) = drawn_climbed {
                            assert!(
                                (up - before).abs() < POP,
                                "on {} ({:?}) at ({:.1}, {:.1}), {} from ({px}, {pz}): the car as it is drawn went {:+.2} m in a step after {:+.2} in the one before (a kerb under a tyre: its lift {:?})",
                                n.name(e), ed.class, c.x, c.z, if fwd { "forwards" } else { "back" }, up, before,
                                c.lift()
                            );
                        }
                        drawn_climbed = Some(up);
                    }
                    drawn_was = Some(drawn);
                    s.cars.retain(|c| c.id == id);
                    s.humans.clear();
                    s.props.clear();
                    s.step(&Input { fwd: if speed < 8.0 { 1.0 } else { 0.0 }, ..Default::default() }, 1.0 / 120.0);
                    steps += 1;
                }
                let stood = s.cars.iter().find(|c| c.id == id).map(|c| (c.x, c.z, c.vx.hypot(c.vz), c.hp, c.upper));
                let solids = stood.map(|c| s.world.solids_near(c.0, c.1, 5.0));
                assert!(got, "the car never reached the end of its run on {} ({:?}) by ({px}, {pz}), {}: from {from:.0} to {to:.0} m along it, it stands at {stood:?} by {solids:?}", n.name(e), ed.class, if fwd { "forwards" } else { "back" });
                drives += 1;
            }
        }
    }
    println!("{drives} drives of {steps} steps over {} places; the sharpest change of height in a step {:+.3} m at ({:.1}, {:.1}) on {}", PLACES.len(), worst.0, worst.1[0], worst.1[1], worst.2);
    assert!(drives > 120, "{drives} drives");
}
