//! What vehicles stand on, against what is drawn: the vehicles' counterpart of
//! `tests::feet_stand_on_the_roads_as_they_are_drawn` (which also holds `footing`'s `Asker::Wheel` to the
//! tarmac's own triangles, tile by tile). Here every road is driven along.
use crate::footing::{self, Asker, Hint};
use super::*;
use crate::roads::signals::crossings;

/// How far a vehicle may stand off the carriageway drawn under it: the deck of a bridge is
/// taken level across at its centre line's height, and a strip's two triangles part from its
/// line by a centimetre or two on a bend that climbs.
const TOL: f32 = 0.05;
/// The most a vehicle's height may change in half a metre along a road, over what the road
/// itself climbs in it. More is a step: a fall off the deck of a bridge into what it crosses,
/// or through a road into the ground let down under it.
const STEP_MAX: f32 = 0.15;

/// One thing a road is carried over or across: how many points of the drive were on it, and
/// the worst a vehicle stood off what is drawn there.
#[derive(Default, Clone, Copy)]
struct Seen {
    points: usize,
    worst: f32,
}

impl Seen {
    fn see(&mut self, off: f32) {
        self.points += 1;
        if off.abs() > self.worst.abs() {
            self.worst = off;
        }
    }
}

/// A point of the drive that is not as the rest: how far off (or how big a step), where, on
/// which road, which line of it, which way.
type Odd = (f32, P, u32, f32, bool);

/// The odd points by place (within 60 m of the first of each): where, how many, the worst.
fn places(v: &[Odd]) -> Vec<(P, usize, f32)> {
    let mut out: Vec<(P, usize, f32)> = vec![];
    for o in v {
        match out.iter_mut().find(|pl| dist(pl.0, o.1) < 60.0) {
            Some(pl) => {
                pl.1 += 1;
                if o.0.abs() > pl.2.abs() {
                    pl.2 = o.0;
                }
            }
            None => out.push((o.1, 1, o.0)),
        }
    }
    out.sort_by(|a, b| b.2.abs().total_cmp(&a.2.abs()));
    out
}

