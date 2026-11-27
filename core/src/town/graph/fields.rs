//! The country: the fields, their hedges and walls, the woods and the flocks grazing them.
use super::*;

pub(in crate::town) const FIELD: f32 = 110.0;

pub(super) fn field_seed(i: i32, j: i32) -> P {
    let h = hash(i, j, 411);
    [(i as f32 + 0.15 + 0.7 * (h & 0xff) as f32 / 255.0) * FIELD, (j as f32 + 0.15 + 0.7 * ((h >> 8) & 0xff) as f32 / 255.0) * FIELD]
}

/// The field a point is in (fields are the cells of a jittered lattice of seeds, so no two are
/// the same shape) and how far the point is from its nearest boundary.
pub(crate) fn field_at(p: P) -> ((i32, i32), f32) {
    let (ci, cj) = ((p[0] / FIELD).floor() as i32, (p[1] / FIELD).floor() as i32);
    let mut seeds = [((0, 0), 0.0f32, [0.0f32, 0.0]); 25];
    let mut best = 0;
    for j in cj - 2..=cj + 2 {
        for i in ci - 2..=ci + 2 {
            let k = ((j - cj + 2) * 5 + i - ci + 2) as usize;
            let s = field_seed(i, j);
            seeds[k] = ((i, j), dist(s, p), s);
            if seeds[k].1 < seeds[best].1 {
                best = k;
            }
        }
    }
    // the distance to the nearest boundary: the bisector with whichever neighbour is nearest
    // across it (not always the second-nearest seed's, which put sheep inside the hedges in the
    // corners of a field)
    let b = seeds[best];
    let edge = seeds.iter().enumerate().filter(|(k, _)| *k != best).map(|(_, o)| (o.1 * o.1 - b.1 * b.1) / (2.0 * dist(b.2, o.2)).max(1.0)).fold(f32::MAX, f32::min);
    (b.0, edge)
}

pub(crate) fn field_land(id: (i32, i32)) -> Land {
    let s = field_seed(id.0, id.1);
    // on a hill, above its intake wall: the open hill (bracken, heather, the crag) is moor, its
    // wood a wood, whatever the plan's block says
    match hill_cover(s) {
        Some(Cover::Wood) => return Land::Wood,
        Some(Cover::Field) => return Land::Pasture,
        None => {}
        Some(_) => return Land::Moor,
    }
    let (ci, cj) = cell_of(s[0], s[1]);
    match land_of(ci, cj) {
        Land::Farm | Land::Beck => Land::Pasture,
        l => l,
    }
}

/// The outline of a field, each side tagged with the field beyond it.
pub(in crate::town) fn field_poly(id: (i32, i32)) -> Vec<(P, (i32, i32))> {
    let s = field_seed(id.0, id.1);
    let r = 2.2 * FIELD;
    let mut poly: Vec<(P, (i32, i32))> = vec![([s[0] - r, s[1] - r], id), ([s[0] + r, s[1] - r], id), ([s[0] + r, s[1] + r], id), ([s[0] - r, s[1] + r], id)];
    for j in id.1 - 2..=id.1 + 2 {
        for i in id.0 - 2..=id.0 + 2 {
            if (i, j) == id {
                continue;
            }
            let o = field_seed(i, j);
            // keep the side of the bisector nearer our seed
            let n = unit(sub(o, s));
            let c = dot(n, lerp(s, o, 0.5));
            let m = poly.len();
            let mut out = Vec::with_capacity(m + 2);
            for k in 0..m {
                let ((a, la), (b, _)) = (poly[k], poly[(k + 1) % m]);
                let (da, db) = (dot(n, a) - c, dot(n, b) - c);
                if da <= 0.0 {
                    out.push((a, la));
                }
                if (da <= 0.0) != (db <= 0.0) {
                    let x = lerp(a, b, da / (da - db));
                    // leaving the kept side: the cut runs along this neighbour's bisector
                    out.push((x, if da <= 0.0 { (i, j) } else { la }));
                }
            }
            poly = out;
            if poly.len() < 3 {
                return vec![];
            }
        }
    }
    poly
}

