//! The viaducts: a road carried on brick arches over low ground.
use super::*;

/// Piers of a viaduct stand about this far apart along it, and are this thick (half).
pub(super) const VIADUCT_BAY: f32 = 17.0;
pub(in crate::town) const VIADUCT_PIER: f32 = 1.3;

/// Where a viaduct's piers stand: metres along its edge, the abutments at either end included.
pub(in crate::town) fn viaduct_piers(d: &ground::Deck) -> Vec<f32> {
    let (s0, s1) = (d.s - d.half, d.s + d.half);
    let k = ((s1 - s0) / VIADUCT_BAY).round().max(1.0) as usize;
    (0..=k).map(|i| s0 + (s1 - s0) * i as f32 / k as f32).collect()
}

/// The stretches of the viaducts in the tile: brick piers on footings in the land below, an
/// arch between each pair and the spandrel walls over it, a stone string course, a parapet each
/// side with a coping, sodium lamps along the pavements; solid where it stands (the piers and
/// any span the land comes up to fill), with parapets nobody walks or drives through. The road,
/// its kerbs and pavements are the edge's own (`edge_surface`), at the deck's height.
pub(super) fn viaducts(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    let (tu, tv) = tile_m(T_BRICK);
    for d in gr.decks.iter().filter(|d| d.viaduct) {
        let ed = &n.edges[d.e as usize];
        let c = ed.class;
        let (inner, outer) = (c.corridor(), ground::viaduct_half(c));
        let sec = |s: f32| {
            let (p, dir) = ed.at(s);
            Sec { p, l: left(dir), y: gr.profile(n, d.e, s), s }
        };
        let land = |s: f32| {
            let m = sec(s);
            [-outer, 0.0, outer].iter().map(|o| ground::land(m.p[0] + m.l[0] * o, m.p[1] + m.l[1] * o)).fold(f32::MAX, f32::min)
        };
        let piers = viaduct_piers(d);
        // a brick face from `a` to `b` (across or along), foot and head at each end, the bond
        // running on in world space so that the pieces meet
        let face = |g: &mut Gen, a: V3, b: V3, ha: f32, hb: f32, ua: f32, ub: f32| {
            let q = [a, b, v3(b.x, hb, b.z), v3(a.x, ha, a.z)];
            g.p.tex(T_BRICK).quad2(q, [(ua, -a.y / tv), (ub, -b.y / tv), (ub, -hb / tv), (ua, -ha / tv)]);
        };
        let at = |m: &Sec, o: f32, y: f32| v3(m.p[0] + m.l[0] * o, y, m.p[1] + m.l[1] * o);
        for w in piers.windows(2) {
            // the bay between two piers (or a pier and an abutment)
            let (b0, b1) = (w[0], w[1]);
            let mid = sec((b0 + b1) * 0.5);
            if !inside(x0, z0, mid.p) {
                continue;
            }
            let first = b0 <= d.s - d.half + 0.01;
            let last = b1 >= d.s + d.half - 0.01;
            let (a0, a1) = (b0 + if first { 0.0 } else { VIADUCT_PIER }, b1 - if last { 0.0 } else { VIADUCT_PIER });
            let low = land(b0).min(land(b1)).min(land((b0 + b1) * 0.5));
            let top = mid.y - ground::DECK_DEPTH - 0.9;
            let half = (a1 - a0) * 0.5;
            let rise = half.min(top - low - 2.0);
            let steps = 12;
            let ss: Vec<f32> = (0..=steps).map(|k| a0 + (a1 - a0) * k as f32 / steps as f32).collect();
            let arch = |s: f32| {
                if rise < 1.0 {
                    // the land comes up under the deck: solid to below the ground
                    return land(s) - 1.0;
                }
                let t = ((s - (a0 + a1) * 0.5) / half).clamp(-1.0, 1.0);
                let m = sec(s);
                m.y - ground::DECK_DEPTH - 0.9 - rise * (1.0 - (1.0 - t * t).max(0.0).sqrt())
            };
            for k in 0..steps {
                let (sa, sb) = (sec(ss[k]), sec(ss[k + 1]));
                let (ya, yb) = (arch(ss[k]), arch(ss[k + 1]));
                for side in [-1.0f32, 1.0] {
                    // the spandrel and the parapet over it, in one face
                    face(g, at(&sa, side * outer, ya), at(&sb, side * outer, yb), sa.y + ground::PARAPET_H, sb.y + ground::PARAPET_H, ss[k] / tu, ss[k + 1] / tu);
                }
                if rise >= 1.0 {
                    // the arch's underside
                    let q = [at(&sa, -outer, ya), at(&sa, outer, ya), at(&sb, outer, yb), at(&sb, -outer, yb)];
                    g.p.tex(T_BRICK).quad2(q, [(-outer / tu, ss[k] / tv), (outer / tu, ss[k] / tv), (outer / tu, ss[k + 1] / tv), (-outer / tu, ss[k + 1] / tv)]);
                }
            }
            // the inside of the parapets, the coping on them and a string course under it
            let (sa, sb) = (sec(a0 - if first { 0.0 } else { VIADUCT_PIER }), sec(a1 + if last { 0.0 } else { VIADUCT_PIER }));
            for side in [-1.0f32, 1.0] {
                face(g, at(&sa, side * inner, sa.y), at(&sb, side * inner, sb.y), sa.y + ground::PARAPET_H, sb.y + ground::PARAPET_H, sa.s / tu, sb.s / tu);
                let (o0, o1) = ((side * (inner - 0.06)).min(side * (outer + 0.06)), (side * (inner - 0.06)).max(side * (outer + 0.06)));
                g.ribbon(T_CONCRETE, &sa, &sb, o0, o1, ground::PARAPET_H + 0.12);
                for o in [o0, o1] {
                    let q = [at(&sa, o, sa.y + ground::PARAPET_H), at(&sb, o, sb.y + ground::PARAPET_H), at(&sb, o, sb.y + ground::PARAPET_H + 0.12), at(&sa, o, sa.y + ground::PARAPET_H + 0.12)];
                    g.p.col(0x8a8578).quad2(q, [(0.0, 0.0); 4]);
                }
                let o = side * (outer + 0.1);
                let q = [at(&sa, o, sa.y - 1.5), at(&sb, o, sb.y - 1.5), at(&sb, o, sb.y - 1.2), at(&sa, o, sa.y - 1.2)];
                g.p.col(0x8a8578).quad2(q, [(0.0, 0.0); 4]);
                // the parapet is solid: in four lengths end to end along the road's edge, so
                // that it follows a bend and meets the next bay's at the pier between them (one
                // box laid along the road at the bay's middle left a gap 0.8 m wide at the pier
                // on the outside of a bend, and he walked through the parapet there and off the
                // viaduct)
                let o = side * (inner + ground::PARAPET * 0.5);
                let ends: Vec<(P, f32)> = (0..=4).map(|k| sec(sa.s + (sb.s - sa.s) * k as f32 / 4.0)).map(|m| (add(m.p, mul(m.l, o)), m.y)).collect();
                for w in ends.windows(2) {
                    let ((pa, ya), (pb, yb)) = (w[0], w[1]);
                    let (cpt, dir) = (lerp(pa, pb, 0.5), unit(sub(pb, pa)));
                    g.c.obbs.push(Obb { cx: cpt[0], cz: cpt[1], ax: dir[0], az: dir[1], hx: dist(pa, pb) * 0.5 + 0.05, hz: ground::PARAPET * 0.5 + 0.05, h: (ya + yb) * 0.5 + ground::PARAPET_H + 0.12, los: false });
                }
            }
            if rise < 1.0 {
                // filled: nobody goes under it
                let dir = [-mid.l[1], mid.l[0]];
                g.c.obbs.push(Obb { cx: mid.p[0], cz: mid.p[1], ax: dir[0], az: dir[1], hx: (b1 - b0) * 0.5, hz: outer, h: mid.y - 0.3, los: true });
            }
            // a lamp every other bay, the sides in turn
            let bay = ((b0 - (d.s - d.half)) / VIADUCT_BAY).round() as i32;
            if bay % 2 == 0 {
                let side = if bay % 4 == 0 { 1.0 } else { -1.0 };
                let p = add(mid.p, mul(mid.l, side * (inner - 0.35)));
                g.lamp(p[0], p[1]);
            }
        }
        // the piers, down to footings in the land
        for &s in &piers[1..piers.len() - 1] {
            let m = sec(s);
            if !inside(x0, z0, m.p) {
                continue;
            }
            let foot = land(s - VIADUCT_PIER).min(land(s + VIADUCT_PIER)) - 1.0;
            let spring = m.y - ground::DECK_DEPTH - 2.0;
            if foot > spring - 1.0 {
                continue;
            }
            let (pa, pb) = (sec(s - VIADUCT_PIER), sec(s + VIADUCT_PIER));
            for side in [-1.0f32, 1.0] {
                face(g, at(&pa, side * outer, foot), at(&pb, side * outer, foot), pa.y - 1.0, pb.y - 1.0, pa.s / tu, pb.s / tu);
            }
            for e in [&pa, &pb] {
                face(g, at(e, -outer, foot), at(e, outer, foot), spring, spring, -outer / tu, outer / tu);
            }
            // a stone band where the arches spring, and the footing
            for (y, out) in [(spring - 0.2, 0.15), (foot + 1.0, 0.3)] {
                let q = |o: f32, e: &Sec| at(e, o, y);
                let (a, b) = (outer + out, VIADUCT_PIER + out);
                let corners = [q(-a, &sec(s - b)), q(a, &sec(s - b)), q(a, &sec(s + b)), q(-a, &sec(s + b))];
                g.p.col(0x8a8578).quad2(corners, [(0.0, 0.0); 4]);
            }
            let dir = [-m.l[1], m.l[0]];
            g.c.obbs.push(Obb { cx: m.p[0], cz: m.p[1], ax: dir[0], az: dir[1], hx: VIADUCT_PIER, hz: outer, h: m.y - 0.3, los: true });
        }
    }
}