/// A vehicle stands on the carriageway as it is drawn, everywhere a road goes. Every road,
/// alley and track (not the footpaths) is driven from end to end, both ways, every half metre, along its middle and
/// four more lines out to 0.3 m short of each kerb (either side of a dual carriageway's
/// reservation), the level carried as a car carries it (`footing::Level`). At every point:
///
/// - the height it stands at (`footing`'s `Asker::Wheel`) is the carriageway's as the tile draws it there
///   (`road_top`; on a bridge's span over a road or the railway, where the deck is not what is
///   stood on from below, the deck's own strip) to `TOL`, wherever what is drawn has no step
///   within 20 cm; under paving laid over the carriageway's edge (a corner's, the next road's)
///   it is at the carriageway's level, a kerb under the paving;
/// - on a bridge's span it is up on the deck, to the corners of a deck that crosses skew;
/// - its height changes by no more than `STEP_MAX` over what the road climbs from one half
///   metre to the next, and it leans no more than what is drawn slopes and a little.
///
/// But for two kinds of place, each counted, listed and kept few. Where two roads are laid one
/// over the other far apart in height (more than `WHEELS_OFF` from the ground graded between
/// them: the bypass's slip roads, lanes along South Road a bank above it) a vehicle keeps
/// within `WHEELS_OFF` of the smooth way between them, and may step by twice that where the
/// one road's surface ends over the other's. And where the ground itself stands over the
/// carriageway (at the end of the small bridge on Viaduct Road, where the ground is let down
/// no further) it stands on the ground. A third is a step that is drawn: a lip in the
/// carriageway where one road's surface ends over another's as they meet on a slope, which a
/// vehicle goes up or down as it is drawn (never as much as twice `WHEELS_OFF`); and so is the
/// step off the end of a road that is kerbed across, down its kerb to the ground, which a
/// vehicle goes down as whoever is on foot does (counted).
///
/// Every level crossing, bridge over a road or the railway, viaduct and small bridge over a
/// beck is among the points, each driven over on all five lines.
///
/// (The bypass's bridge over the Skelby and Moors Line crosses it at 36 degrees: its deck was
/// taken to end square to the bypass, so a car in the outside of either carriageway came off
/// the end of it over the cutting and went down 7 m onto the line. And a car stood on the
/// ground, which is let down as much as 0.6 m under the roads where they meet on a slope.)
#[test]
fn wheels_stand_on_the_roads_as_they_are_drawn() {
    let n = roads::net();
    let gr = ground::ground();
    let t0 = std::time::Instant::now();
    let (mut points, mut uneven, mut bare, mut island, mut paved_over, mut off_the_end) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut off_it: Vec<Odd> = vec![];
    let mut steps: Vec<Odd> = vec![];
    let mut lips: Vec<Odd> = vec![];
    let mut apart: Vec<Odd> = vec![];
    let mut under_ground: Vec<Odd> = vec![];
    let mut leant: Vec<Odd> = vec![];
    let mut down: Vec<(P, u32, f32)> = vec![];
    let mut on_deck = vec![Seen::default(); gr.decks.len()];
    let mut on_beck = vec![Seen::default(); gr.spans.len()];
    let mut on_crossing = vec![Seen::default(); crossings().len()];
    let mut worst = 0.0f32;
    for (e, ed) in n.edges.iter().enumerate() {
        let e = e as u32;
        let c = ed.class;
        if c == Class::Path || ed.len < 1.0 {
            continue;
        }
        let reach = c.half() - 0.3;
        for k in -2i32..=2 {
            let o = reach * k as f32 / 2.0;
            if c.median() > 0.0 && o.abs() < c.median() + 0.3 {
                continue;
            }
            for fwd in [true, false] {
                let m = (ed.len * 2.0).floor() as usize;
                let mut upper = false;
                // (the height it stood at half a metre back, the road's there, what was drawn)
                let mut was: Option<(f32, f32, Option<f32>, P)> = None;
                for i in 0..=m {
                    let s = if fwd { i as f32 * 0.5 } else { ed.len - i as f32 * 0.5 };
                    let (p, d) = ed.at(s);
                    let q = add(p, mul(left(d), o));
                    let prof = gr.profile(n, e, s);
                    upper = footing::at(q[0], q[1], Asker::Wheel, Hint::was(upper.into(), was.map_or(prof, |w| w.0))).level == footing::Level::Upper;
                    let y = footing::at(q[0], q[1], Asker::Wheel, Hint::on(upper.into())).y;
                    points += 1;
                    // the span of a bridge over a road or the railway (all of it, to the corners
                    // of one that crosses skew): the vehicle is up on it, on the deck's strip
                    let span = gr.decks.iter().position(|dk| dk.e == e && !dk.viaduct && gr.under_deck(e, s, q));
                    let drawn = if span.is_some() {
                        if !upper {
                            down.push((q, e, o));
                        }
                        Some(prof + SKIN)
                    } else {
                        road_top(q[0], q[1]).1
                    };
                    // a step: where what is drawn steps as much (the end of one road's surface
                    // laid over another's where they meet on a slope), a lip
                    // (or, under paving laid over the carriageway, what is laid a kerb under it)
                    if let Some((w, wp, wd, wq)) = was {
                        if ((y - w) - (prof - wp)).abs() > STEP_MAX {
                            let flat = |q: P| laid(n, q[0], q[1], true);
                            let lip = drawn.zip(wd).is_some_and(|(d, wd)| ((d - wd) - (y - w)).abs() < 0.06) || (span.is_none() && flat(q).zip(flat(wq)).is_some_and(|(d, wd)| ((d - wd) - (y - w)).abs() < 0.06));
                            // (off the end of what is laid, down the kerb a road's end is
                            // kerbed across with, as anyone on foot steps down it)
                            let feet = |q: P| footing::at(q[0], q[1], Asker::Feet, Hint::NONE).y;
                            if drawn.is_some() != wd.is_some() && ((feet(q) - feet(wq)) - (y - w)).abs() < 0.06 {
                                off_the_end += 1;
                            } else {
                                if lip { &mut lips } else { &mut steps }.push((y - w, q, e, o, fwd));
                            }
                        }
                    }
                    was = Some((y, prof, drawn, q));
                    if span.is_none() && n.surface(q[0], q[1]).0 == Surface::Median {
                        // (a roundabout's island, where a road's line runs on to its middle)
                        island += 1;
                        continue;
                    }
                    let Some(drawn) = drawn else {
                        bare += 1;
                        continue;
                    };
                    let off = y - drawn;
                    if span.is_none() && wheels_off(q[0], q[1]).abs() > WHEELS_OFF {
                        apart.push((off, q, e, o, fwd));
                        continue;
                    }
                    if span.is_none() && footing::at(q[0], q[1], Asker::Walker, Hint::NONE).y > drawn + TOL {
                        under_ground.push((off, q, e, o, fwd));
                        continue;
                    }
                    if off.abs() > TOL {
                        // paving laid over the carriageway here: the vehicle a kerb under it
                        let flat = laid(n, q[0], q[1], true).unwrap_or(drawn);
                        if span.is_none() && drawn - flat > 0.02 && drawn - flat < crate::world::PAVE_Y + 0.005 && y > flat - 0.005 && off < TOL {
                            paved_over += 1;
                            continue;
                        }
                        // (by a kerb or at a seam either height will do)
                        let even = span.is_some() || [(0.2f32, 0.0f32), (-0.2, 0.0), (0.0, 0.2), (0.0, -0.2)].iter().all(|(dx, dz)| road_top(q[0] + dx, q[1] + dz).1.is_some_and(|t| (t - drawn).abs() < 0.03));
                        if !even {
                            uneven += 1;
                            continue;
                        }
                        off_it.push((off, q, e, o, fwd));
                    }
                    worst = worst.max(off.abs());
                    // (every 2 m: the slope of what is drawn, taken over the same 3 m each way as
                    // the vehicle's, a kerb in it or not; on a deck the road's own)
                    if i % 4 == 0 {
                        let lean = footing::at(q[0], q[1], Asker::Wheel, Hint::on(upper.into())).normal().y.clamp(-1.0, 1.0).acos().to_degrees();
                        let top = |dx: f32, dz: f32| road_top(q[0] + dx, q[1] + dz).1;
                        let slope = match (top(1.5, 0.0), top(-1.5, 0.0), top(0.0, 1.5), top(0.0, -1.5)) {
                            (Some(a), Some(b), Some(c), Some(d)) if span.is_none() => Some(nalgebra::Vector3::new((b - a) / 3.0, 1.0, (d - c) / 3.0).normalize().y.acos().to_degrees()),
                            _ if upper => Some(((gr.profile(n, e, s + 1.5) - gr.profile(n, e, s - 1.5)).abs() / 3.0).atan().to_degrees()),
                            _ => None,
                        };
                        if let Some(slope) = slope.filter(|slope| lean > slope + 5.0) {
                            leant.push((lean - slope, q, e, o, fwd));
                        }
                    }
                    if let Some(k) = gr.decks.iter().position(|dk| dk.e == e && (if dk.viaduct { (s - dk.s).abs() < dk.half } else { span.is_some() })) {
                        on_deck[k].see(off);
                    }
                    if let Some(k) = gr.spans.iter().position(|b| b.e == e && s >= b.s0 && s <= b.s1) {
                        on_beck[k].see(off);
                    }
                    if let Some(k) = crossings().iter().position(|x| x.e == e && (x.s - s).abs() < x.barrier_back()) {
                        on_crossing[k].see(off);
                    }
                }
            }
        }
    }
    let name = |p: P| n.nearest(p[0], p[1], 30.0).map_or("", |h| n.name(h.edge));
    println!("{points} points driven in {:?}: the worst stood {worst:.3} m off the carriageway drawn", t0.elapsed());
    println!("{uneven} by a kerb or a seam, {paved_over} under paving laid over the carriageway, {island} on a roundabout's island, {bare} where no road is laid, {off_the_end} steps off the kerbed end of a road");
    for (k, d) in gr.decks.iter().enumerate() {
        let what = if d.viaduct { "viaduct" } else if n.layout.rail_dist(d.at, 20.0) < 8.0 { "bridge over the railway" } else { "bridge over a road" };
        println!("{what}: {} at {:.0}, {:.0}: {} points, the worst {:+.3}", n.name(d.e), d.at[0], d.at[1], on_deck[k].points, on_deck[k].worst);
        assert!(on_deck[k].points > 100, "{what} at {:.0}, {:.0} not driven over", d.at[0], d.at[1]);
    }
    for (k, b) in gr.spans.iter().enumerate() {
        println!("bridge over a beck: {} at {:.0}, {:.0}: {} points, the worst {:+.3}", n.name(b.e), b.at[0], b.at[1], on_beck[k].points, on_beck[k].worst);
        assert!(on_beck[k].points > 50, "the bridge over a beck at {:.0}, {:.0} not driven over", b.at[0], b.at[1]);
    }
    for (k, x) in crossings().iter().enumerate() {
        println!("level crossing: {} at {:.0}, {:.0}: {} points, the worst {:+.3}", n.name(x.e), x.at[0], x.at[1], on_crossing[k].points, on_crossing[k].worst);
        assert!(on_crossing[k].points > 50, "the level crossing at {:.0}, {:.0} not driven over", x.at[0], x.at[1]);
    }
    assert!(gr.decks.len() >= 4 && gr.spans.len() >= 10 && crossings().len() >= 3, "{} decks, {} bridges over becks, {} level crossings", gr.decks.len(), gr.spans.len(), crossings().len());
    let (apart_at, ground_at) = (places(&apart), places(&under_ground));
    println!("{} points in {} places where two roads are laid one over the other far apart:", apart.len(), apart_at.len());
    for pl in &apart_at {
        println!("  {:.0}, {:.0} ({}): {} points, the worst {:+.2} off what is drawn on top", pl.0[0], pl.0[1], name(pl.0), pl.1, pl.2);
    }
    println!("{} points in {} places where the ground stands over the carriageway:", under_ground.len(), ground_at.len());
    for pl in &ground_at {
        println!("  {:.0}, {:.0} ({}): {} points, the ground {:+.2} over it", pl.0[0], pl.0[1], name(pl.0), pl.1, pl.2);
    }
    let show = |v: &[Odd]| -> Vec<String> {
        let mut v = v.to_vec();
        v.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        v.iter().take(25).map(|(off, q, e, o, fwd)| format!("{off:+.2} at {:.1}, {:.1} on {} ({:?}), {o:+.1} m off its middle, {}", q[0], q[1], n.name(*e), n.edges[*e as usize].class, if *fwd { "forwards" } else { "back" })).collect()
    };
    assert!(down.is_empty(), "{} points on a bridge's span where the vehicle is not on its deck: {:?}", down.len(), &down[..down.len().min(10)]);
    assert!(off_it.is_empty(), "{} points stood more than {TOL} m off the carriageway drawn: {:#?}", off_it.len(), show(&off_it));
    // a step only where one of two roads far apart ends over the other, or the ground stands
    // over the road, and no more than the two roads may be off the way between them
    let odd: Vec<P> = apart.iter().chain(&under_ground).map(|o| o.1).collect();
    let (by_them, alone): (Vec<Odd>, Vec<Odd>) = steps.iter().partition(|s| odd.iter().any(|q| dist(*q, s.1) < 8.0));
    println!("{} steps in {} of those places, the biggest {:.2} m", by_them.len(), places(&by_them).len(), by_them.iter().map(|s| s.0.abs()).fold(0.0, f32::max));
    for pl in places(&by_them) {
        println!("  {:.0}, {:.0} ({}): {} steps, the biggest {:+.2}", pl.0[0], pl.0[1], name(pl.0), pl.1, pl.2);
    }
    println!("{} steps in {} places at a lip drawn in the carriageway, the biggest {:.2} m", lips.len(), places(&lips).len(), lips.iter().map(|s| s.0.abs()).fold(0.0, f32::max));
    for pl in places(&lips) {
        println!("  {:.0}, {:.0} ({}): {} steps, the biggest {:+.2}", pl.0[0], pl.0[1], name(pl.0), pl.1, pl.2);
    }
    assert!(alone.is_empty(), "{} steps of more than {STEP_MAX} m in half a metre of road: {:#?}", alone.len(), show(&alone));
    assert!(lips.iter().all(|s| s.0.abs() < 2.0 * WHEELS_OFF) && places(&lips).len() <= 14, "{} lips: {:#?}", lips.len(), show(&lips));
    let big: Vec<Odd> = by_them.iter().copied().filter(|s| s.0.abs() > 2.0 * WHEELS_OFF + STEP_MAX).collect();
    assert!(big.is_empty(), "{} steps of more than {} m where two roads lie over each other: {:#?}", big.len(), 2.0 * WHEELS_OFF + STEP_MAX, show(&big));
    // (leant across a lip or a step, as far as the vehicle is long, is leant as drawn)
    let leant: Vec<Odd> = leant.into_iter().filter(|l| !odd.iter().any(|q| dist(*q, l.1) < 8.0) && !lips.iter().chain(&steps).any(|s| dist(s.1, l.1) < 4.0)).collect();
    assert!(leant.is_empty(), "{} points where a vehicle leans more than what is drawn slopes: {:#?}", leant.len(), show(&leant));
    // (the odd places are few, and no more than they were when this was written)
    assert!(apart.len() < 5_300 && apart_at.len() <= 28, "{} points in {} places where two roads lie far apart", apart.len(), apart_at.len());
    assert!(under_ground.len() < 200 && ground_at.len() <= 3, "{} points in {} places under the ground", under_ground.len(), ground_at.len());
    assert!(points > 4_000_000 && bare * 1000 < points && uneven * 1000 < points && paved_over * 500 < points, "{points} points, {bare} with no road laid, {uneven} by a kerb or a seam, {paved_over} under paving");
}