/// What a hill (`roads::hill::Hill::cover`, The Quarry) has growing at a point, if the point is
/// on one.
pub(crate) fn hill_cover(p: P) -> Option<Cover> {
    roads::net().layout.hills.iter().filter(|h| h.polar(p).0 < h.reach).find_map(|h| h.cover(p, ground::base_under_hills(p[0], p[1])))
}

/// Whether a point of a hill is in its wood, where the wood's own field lets it be (not over the
/// intake wall in a pasture).
pub(in crate::town) fn hill_wood(p: P, land: Land) -> bool {
    matches!(land, Land::Wood | Land::Moor) && hill_cover(p) == Some(Cover::Wood)
}

/// How far clear of a sheep's hedge or wall, the roads and paving she is put down and walks to,
/// and how near she may come all the same (`graze_ok`).
pub(crate) const GRAZE_CLEAR: f32 = 3.0;
pub(crate) const GRAZE_HARD: f32 = 1.5;

/// May a sheep of `field` (a pasture's, or the moor's when `moor`) stand here? Only on its own
/// grass: in the open country, inside its field and `m` metres clear of the hedge or wall round
/// it, besides the hedge's own reach either side of its line (on the moor, `m` of any wall to
/// land that is not moor), `m` metres clear of every road beyond
/// its verge and of any paving, out of the water, and where the ground is grass or moor. She is
/// put down, and chooses where to walk, three metres clear (`GRAZE_CLEAR`); turning on the way she
/// may come a little nearer, never nearer than `GRAZE_HARD`.
pub(crate) fn graze_ok(p: P, field: (i32, i32), moor: bool, m: f32) -> bool {
    let (n, gr) = (roads::net(), ground::ground());
    let lay = &n.layout;
    if lay.land(p) != Use2::Country || p[0] > lay.shore(p[1]) - 70.0 {
        return false;
    }
    let (id, edge) = field_at(p);
    if moor {
        if field_land(id) != Land::Moor || (edge < m && [[m, 0.0], [-m, 0.0], [0.0, m], [0.0, -m]].iter().any(|d| field_land(field_at(add(p, *d)).0) != Land::Moor)) {
            return false;
        }
    } else if id != field || edge < m + super::hedge::REACH {
        // (clear of the hedge's foot and bulge, `hedge::REACH` either side of its line)
        return false;
    }
    // nor up against the hedge, wall or railings round an open space from outside it (Cob Close's
    // hedge has country on its other side)
    let clear = m + super::hedge::REACH;
    if lay.areas.iter().any(|a| p[0] > a.bb.0 - clear && p[0] < a.bb.2 + clear && p[1] > a.bb.1 - clear && p[1] < a.bb.3 + clear && roads::poly_dist(&a.poly, p) < clear) {
        return false;
    }
    // (and not on a hillside too steep to stand on: The Quarry's face and its upper slopes)
    let steep = (0..4).any(|k| {
        let d = [[2.0, 0.0], [0.0, 2.0], [-2.0, 0.0], [0.0, -2.0]][k];
        (ground::height(p[0] + d[0], p[1] + d[1]) - ground::height(p[0], p[1])).abs() > 0.7
    });
    !steep && off_road(n, p, m) && !paved(p, m) && !super::farm::in_farmstead(p, m) && gr.water(n, p[0], p[1]) <= 0.1 && matches!(ground_cover(n, gr, p), T_GRASS | T_FIELD | T_MOOR | T_BRACKEN)
}

