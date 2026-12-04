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
/// through a road into the ground let down under it, or a lip where one road's surface ends
/// over another's. (It was 0.15, with lips of up to 0.43 let by.)
const STEP_MAX: f32 = 0.1;
/// The most it may step where it goes off the edge of what the roads lay onto the ground
/// beside (a sliver by the kerb at a roundabout's mouth, between the ring and the square end
/// of a road's strip): the ground lies this far under the roads at the most there.
const EDGE_MAX: f32 = 0.16;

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
///   it is at the carriageway's level, a kerb under the paving, and so through a dual
///   carriageway's reservation carried across a junction;
/// - on a bridge's span it is up on the deck, to the corners of a deck that crosses skew;
/// - its height changes by no more than `STEP_MAX` over what the road climbs from one half
///   metre to the next, and it leans no more than what is drawn slopes and a little.
///
/// But for one kind of place, counted, listed and kept few: where the ground itself stands
/// over the carriageway (at the end of the small bridge on Viaduct Road, where the ground is
/// let down no further) it stands on the ground, and may step onto it.
///
/// Nowhere else is there a step, drawn or not: roads that lie over each other are laid at one
/// height (`ground::meet`; `roads_that_lie_over_each_other_are_at_one_height`), so no road's
/// surface ends over another's with a lip. (There were 13 such lips of 0.17 to 0.43 m, and 26
/// places where a vehicle was carried between two roads laid as much as 1.75 m apart.)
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
    let (mut points, mut uneven, mut bare, mut island, mut paved_over) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut off_it: Vec<Odd> = vec![];
    let mut steps: Vec<Odd> = vec![];
    let mut lips: Vec<Odd> = vec![];
    let mut off_edge: Vec<Odd> = vec![];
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
                            // (off the edge of what is laid, or back on to it)
                            let edge = span.is_none() && (drawn.is_none() != wd.is_none());
                            if edge { &mut off_edge } else if lip { &mut lips } else { &mut steps }.push((y - w, q, e, o, fwd));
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
                    if span.is_none() && footing::at(q[0], q[1], Asker::Walker, Hint::NONE).y > drawn + TOL {
                        under_ground.push((off, q, e, o, fwd));
                        continue;
                    }
                    if off.abs() > TOL {
                        // paving laid over the carriageway here: the vehicle a kerb under it
                        let flat = laid(n, q[0], q[1], true).unwrap_or(drawn);
                        if span.is_none() && drawn - flat > 0.02 && drawn - flat < nodes::RESERVATION + SKIN + 0.005 && y > flat - 0.005 && off < TOL {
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
    println!("{uneven} by a kerb or a seam, {paved_over} under paving laid over the carriageway, {island} on a roundabout's island, {bare} where no road is laid");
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
    let ground_at = places(&under_ground);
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
    // a step only where the ground stands over the road, and no lip drawn anywhere
    let odd: Vec<P> = under_ground.iter().map(|o| o.1).collect();
    let (by_them, alone): (Vec<Odd>, Vec<Odd>) = steps.iter().partition(|s| odd.iter().any(|q| dist(*q, s.1) < 8.0));
    println!("{} steps in {} of those places, the biggest {:.2} m", by_them.len(), places(&by_them).len(), by_them.iter().map(|s| s.0.abs()).fold(0.0, f32::max));
    for pl in places(&by_them) {
        println!("  {:.0}, {:.0} ({}): {} steps, the biggest {:+.2}", pl.0[0], pl.0[1], name(pl.0), pl.1, pl.2);
    }
    println!("{} steps in {} places at a lip drawn in the carriageway, the biggest {:.2} m", lips.len(), places(&lips).len(), lips.iter().map(|s| s.0.abs()).fold(0.0, f32::max));
    for pl in places(&lips) {
        println!("  {:.0}, {:.0} ({}): {} steps, the biggest {:+.2}", pl.0[0], pl.0[1], name(pl.0), pl.1, pl.2);
    }
    println!("{} steps in {} places off the edge of what the roads lay, the biggest {:.2} m", off_edge.len(), places(&off_edge).len(), off_edge.iter().map(|s| s.0.abs()).fold(0.0, f32::max));
    for pl in places(&off_edge) {
        println!("  {:.0}, {:.0} ({}): {} steps, the biggest {:+.2}", pl.0[0], pl.0[1], name(pl.0), pl.1, pl.2);
    }
    assert!(off_edge.iter().all(|s| s.0.abs() < EDGE_MAX) && places(&off_edge).len() <= 6, "{} steps off the edge of what the roads lay: {:#?}", off_edge.len(), show(&off_edge));
    assert!(alone.is_empty(), "{} steps of more than {STEP_MAX} m in half a metre of road: {:#?}", alone.len(), show(&alone));
    assert!(lips.is_empty(), "{} lips drawn in a carriageway: {:#?}", lips.len(), show(&lips));
    let big: Vec<Odd> = by_them.iter().copied().filter(|s| s.0.abs() > 0.6 + STEP_MAX).collect();
    assert!(big.is_empty(), "{} steps of more than {} m where the ground stands over the road: {:#?}", big.len(), 0.6 + STEP_MAX, show(&big));
    // (leant across a lip or a step, as far as the vehicle is long, is leant as drawn)
    let leant: Vec<Odd> = leant.into_iter().filter(|l| !odd.iter().any(|q| dist(*q, l.1) < 8.0) && !lips.iter().chain(&steps).chain(&off_edge).any(|s| dist(s.1, l.1) < 4.0)).collect();
    assert!(leant.is_empty(), "{} points where a vehicle leans more than what is drawn slopes: {:#?}", leant.len(), show(&leant));
    // (the odd places are few, and no more than they were when this was written)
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

/// Every pair of roads whose carriageways lie over each other, and how far apart in height
/// they are laid there (`Ground::profile`): (points more than 5 cm apart, the worst, where, how
/// far along each). Along the strips of each road, a point every metre on its middle and by
/// each kerb, against every other road whose strips' carriageway the point is on. Not where
/// either is on a bridge over the other.
fn overlaps(n: &Net, gr: &ground::Ground) -> Vec<((u32, u32), (usize, f32, P, f32, f32))> {
    let mut pairs: std::collections::BTreeMap<(u32, u32), (usize, f32, P, f32, f32)> = Default::default();
    // the junction a point of an edge is in, short of its strip
    let zone = |ed: &roads::Edge, s: f32| if s < ed.ta { Some(ed.a) } else if s > ed.len - ed.tb { Some(ed.b) } else { None };
    for (e, ed) in n.edges.iter().enumerate() {
        let e = e as u32;
        if ed.class == Class::Path {
            continue;
        }
        let mut s = 0.0;
        while s <= ed.len {
            let (p, d) = ed.at(s);
            for o in [-(ed.class.half() - 0.2), 0.0, ed.class.half() - 0.2] {
                let q = add(p, mul(left(d), o));
                if gr.on_span(e, s) || gr.under_deck(e, s, q) {
                    continue;
                }
                let y = gr.profile(n, e, s);
                let mut near: Vec<(u32, f32, f32)> = vec![];
                n.segs_near(q[0], q[1], 16.0, |f, k| {
                    if f == e {
                        return;
                    }
                    let fd = &n.edges[f as usize];
                    let (dd, t) = crate::roads::seg_dist(q, fd.pts[k as usize], fd.pts[k as usize + 1]);
                    let sf = fd.cum[k as usize] + (fd.cum[k as usize + 1] - fd.cum[k as usize]) * t;
                    let past = (k == 0 && t <= 0.0) || (k as usize + 2 == fd.pts.len() && t >= 1.0);
                    if past || fd.class == Class::Path || dd >= fd.class.half() {
                        return;
                    }
                    match near.iter_mut().find(|v| v.0 == f) {
                        Some(v) if dd < v.1 => *v = (f, dd, sf),
                        Some(_) => {}
                        None => near.push((f, dd, sf)),
                    }
                });
                for (f, _, sf) in near {
                    let fd = &n.edges[f as usize];
                    if gr.on_span(f, sf) || gr.under_deck(f, sf, q) {
                        continue;
                    }
                    // (not inside a junction: the surface there is the junction's own, from
                    // its middle to each road's end, and neither road's line; the roads are
                    // driven through it in `wheels_stand_on_the_roads_as_they_are_drawn`)
                    if zone(ed, s).is_some() || zone(fd, sf).is_some() {
                        continue;
                    }
                    let diff = y - gr.profile(n, f, sf);
                    let v = pairs.entry((e.min(f), e.max(f))).or_insert((0, 0.0, q, s, sf));
                    if diff.abs() > 0.05 {
                        v.0 += 1;
                    }
                    if diff.abs() > v.1.abs() {
                        *v = (v.0, if e < f { diff } else { -diff }, q, if e < f { s } else { sf }, if e < f { sf } else { s });
                    }
                }
            }
            s += 1.0;
        }
    }
    let mut v: Vec<_> = pairs.into_iter().collect();
    v.sort_by(|a, b| b.1 .1.abs().total_cmp(&a.1 .1.abs()));
    v
}

/// How far apart in height two roads may be laid where their carriageways lie over each other.
/// Each is level across, so two that cross at an angle on a slope cannot agree to the
/// millimetre over the whole of what they share.
const MEET: f32 = 0.1;

/// Roads that join are laid at one height: wherever the carriageways of two roads lie over each
/// other (`overlaps`: two that leave a junction at a narrow angle, one that runs along beside
/// another) the two are within `MEET` of each other. (They were as much as 1.5 m apart, at 12 pairs of roads by their
/// strips alone: the track drawn along South Road a bank above it, the bypass's slip roads.)
/// And round every corner of every junction the kerb from the one road's end to the next's is
/// no wall: it climbs no more than 1 in 3.
#[test]
fn roads_that_lie_over_each_other_are_at_one_height() {
    let n = roads::net();
    let gr = ground::ground();
    let all = overlaps(n, gr);
    let show = |v: &((u32, u32), (usize, f32, P, f32, f32))| {
        let ((e, f), (k, diff, q, s, sf)) = *v;
        let (a, b) = (&n.edges[e as usize], &n.edges[f as usize]);
        format!("{diff:+.2} at {:.0}, {:.0} ({k} points over 5 cm): {} ({:?}, {s:.0} m along its {:.0}) and {} ({:?}, {sf:.0} m along its {:.0})", q[0], q[1], n.name(e), a.class, a.len, n.name(f), b.class, b.len)
    };
    println!("{} pairs of roads lie over each other; the furthest apart:", all.len());
    for v in all.iter().take(12) {
        println!("  {}", show(v));
    }
    let apart: Vec<String> = all.iter().filter(|v| v.1 .1.abs() > MEET).map(show).collect();
    assert!(all.len() > 40, "{} pairs", all.len());
    assert!(apart.is_empty(), "{} pairs of roads are laid more than {MEET} m apart where one lies over the other: {apart:#?}", apart.len());
    // the corners: from each road's end to the next's, by the length of the kerb between
    let mut steep: Vec<(f32, String)> = vec![];
    let mut corners = 0;
    for (ni, nd) in n.nodes.iter().enumerate() {
        let rim = n.junction_rim(ni as u32);
        const PER: usize = 1 + roads::KERB_ARC + 3;
        if nd.r > 0.0 || rim.is_empty() || rim.len() != nd.out.len() * PER {
            continue;
        }
        let round = n.round(ni as u32);
        let ends: Vec<f32> = round.iter().map(|&(e, at_b)| { let ed = &n.edges[e as usize]; gr.profile(n, e, if at_b { ed.len - ed.tb } else { ed.ta }) }).collect();
        for k in 0..ends.len() {
            let kerb = &rim[k * PER + 1..(k + 1) * PER];
            let len = roads::cumlen(kerb).last().copied().unwrap_or(0.0);
            let rise = (ends[(k + 1) % ends.len()] - ends[k]).abs();
            corners += 1;
            // (a kerb of no length: the two ends are one point, or the roads run on into each other)
            if len > 0.5 && rise / len > 1.0 / 3.0 {
                steep.push((rise / len, format!("{rise:.2} m in {len:.1} m of kerb at {:.0}, {:.0} between {} and {}", nd.x, nd.z, n.name(round[k].0), n.name(round[(k + 1) % ends.len()].0))));
            }
        }
    }
    steep.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{corners} corners, {} of them steeper than 1 in 3: {:#?}", steep.len(), steep.iter().take(20).map(|s| &s.1).collect::<Vec<_>>());
    assert!(corners > 1_000 && steep.is_empty(), "{corners} corners, {} with a kerb steeper than 1 in 3", steep.len());
}

/// Prints everything the roads lay over each of the points in `AT` (`x,z;x,z`) and 0.5 m either
/// side of it east and south: each junction's triangles there and each road's strip.
#[test]
#[ignore]
fn laid_at() {
    let n = roads::net();
    let gr = ground::ground();
    for p in std::env::var("AT").unwrap_or_default().split(';').filter(|s| !s.is_empty()) {
        let v: Vec<f32> = p.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        let [x0, z0] = v[..] else { continue };
        for (dx, dz) in [(0.0, 0.0), (-0.5, 0.0), (0.5, 0.0), (0.0, -0.5), (0.0, 0.5)] {
            let (x, z) = (x0 + dx, z0 + dz);
            println!("== {x:.1},{z:.1}: wheels {:?}, feet {:?}, ground {:.2}", laid(n, x, z, true), laid(n, x, z, false), ground_y(x, z));
            for ni in n.nodes_in(x - JUNCTION_REACH, z - JUNCTION_REACH, x + JUNCTION_REACH, z + JUNCTION_REACH) {
                let t = junction_tops(ni);
                for (k, [a, b, c]) in t.tris.iter().enumerate() {
                    let det = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
                    let s = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / det;
                    let u = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / det;
                    if s >= -1e-4 && u >= -1e-4 && s + u <= 1.0 + 1e-4 {
                        println!("    node {ni}: {:.2} (kerb {:?}) in ({:.1},{:.1},{:.2}) ({:.1},{:.1},{:.2}) ({:.1},{:.1},{:.2})", a.y + (b.y - a.y) * s + (c.y - a.y) * u, t.kerb[k], a.x, a.z, a.y, b.x, b.z, b.y, c.x, c.z, c.y);
                    }
                }
            }
            n.segs_near(x, z, 22.0, |e, k| {
                let ed = &n.edges[e as usize];
                let (d, t) = crate::roads::seg_dist([x, z], ed.pts[k as usize], ed.pts[k as usize + 1]);
                if d < ed.class.corridor() + 1.0 {
                    let s = ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * t;
                    println!("    e{e} {} ({:?}): {d:.1} off at s {s:.1} (t {t:.2}), strip {:?}, profile {:.2}", n.name(e), ed.class, strip(n, e), gr.profile(n, e, s));
                }
            });
        }
    }
}

/// Prints the junctions near the points in `AT` (`x,z;x,z`): their roads, trims and heights.
#[test]
#[ignore]
fn junctions_near() {
    let n = roads::net();
    let gr = ground::ground();
    for p in std::env::var("AT").unwrap_or_default().split(';').filter(|s| !s.is_empty()) {
        let v: Vec<f32> = p.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        let [x, z] = v[..] else { continue };
        println!("== {x:.0},{z:.0}: laid {:?}, ground {:.2}", laid(n, x, z, true), ground_y(x, z));
        for ni in n.nodes_in(x - 45.0, z - 45.0, x + 45.0, z + 45.0) {
            let nd = &n.nodes[ni as usize];
            println!("  node {ni} {:?} r {:.1} at {:.1},{:.1}: y {:.2}, mid {:.2}", nd.kind, nd.r, nd.x, nd.z, gr.node_y[ni as usize], gr.node_mid[ni as usize]);
            for &(e, at_b) in &nd.out {
                let ed = &n.edges[e as usize];
                let (t, m) = if at_b { (ed.tb, ed.mb) } else { (ed.ta, ed.ma) };
                let at = |s: f32| if at_b { ed.len - s } else { s };
                let d = ed.at(at(t + 1.0)).1;
                let d = if at_b { mul(d, -1.0) } else { d };
                println!(
                    "    e{e} {} ({:?}{}{}) len {:.0}, trim {t:.1} mouth {m:.1}, leaves {:.0} deg; y at 0 {:.2}, trim {:.2}, +10 {:.2}, +20 {:.2}, +40 {:.2}, +80 {:.2}",
                    n.name(e), ed.class, if ed.gen { " gen" } else { "" }, if ed.oneway { " oneway" } else { "" },
                    ed.len, d[1].atan2(d[0]).to_degrees(), gr.profile(n, e, at(0.0)), gr.profile(n, e, at(t)),
                    gr.profile(n, e, at(t + 10.0)), gr.profile(n, e, at(t + 20.0)), gr.profile(n, e, at(t + 40.0)),
                    gr.profile(n, e, at(t + 80.0))
                );
            }
        }
    }
}