/// A bridge's deck is under a vehicle all the way across and to its corners: over the whole of
/// the way kept clear below it (`Ground::under_deck`), out to the parapets, there is a deck to
/// stand on (`ground::deck_y`) at the road's height, and the parapets hold a vehicle on it
/// (`ground::deck_keep`) from end to end. (The corners of a deck that crosses skew were left
/// out: the bypass over the Skelby and Moors Line.)
#[test]
fn a_bridges_deck_reaches_its_corners() {
    let n = roads::net();
    let gr = ground::ground();
    let mut seen = 0;
    for d in gr.decks.iter().filter(|d| !d.viaduct) {
        let ed = &n.edges[d.e as usize];
        let c = ed.class;
        let w = c.half() + c.verge();
        let (mut on, mut corners) = (0, 0);
        let mut s = d.s - d.half - 40.0;
        while s < d.s + d.half + 40.0 {
            let (p, dir) = ed.at(s);
            let mut o = -(w - 0.5);
            while o <= w - 0.5 {
                let q = add(p, mul(left(dir), o));
                if gr.under_deck(d.e, s, q) {
                    on += 1;
                    corners += ((s - d.s).abs() > d.half + 8.0) as usize;
                    let y = ground::deck_y(q[0], q[1]);
                    assert!(y.is_some_and(|y| (y - gr.profile(n, d.e, s)).abs() < 0.05), "{}: no deck under {:.1}, {:.1} ({:.1} m along from the crossing, {o:+.1} m off the middle): {y:?}", n.name(d.e), q[0], q[1], s - d.s);
                    assert!(y.unwrap() - ground::land(q[0], q[1]) > 3.0, "{}: the deck at {:.1}, {:.1} is not over anything", n.name(d.e), q[0], q[1]);
                    // a vehicle against the parapet is kept on the deck
                    if o.abs() > w - 0.6 {
                        let out = add(p, mul(left(dir), (w + 1.5f32).copysign(o)));
                        let (mut x, mut z) = (out[0], out[1]);
                        assert!(ground::deck_keep(&mut x, &mut z, 1.0).is_some(), "{}: no parapet by {:.1}, {:.1}", n.name(d.e), q[0], q[1]);
                        assert!(ground::deck_y(x, z).is_some(), "{}: pushed off the deck at {:.1}, {:.1}", n.name(d.e), x, z);
                    }
                }
                o += 0.5;
            }
            s += 0.5;
        }
        println!("{} at {:.0}, {:.0}: {on} points of its span, {corners} of them beyond where it was taken to end", n.name(d.e), d.at[0], d.at[1]);
        assert!(on > 500, "{on} points");
        seen += 1;
    }
    assert!(seen >= 3, "{seen} bridges");
}