/// A little flock put down round `p` in a pasture (`field`) or on the moor: two to five ewes and,
/// in the lowland fields, a lamb or two; each only where `graze_ok` lets it stand. A moor's
/// flock is of Swaledales; the lowland's are Mules, now and then a muddy one, and one flock in
/// four of Swaledales.
pub(super) fn flock(g: &mut Gen, p: P, field: (i32, i32), moor: bool, h: u32) {
    let ewes = 2 + (h >> 7) % 4;
    let lambs = if moor { 0 } else { (h >> 10) % 3 };
    let swale = moor || (h >> 12) % 4 == 0;
    for k in 0..ewes + lambs {
        let hk = hash(p[0] as i32 + k as i32 * 7, p[1] as i32 - k as i32 * 3, 416);
        let a = (hk & 0xfff) as f32 / 4096.0 * TAU;
        let r = if k == 0 { 0.0 } else { 1.6 + ((hk >> 12) & 0xff) as f32 / 255.0 * 5.4 };
        let q = add(p, [a.cos() * r, a.sin() * r]);
        if !graze_ok(q, field, moor, GRAZE_CLEAR) {
            continue;
        }
        let lamb = k >= ewes;
        let coat = if lamb { 3 } else if swale { 1 } else if (hk >> 20) % 6 == 0 { 2 } else { 0 };
        let f = ((hk >> 24) & 0xff) as f32 / 255.0;
        let scale = if lamb { 0.6 + 0.1 * f } else { 0.93 + 0.12 * f };
        g.c.sheep.push(SheepSpot { x: q[0], z: q[1], yaw: ((hk >> 4) & 0xff) as f32 / 255.0 * TAU, coat, scale, field, moor });
    }
}

/// Is a point of the open-field scatter (`country`) the middle of a flock: of which field, and
/// on the moor?
pub(super) fn flock_at(n: &Net, gr: &ground::Ground, p: P, h: u32) -> Option<((i32, i32), bool)> {
    let lay = &n.layout;
    if lay.land(p) != Use2::Country || p[0] > lay.shore(p[1]) - 70.0 || !off_road(n, p, 4.0) || gr.water(n, p[0], p[1]) > 0.1 {
        return None;
    }
    let (id, edge) = field_at(p);
    if edge < 4.0 {
        return None;
    }
    match field_land(id) {
        Land::Pasture if h % 100 < 24 => Some((id, false)),
        Land::Moor if h % 100 >= 84 => Some((id, true)),
        _ => None,
    }
}

/// The middles of the flocks within `r` metres of a point, nearest first (the harness's
/// `goto sheep`: they exist before their tiles are built).
pub(crate) fn flocks_near(x: f32, z: f32, r: f32) -> Vec<P> {
    let (n, gr) = (roads::net(), ground::ground());
    let mut v = vec![];
    let (ci0, cj0) = cell_of(x - r, z - r);
    let (ci1, cj1) = cell_of(x + r, z + r);
    for cj in cj0..=cj1 {
        for ci in ci0..=ci1 {
            let (x0, z0) = (road_x(ci), road_z(cj));
            scatter(x0, z0, 26.0, 415, |p, h| {
                if flock_at(n, gr, p, h).is_some() && dist(p, [x, z]) < r {
                    v.push(p);
                }
            });
        }
    }
    v.sort_by(|a, b| dist(*a, [x, z]).total_cmp(&dist(*b, [x, z])));
    v
}

