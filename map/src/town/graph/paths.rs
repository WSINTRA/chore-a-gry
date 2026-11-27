//! The footpaths: flagged with steps where they climb, and over the hills worn into the grass.
use super::*;

/// Rise of one step of a footpath that climbs (`path_surface`).
pub(super) const PATH_RISE: f32 = 0.12;

/// A footpath between two cross-sections: flags with a stone edging each side, and wherever it
/// climbs, steps: every tread level, at the ground's height rounded up to a whole number of
/// risers, so that a gentle slope is long treads with a step every few metres and a steep one a
/// flight (with a low stone wall each side where it is steeper than one in twelve). The treads
/// are worked out from the height alone, so they meet across sections and tiles.
pub(super) fn path_surface(g: &mut Gen, a: &Sec, b: &Sec, half: f32) {
    let len = dist(a.p, b.p);
    let dy = b.y - a.y;
    for s in [-1.0f32, 1.0] {
        g.ribbon(T_CONCRETE, a, b, (s * half).min(s * (half + 0.25)), (s * half).max(s * (half + 0.25)), SKIN + 0.04);
    }
    if path_level(dy, len) {
        g.ribbon(T_PAVE, a, b, -half, half, SKIN);
        return;
    }
    // where the ground crosses a whole number of risers: a riser there, a level tread between
    let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
    let mut cuts = vec![0.0f32];
    let mut m = (lo / PATH_RISE).floor() + 1.0;
    while m * PATH_RISE < hi {
        cuts.push((m * PATH_RISE - a.y) / dy);
        m += 1.0;
    }
    cuts.push(1.0);
    cuts.sort_by(|x, y| x.total_cmp(y));
    for w in cuts.windows(2) {
        let (sa, sb) = (lerp_sec(a, b, w[0]), lerp_sec(a, b, w[1]));
        let top = tread((sa.y + sb.y) * 0.5);
        g.ribbon(T_PAVE, &Sec { y: top, ..sa }, &Sec { y: top, ..sb }, -half, half, SKIN);
        // the tread's ends, down to the edging
        for o in [-half, half] {
            let (pa, pb) = (add(sa.p, mul(sa.l, o)), add(sb.p, mul(sb.l, o)));
            g.upright(T_CONCRETE, pa, pb, (sa.y + SKIN, sb.y + SKIN), (top + SKIN, top + SKIN));
        }
    }
    for c in &cuts[1..cuts.len() - 1] {
        let s = lerp_sec(a, b, *c);
        let y = (s.y / PATH_RISE).round() * PATH_RISE;
        let (pl, pr) = (add(s.p, mul(s.l, half)), add(s.p, mul(s.l, -half)));
        g.upright(T_CONCRETE, pl, pr, (y + SKIN - 0.02, y + SKIN - 0.02), (y + PATH_RISE + SKIN, y + PATH_RISE + SKIN));
    }
    if (dy / len).abs() < 1.0 / 12.0 {
        return;
    }
    // the walls up a flight
    for s in [-1.0f32, 1.0] {
        let o = s * (half + 0.4);
        let (pa, pb) = (add(a.p, mul(a.l, o)), add(b.p, mul(b.l, o)));
        g.upright(T_STONE, pa, pb, (a.y - 0.3, b.y - 0.3), (a.y + 0.7, b.y + 0.7));
        let (qa, qb) = (add(a.p, mul(a.l, s * (half + 0.15))), add(b.p, mul(b.l, s * (half + 0.15))));
        g.upright(T_STONE, qa, qb, (a.y - 0.3, b.y - 0.3), (a.y + 0.7, b.y + 0.7));
        g.ribbon(T_STONE, &Sec { y: a.y + 0.7, ..*a }, &Sec { y: b.y + 0.7, ..*b }, (s * (half + 0.15)).min(s * (half + 0.4)), (s * (half + 0.15)).max(s * (half + 0.4)), 0.0);
    }
}

/// Is a stretch of footpath that climbs `dy` over `len` laid level, with no steps?
fn path_level(dy: f32, len: f32) -> bool {
    len < 0.05 || (dy / len).abs() < 1.0 / 60.0
}

/// The tread a climbing footpath's flags are laid at where its profile is at `y`: rounded up to
/// a whole number of risers.
fn tread(y: f32) -> f32 {
    (y / PATH_RISE).ceil() * PATH_RISE
}