/// The lengths of a field boundary `len` metres long that a hedge or wall stands along, as runs
/// (start, end): everywhere `keep` allows (asked every 2 m, and where it changes its mind found to
/// a quarter of a metre), so that a boundary cut back for a lane runs right up to the verge, less
/// a gateway 4 m wide where the boundary is long enough to keep 6 m either side of it (`h`
/// chooses where), which is the second thing returned. A length left standing alone between a
/// lane and a gap, shorter than 6 m and joined to neither corner, is no hedge at all and is left
/// out. Each run is drawn in pieces of at most 8 m (`pieces`).
pub(super) fn boundary_runs(len: f32, h: u32, keep: impl Fn(f32) -> bool) -> (Vec<(f32, f32)>, Option<(f32, f32)>) {
    const STEP: f32 = 2.0;
    const SHORT: f32 = 6.0;
    const GATE: f32 = 4.0;
    let n = (len / STEP).ceil().max(1.0) as usize;
    let s = |i: usize| len * (i as f32 + 0.5) / n as f32;
    let ok: Vec<bool> = (0..n).map(|i| keep(s(i))).collect();
    // where `keep` turns between two samples, a to b (a's answer is `from`)
    let turn = |mut a: f32, mut b: f32, from: bool| {
        for _ in 0..3 {
            let m = (a + b) * 0.5;
            if keep(m) == from { a = m } else { b = m }
        }
        (a + b) * 0.5
    };
    let mut runs: Vec<(f32, f32)> = Vec::new();
    let mut start = None;
    for i in 0..n {
        match (ok[i], start) {
            (true, None) => start = Some(if i == 0 { 0.0 } else { turn(s(i - 1), s(i), false) }),
            (false, Some(a)) => {
                runs.push((a, turn(s(i - 1), s(i), true)));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(a) = start {
        runs.push((a, len));
    }
    let corner = |r: &(f32, f32)| r.0 <= 0.0 || r.1 >= len - 1e-3;
    runs.retain(|r| r.1 - r.0 >= SHORT || corner(r));
    // the gate, in the longest length, clear of both its ends
    let mut gate = None;
    if let Some(k) = (0..runs.len()).max_by(|a, b| (runs[*a].1 - runs[*a].0).total_cmp(&(runs[*b].1 - runs[*b].0))) {
        let (a, b) = runs[k];
        let room = b - a - GATE - 2.0 * SHORT;
        if room >= 0.0 {
            let g0 = a + SHORT + room * ((h % 1000) as f32 / 999.0);
            runs[k] = (a, g0);
            runs.insert(k + 1, (g0 + GATE, b));
            gate = Some((g0, g0 + GATE));
        }
    }
    (runs, gate)
}

/// A run of a boundary cut into pieces of at most 8 m, each with whether it is the first and
/// the last of the run.
pub(in crate::town) fn pieces(a: f32, b: f32) -> impl Iterator<Item = (f32, f32, bool, bool)> {
    let n = ((b - a) / 8.0).ceil().max(1.0) as usize;
    (0..n).map(move |i| (a + (b - a) * i as f32 / n as f32, a + (b - a) * (i + 1) as f32 / n as f32, i == 0, i + 1 == n))
}

/// Inside a coursing field (and a few metres round it): no field hedge runs across the course
/// (the field is laid out from the place's point, `build_spot`).
pub(in crate::town) fn in_coursing(c: P) -> bool {
    roads::net().layout.places.iter().any(|p| {
        let (along, right) = (p.z + 24.0 - c[1], c[0] - p.x);
        p.kind == "coursing" && (-4.0..60.0).contains(&along) && right.abs() < 24.0 + super::hedge::REACH + 1.0
    })
}

/// Within an allotments' site (and a metre round it): a field hedge does not run on through its
/// plots (one ran up Pigeon Bank's middle path from the gate and across its plots).
pub(in crate::town) fn in_allotments(c: P) -> bool {
    roads::net().layout.places.iter().any(|p| {
        let (dx, dz) = (c[0] - p.x, c[1] - p.z);
        p.kind == "allotments" && (dx * p.face[0] + dz * p.face[1]).abs() < p.half + 1.0 && (dz * p.face[0] - dx * p.face[1]).abs() < p.half + 1.0
    })
}

/// Is this point kept clear of field hedges and walls for a named place (`PlaceKind::clear`)?
pub(in crate::town) fn kept_clear(c: P) -> bool {
    in_allotments(c) || in_coursing(c) || roads::net().layout.places.iter().any(|p| place_kind(&p.kind).clear.is_some_and(|f| f(p, c)))
}

/// A field boundary as `field_boundaries` hands it out: its ends, the lands either side, where
/// along it a hedge or wall stands and its gateway (`boundary_runs`).
pub(super) struct Boundary {
    pub(super) p: P,
    pub(super) q: P,
    pub(super) me: Land,
    pub(super) other: Land,
    pub(super) runs: Vec<(f32, f32)>,
    pub(super) gate: Option<(f32, f32)>,
}

impl Boundary {
    /// A wall rather than a hedge at `c`: up on the rough ground and round the moor.
    pub(super) fn walled(&self, c: P) -> bool {
        ruggedness(c[0], c[1]) > 0.4 || self.me == Land::Moor || self.other == Land::Moor
    }
}

/// Every field boundary with anything along it that comes within 4 m of the box `x0, z0` to
/// `x1, z1`, each once (it belongs to the field with the lower id).
pub(super) fn field_boundaries(n: &Net, gr: &ground::Ground, x0: f32, z0: f32, x1: f32, z1: f32, mut f: impl FnMut(Boundary)) {
    let lay = &n.layout;
    let open = |p: P| lay.land(p) == Use2::Country && p[0] < lay.shore(p[1]) - 70.0;
    let (fi0, fj0) = (((x0 - FIELD) / FIELD).floor() as i32, ((z0 - FIELD) / FIELD).floor() as i32);
    let (fi1, fj1) = (((x1 + FIELD) / FIELD).floor() as i32, ((z1 + FIELD) / FIELD).floor() as i32);
    for fj in fj0..=fj1 {
        for fi in fi0..=fi1 {
            let id = (fi, fj);
            let poly = field_poly(id);
            let me = field_land(id);
            let m = poly.len();
            for k in 0..m {
                let ((p, nb), (q, _)) = (poly[k], poly[(k + 1) % m]);
                // each boundary belongs to the field with the lower id
                if nb <= id {
                    continue;
                }
                let other = field_land(nb);
                if me == Land::Moor && other == Land::Moor {
                    continue;
                }
                // (the wood on a hill runs out raggedly into the bracken above it: no wall)
                if matches!((me, other), (Land::Moor, Land::Wood) | (Land::Wood, Land::Moor)) && (hill_cover(p).is_some() || hill_cover(q).is_some()) {
                    continue;
                }
                let len = dist(p, q);
                let near = p[0].max(q[0]) > x0 - 4.0 && p[0].min(q[0]) < x1 + 4.0 && p[1].max(q[1]) > z0 - 4.0 && p[1].min(q[1]) < z1 + 4.0;
                if len < 6.0 || !near {
                    continue;
                }
                let d = unit(sub(q, p));
                let gh = hash(fi * 7 + nb.0, fj * 7 + nb.1, 412);
                let (runs, gate) = boundary_runs(len, gh, |s| {
                    let c = add(p, mul(d, s));
                    open(c) && off_road(n, c, 1.0) && gr.water(n, c[0], c[1]) <= 0.2 && !kept_clear(c) && lay.rail_dist(c, RAIL_HEDGE_CLEAR) >= RAIL_HEDGE_CLEAR && !super::farm::in_farmstead(c, 1.0)
                });
                if !runs.is_empty() {
                    f(Boundary { p, q, me, other, runs, gate });
                }
            }
        }
    }
}

/// The hedge's line of a boundary: trimmed where it runs along a road.
pub(super) fn hedge_line(n: &Net, p: P, q: P) -> hedge::Line {
    let (len, d) = (dist(p, q), unit(sub(q, p)));
    let k = (len / 5.0).ceil() as usize;
    let roadside = (0..=k).any(|i| !off_road(n, add(p, mul(d, len * i as f32 / k as f32)), 9.0));
    hedge::Line::new(p, q, roadside)
}

/// Harness (`goto hedge`, `goto hedgecorner`, `goto fieldgate`): where to stand, and the
/// heading, to look at the nearest field hedge from 7 m off it, at the nearest corner where two
/// hedges meet from 12 m into the field, or at the nearest field gate from 9 m off, within `r`
/// metres of a point; on open ground.
pub(crate) fn hedge_view(x: f32, z: f32, r: f32, what: &str) -> Option<(f32, f32, f32)> {
    let (n, gr) = (roads::net(), ground::ground());
    let mut best: Option<(f32, (f32, f32, f32))> = None;
    let mut offer = |at: P, look: P| {
        let dd = dist(at, [x, z]);
        if dd < r && !hard_ground(at[0], at[1]) && best.is_none_or(|b| dd < b.0) {
            best = Some((dd, (at[0], at[1], (look[0] - at[0]).atan2(look[1] - at[1]))));
        }
    };
    field_boundaries(n, gr, x - r, z - r, x + r, z + r, |b| {
        let d = unit(sub(b.q, b.p));
        let lf = left(d);
        match what {
            "fieldgate" => {
                if let Some((g0, g1)) = b.gate {
                    let g = add(b.p, mul(d, (g0 + g1) * 0.5));
                    for sgn in [1.0, -1.0] {
                        offer(add(g, mul(lf, 9.0 * sgn)), g);
                    }
                }
            }
            "hedgecorner" => {
                for (c, s) in [(b.p, 0.0), (b.q, dist(b.p, b.q))] {
                    if b.walled(c) || !b.runs.iter().any(|r| (r.0 - s).abs() < 0.1 || (r.1 - s).abs() < 0.1) {
                        continue;
                    }
                    // into the field on either side, across the corner
                    for sgn in [1.0, -1.0] {
                        let into = unit(add(mul(lf, sgn), mul(d, if s == 0.0 { 0.7 } else { -0.7 })));
                        offer(add(c, mul(into, 12.0)), c);
                    }
                }
            }
            _ => {
                for r in &b.runs {
                    let m = add(b.p, mul(d, (r.0 + r.1) * 0.5));
                    if !b.walled(m) {
                        for sgn in [1.0, -1.0] {
                            offer(add(m, mul(lf, 7.0 * sgn)), m);
                        }
                    }
                }
            }
        }
    });
    best.map(|b| b.1)
}

/// Hedges and walls between the fields, trees in the woods and hedgerows, sheep, bales, boulders.
pub(super) fn country(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    let lay = &n.layout;
    let open = |p: P| lay.land(p) == Use2::Country && p[0] < lay.shore(p[1]) - 70.0;
    // (a piece belongs to the tile its middle is in, and none is longer than 8 m)
    field_boundaries(n, gr, x0, z0, x0 + CELL, z0 + CELL, |b| {
        let (p, q) = (b.p, b.q);
        let d = unit(sub(q, p));
        // the hedge's line, asked only if a piece of it is drawn in this tile
        let mut line = None;
        let mut line_of = || *line.get_or_insert_with(|| hedge_line(n, p, q));
        for &(a, e) in &b.runs {
            // a hedge stops a little short of the gatepost
            let (at_gate0, at_gate1) = (b.gate.is_some_and(|g| (g.1 - a).abs() < 1e-3), b.gate.is_some_and(|g| (g.0 - e).abs() < 1e-3));
            for (s0, s1, first, last) in pieces(a, e) {
                let mid = add(p, mul(d, (s0 + s1) * 0.5));
                if !inside(x0, z0, mid) {
                    continue;
                }
                if b.walled(mid) {
                    let o = add(p, mul(d, s0));
                    g.boundary(&F::free(o[0], o[1], d[0], d[1]), 5, 0.0, 0.0, s1 - s0, 0.0, true);
                    continue;
                }
                let l = line_of();
                let (h0, h1) = (if first && at_gate0 { s0 + 0.5 } else { s0 }, if last && at_gate1 { s1 - 0.5 } else { s1 });
                g.hedgerow(&l, h0, h1, (first, last));
                // a hedgerow tree now and then, oak or ash, where the hedge is thick
                let h = hash(mid[0] as i32, mid[1] as i32, 413);
                let share = match l.kind {
                    hedge::Kind::Trimmed => 7,
                    hedge::Kind::Overgrown => 24,
                    hedge::Kind::Laid => 5,
                    hedge::Kind::Gappy => 15,
                };
                if h % 100 < share && l.stands((s0 + s1) * 0.5) {
                    g.tree_kind(mid[0], mid[1], 9.0 + ((h >> 8) % 6) as f32, if (h >> 12) % 10 < 6 { 0 } else { 1 });
                }
            }
        }
        if let Some((g0, g1)) = b.gate.filter(|g| inside(x0, z0, add(p, mul(d, (g.0 + g.1) * 0.5)))) {
            g.field_gate(&line_of(), g0, g1);
        }
    });
    // woods: a tree in every ten-metre square of a wooded field
    scatter(x0, z0, 10.0, 414, |p, h| {
        if !open(p) {
            return;
        }
        let (id, edge) = field_at(p);
        let land = field_land(id);
        // on a hill the wood is where its cover says (a ragged edge), not the field's
        let on_hill = hill_cover(p).is_some();
        let wooded = if on_hill { hill_wood(p, land) } else { matches!(land, Land::Wood | Land::Pines) };
        if !wooded || (edge < 3.0 && !(on_hill && land == Land::Wood)) || !off_road(n, p, 3.0) || gr.water(n, p[0], p[1]) > 0.2 || h % 100 < 12 || super::farm::in_farmstead(p, 3.0) {
            return;
        }
        // (none in the soft clocks' clearing, nor on the deer track to it)
        if crate::clocks::keeps_clear(p) {
            return;
        }
        let land = if on_hill { Land::Wood } else { land };
        if land == Land::Pines {
            g.tree_kind(p[0], p[1], 11.0 + (h % 6) as f32, 3);
        } else {
            let kd = [0, 0, 1, 1, 2][(h % 5) as usize];
            let hgt = 7.0 + ((h >> 4) % 8) as f32;
            g.tree_kind(p[0], p[1], if kd == 2 { hgt * 0.45 } else { hgt }, kd);
        }
    });
    // what is in the open fields
    scatter(x0, z0, 26.0, 415, |p, h| {
        if !open(p) || !off_road(n, p, 4.0) || gr.water(n, p[0], p[1]) > 0.1 || super::farm::in_farmstead(p, 2.0) {
            return;
        }
        let (id, edge) = field_at(p);
        if edge < 4.0 {
            return;
        }
        if let Some((field, moor)) = flock_at(n, gr, p, h) {
            flock(g, p, field, moor, h);
        }
        match field_land(id) {
            Land::Meadow if h % 100 < 30 => on_ground(g, p[0], p[1], |g| {
                g.model0(PropModel::RoundBaleHay, p[0], p[1], (h % 7) as f32 * 0.4);
                g.c.colliders.push(Collider { min_x: p[0] - 0.7, max_x: p[0] + 0.7, min_z: p[1] - 0.7, max_z: p[1] + 0.7, h: 1.25, los: false });
            }),
            Land::Moor if h % 100 < 45 => {
                let s = 0.5 + (h % 11) as f32 * 0.1;
                on_ground(g, p[0], p[1], |g| {
                    g.p.solid.ball(v3(p[0], s * 0.25, p[1]), v3(s, s * 0.6, s * 0.8), 6, 4, pal_uv(0x6e6a60));
                    g.c.colliders.push(Collider { min_x: p[0] - s * 0.7, max_x: p[0] + s * 0.7, min_z: p[1] - s * 0.6, max_z: p[1] + s * 0.6, h: s * 0.8, los: false });
                });
            }
            _ => {}
        }
    });
}