/// The top of a footpath where it is walked, at a point `along` metres along it, as
/// `path_surface` lays it (a flight's treads included) or, over a hill, `hill_path_surface`'s
/// worn scar and its braids; `None` off it.
pub(super) fn path_top(n: &Net, gr: &ground::Ground, e: u32, along: f32, x: f32, z: f32) -> Option<f32> {
    let half = n.edges[e as usize].class.half();
    on_stretches(n, gr, e, along, |a, b| {
        if hill_cover(lerp(a.p, b.p, 0.5)).is_some() {
            return ribbon_y(a, b, -half * 1.6, half * 1.6, SKIN, x, z).or_else(|| braids(a, b, half).into_iter().find_map(|(o0, o1)| ribbon_y(a, b, o0, o1, SKIN * 0.5, x, z)));
        }
        let y = ribbon_y(a, b, -half, half, 0.0, x, z)?;
        Some(if path_level(b.y - a.y, dist(a.p, b.p)) { y } else { tread(y) } + SKIN)
    })
}

/// The braids of a path over a hill between two cross-sections (`hill_path_surface`): worn
/// strips beside it, coming and going, more where it is steep; from, to, left of its middle.
fn braids(a: &Sec, b: &Sec, half: f32) -> Vec<(f32, f32)> {
    let (len, dy, w) = (dist(a.p, b.p), b.y - a.y, half * 1.6);
    let steep = len > 0.05 && (dy / len).abs() > 0.12;
    let hb = hash((a.p[0] * 0.5) as i32, (a.p[1] * 0.5) as i32, 961);
    let mut v = vec![];
    if steep || hb % 3 == 0 {
        for s in [-1.0f32, 1.0] {
            if (hb >> (if s > 0.0 { 4 } else { 8 })) % 3 != 0 {
                let o = w + 0.6 + ((hb >> 12) % 4) as f32 * 0.3;
                v.push(((s * o).min(s * (o + 0.8)), (s * o).max(s * (o + 0.8))));
            }
        }
    }
    v
}

/// A path over a hill as walkers had worn it by the late 1990s: no flags or edging, a wide scar
/// of bare grit and peat graded with the path, with braids worn beside it where it is steep
/// (where walkers stepped off onto the grass); with `steps`, rough sandstone steps set into it
/// wherever it climbs (the old steps up The Quarry's summit ridge), their risers ragged.
pub(super) fn hill_path_surface(g: &mut Gen, a: &Sec, b: &Sec, half: f32, steps: bool) {
    let len = dist(a.p, b.p);
    let dy = b.y - a.y;
    let w = half * 1.6;
    g.ribbon(T_SCAR, a, b, -w, w, SKIN);
    for (o0, o1) in braids(a, b, half) {
        g.ribbon(T_SCAR, a, b, o0, o1, SKIN * 0.5);
    }
    if !steps || len < 0.05 || (dy / len).abs() < 1.0 / 30.0 {
        return;
    }
    // risers about every 0.25 m of climb, the treads between them level, a sandstone face to
    // each riser and its ends ragged
    const RISE: f32 = 0.25;
    let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
    let mut m = (lo / RISE).floor() + 1.0;
    while m * RISE < hi {
        let t = (m * RISE - a.y) / dy;
        let sc = lerp_sec(a, b, t);
        let y = (sc.y / RISE).round() * RISE;
        let r = hash(m as i32, 5, 962);
        let (o0, o1) = (-half * (0.8 + (r % 5) as f32 * 0.1), half * (0.8 + ((r >> 4) % 5) as f32 * 0.1));
        let (pl, pr) = (add(sc.p, mul(sc.l, o1)), add(sc.p, mul(sc.l, o0)));
        g.upright(T_CRAG, pl, pr, (y + SKIN - 0.3, y + SKIN - 0.3), (y + SKIN + 0.09, y + SKIN + 0.09));
        m += 1.0;
    }
}

pub(super) fn lerp_sec(a: &Sec, b: &Sec, t: f32) -> Sec {
    Sec { p: lerp(a.p, b.p, t), l: a.l, y: a.y + (b.y - a.y) * t, s: 0.0 }
}
