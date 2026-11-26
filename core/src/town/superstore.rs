//! A supermarket on its site (Kwik Valu at Langrigg Rows, Savemore Supermarket: the places of
//! kind `supermarket`, built from `graph::build_site`): the car park between the road and the
//! shop, the shop at the back of the site facing it and the road under its name board, and its
//! front: brick under the "OPEN 7 DAYS" fascia, four shop windows showing the store and the
//! week's offers (`tex/superstore.rs`), and in the middle, under the canopy, a pair of
//! automatic sliding doors in brushed aluminium with a lit lobby behind them. The two leaves are
//! `Slider`s, drawn apart from the cell so that `render/doors.rs` can slide them open when
//! somebody comes up to them.
use super::*;
use crate::meshgen::{Geo, Slider};

/// The shop: its walls (local x from `SX0` to `SX1`, its front at `SZ0`, its back at `SZ1`).
const SX0: f32 = -18.0;
const SX1: f32 = 18.0;
const SZ0: f32 = 6.0;
const SZ1: f32 = 28.0;
/// The top of the glazing, the foot of the fascia (the facade's slot is 5 m high, its fascia the
/// top 1.6 m).
const GLAZED: f32 = 3.4;
/// Half the width of the glazed entrance screen, and the head of its doors.
const SCREEN: f32 = 3.0;
const HEAD: f32 = 2.6;
/// One leaf of the doors: its width (two meet in the middle), its height, how far it slides open
/// (over the fixed pane beside it), and the plane it runs in, just in front of the screen.
const LEAF_W: f32 = 1.2;
const LEAF_H: f32 = 2.55;
const TRAVEL: f32 = 1.1;
const LEAF_Z: f32 = SZ0 - 0.08;
/// How deep the lobby behind the doors is, and its ceiling.
const LOBBY_D: f32 = 2.4;
const LOBBY_H: f32 = 3.0;

/// A supermarket on its site, in the site's frame (`f`: the middle of the site, its front at
/// local z = -32 on the road): the car park between the road and the shop, the shop at the back
/// of the site with its glazed front, entrance canopy and name board to the car park and the
/// road, a trolley shelter by the door, bottle banks in the corner.
pub(super) fn supermarket(g: &mut Gen, f: &F, name: &str) {
    // the car park, kerb to kerb across the site, and the walk along the shop front
    g.top(f, T_TARMAC, -31.0, -31.0, 31.0, -2.0, PAVE_Y + 0.012);
    let (sx0, sx1, sz0, sz1) = (SX0, SX1, SZ0, SZ1);
    // two rows of bays back to back and one along the walk, cars nose in
    for (z0, z1, toward) in [(-27.0f32, -22.0f32, -1.0f32), (-22.0, -17.0, 1.0), (-8.0, -3.0, 1.0)] {
        let mut x = -27.0;
        while x <= 27.0 {
            g.gline(f, 0xdcdcd4, (x, z0 + 0.3), (x, z1 - 0.1), 0.1, PAVE_Y + 0.03);
            if x + 2.5 <= 27.0 && g.rng.chance(0.45) {
                let (px, pz) = f.p(x + 1.25, (z0 + z1) * 0.5);
                let h = if toward > 0.0 { f.heading() + PI } else { f.heading() };
                g.c.parked.push((px, pz, h));
            }
            x += 2.5;
        }
    }
    // arrows and the way in off the road
    g.gline(f, 0xdcdcd4, (-1.6, -31.0), (-1.6, -13.0), 0.1, PAVE_Y + 0.03);
    for (x, z) in [(-14.0f32, -12.5f32), (14.0, -12.5)] {
        let (lx, lz) = f.p(x, z);
        g.lamp(lx, lz);
    }
    let base = g.level(f, sx0, sz0, sx1, sz1);
    g.lifted(base, |g| {
        front(g, f, name);
        g.wall(f, T_BRICK_BUFF, (sx0, sz0), (sx0, sz1), 0.0, 5.0);
        g.wall(f, T_BRICK_BUFF, (sx0, sz1), (sx1, sz1), 0.0, 5.0);
        g.wall(f, T_BRICK_BUFF, (sx1, sz1), (sx1, sz0), 0.0, 5.0);
        g.gable_roof(f, T_CORRUG, T_BRICK_BUFF, sx0, sz0, sx1, sz1, 5.0, 2.2, 0.3);
        // the name on a board standing up in front of the roof, to the car park and the road
        let text = name.to_uppercase();
        let px = (14.0 / (text.chars().count() as f32 * 6.0)).min(0.13);
        let bw = text.chars().count() as f32 * 6.0 * px * 0.5 + 0.8;
        g.cbox(f, 0xd0281e, -bw, sz0 - 0.5, bw, sz0 - 0.3, 4.9, 6.6);
        g.cbox(f, 0x55585c, -bw + 0.5, sz0 - 0.3, -bw + 0.65, sz0 + 1.0, 4.9, 6.4);
        g.cbox(f, 0x55585c, bw - 0.65, sz0 - 0.3, bw - 0.5, sz0 + 1.0, 4.9, 6.4);
        g.sign(f, &text, 0.0, 5.75 - 3.5 * px, sz0 - 0.52, px, 0xf2efe2);
        // the entrance: a canopy on posts over the doors
        g.cbox(f, 0xe8e6de, -5.0, sz0 - 3.4, 5.0, sz0, 2.9, 3.25);
        g.cbox(f, 0xd0281e, -5.02, sz0 - 3.42, 5.02, sz0 - 3.3, 2.95, 3.2);
        for x in [-4.7f32, 4.7] {
            g.cbox(f, 0x8a8d90, x - 0.1, sz0 - 3.3, x + 0.1, sz0 - 3.1, 0.0, 2.9);
        }
        // the canopy's lights, over the doors and the mat
        for x in [-2.5f32, 0.0, 2.5] {
            gbox(g, f, 0xfff6e2, x - 0.6, sz0 - 1.9, x + 0.6, sz0 - 1.7, 2.86, 2.9);
        }
        entrance(g, f);
        // the trolley shelter
        g.cbox(f, 0x8a8d90, 8.0, sz0 - 4.6, 13.5, sz0 - 2.6, 2.2, 2.3);
        for (x, z) in [(8.1f32, -4.5f32), (13.4, -4.5), (8.1, -2.7), (13.4, -2.7)] {
            g.cbox(f, 0x55585c, x - 0.05, sz0 + z - 0.05, x + 0.05, sz0 + z + 0.05, 0.0, 2.2);
        }
        g.coll(f, sx0, sz0, sx1, sz1, 7.2, true);
    });
    doors(g, f, base);
    // the coir mat outside the doors, on the walk
    let q = [(1.3f32, sz0 - 1.5f32), (-1.3, sz0 - 1.5), (-1.3, sz0 - 0.12), (1.3, sz0 - 0.12)];
    let on_walk = q.map(|(x, z)| f.v(x, g.gy(f, x, z) + PAVE_Y + 0.018, z));
    kit_quad(g, KIT_MAT, on_walk, v3(0.0, 1.0, 0.0));
    for k in 0..4 {
        let (x, z) = f.p(8.8 + k as f32 * 1.1, sz0 - 3.6);
        g.prop(PropKind::Trolley, x, z, f.heading(), 0x9a9da0);
    }
    for _ in 0..2 {
        let (x, z) = f.p(g.rng.range(-24.0, 24.0), g.rng.range(-16.0, -9.0));
        let yaw = g.rng.range(0.0, TAU);
        g.prop(PropKind::Trolley, x, z, yaw, 0x9a9da0);
    }
    for k in 0..3 {
        let (x, z) = f.p(-29.0 + k as f32 * 1.4, -12.5);
        g.prop(PropKind::Cone, x, z, 0.0, 0xff6a1a);
    }
    // bottle banks in the corner by the walk
    for (k, c) in [0x2f6a3f, 0x6a4a2a, 0xdedede].iter().enumerate() {
        let (x, z) = f.p(-28.5 + k as f32 * 2.6, 2.0);
        on_ground(g, x, z, |g| {
            g.p.col(*c).prism(&tr(x, -0.5, z), 1.1, 0.9, 2.5, 8, true);
            g.c.colliders.push(Collider { min_x: x - 1.0, max_x: x + 1.0, min_z: z - 1.0, max_z: z + 1.0, h: 2.0, los: false });
        });
    }
    let (x, z) = f.p(22.0, 2.0);
    g.c.pickups.push((x, z));
}

/// The shop's front wall (in the lifted frame): the brick and fascia of `F_SUPER` across it,
/// with the entrance cut out of the middle bay under the fascia, and the four shop windows in
/// front of it. Which window shows which half of the offers is the shop's own (by its name), so
/// the two supermarkets differ and each stays as it is.
fn front(g: &mut Gen, f: &F, name: &str) {
    let fac = (12.0, 5.0);
    let below = fac.1 - GLAZED;
    for (x1, x0) in [(SX1, 6.0), (-6.0, SX0)] {
        g.fac(f, F_SUPER, (x1, SZ0), (x0, SZ0), 0.0, 5.0, false);
    }
    // the middle bay: the fascia over the whole of it, the wall beside the doorway under it
    slot_piece(g, f, F_SUPER, fac, (0.0, 0.0, 12.0, below), (6.0, SZ0), (-6.0, SZ0), GLAZED, 5.0);
    slot_piece(g, f, F_SUPER, fac, (0.0, below, 6.0 - SCREEN, fac.1), (6.0, SZ0), (SCREEN, SZ0), 0.0, GLAZED);
    slot_piece(g, f, F_SUPER, fac, (6.0 + SCREEN, below, 12.0, fac.1), (-SCREEN, SZ0), (-6.0, SZ0), 0.0, GLAZED);
    g.plinth(f, (6.0, SZ0), (-6.0, SZ0), 0.0);
    // the windows, two each side of the doors
    let key = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    for (k, x1) in [15.6f32, 9.6, -3.6, -9.6].into_iter().enumerate() {
        let slot = if (k as u32 + key) % 2 == 0 { F_SUPER_WIN_A } else { F_SUPER_WIN_B };
        g.fac(f, slot, (x1, SZ0 - 0.02), (x1 - 6.0, SZ0 - 0.02), 0.0, GLAZED, false);
    }
    // the ends of the run of glazing, where it meets the brick
    for x in [15.6f32, -15.6] {
        kit_box(g, f, KIT_ALU, x - 0.04, SZ0 - 0.05, x + 0.04, SZ0, 0.0, GLAZED);
    }
}

/// The entrance (in the lifted frame): the glazed screen in the doorway, aluminium framed, its
/// fixed panes either side of where the doors meet, the transom over them with the sensor; the
/// lobby behind, lit, with its tiled floor, a mat, a nest of trolleys and the wall of
/// `F_SUPER_LOBBY` at the back.
fn entrance(g: &mut Gen, f: &F) {
    let out = f.v(0.0, 0.0, -1.0) - f.v(0.0, 0.0, 0.0);
    // the lobby: sides, ceiling, floor, the back wall, the light
    let zb = SZ0 + LOBBY_D;
    for (x0, x1) in [(SCREEN, SCREEN + 0.12), (-SCREEN - 0.12, -SCREEN)] {
        g.cbox(f, 0xe4ded0, x0, SZ0, x1, zb, 0.0, GLAZED);
    }
    g.cbox(f, 0xf2f0ea, -SCREEN, SZ0, SCREEN, zb, LOBBY_H, LOBBY_H + 0.1);
    g.cbox(f, 0xdedcd4, -SCREEN, SZ0, SCREEN, zb, -0.1, 0.02);
    for z in [SZ0 + 0.7, SZ0 + 1.7] {
        gbox(g, f, 0xfbfbf4, -1.6, z - 0.1, 1.6, z + 0.1, LOBBY_H - 0.04, LOBBY_H);
    }
    slot_piece(g, f, F_SUPER_LOBBY, LOBBY_M, (0.0, 0.0, LOBBY_M.0, LOBBY_M.1), (SCREEN, zb), (-SCREEN, zb), 0.0, LOBBY_H);
    dress::front_light(&mut g.p, F_SUPER_LOBBY, f.v(SCREEN, 0.0, SZ0 - 0.3), f.v(-SCREEN, 0.0, SZ0 - 0.3), LOBBY_H);
    let q = [(1.2f32, SZ0 + 0.1), (-1.2, SZ0 + 0.1), (-1.2, SZ0 + 1.3), (1.2, SZ0 + 1.3)];
    kit_quad(g, KIT_MAT, q.map(|(x, z)| f.v(x, 0.025, z)), v3(0.0, 1.0, 0.0));
    // a nest of trolleys along one side, the baskets' worth of room on the other
    for k in 0..3 {
        let (x, z) = f.p(-2.45, SZ0 + 0.7 + k as f32 * 0.32);
        g.model0(PropModel::Trolley, x, z, f.heading() + PI);
    }
    // the screen's frame: jambs, sill track, the head and the transom panel over it
    for x in [SCREEN - 0.08, -SCREEN] {
        kit_box(g, f, KIT_ALU, x, SZ0 - 0.1, x + 0.08, SZ0 + 0.02, 0.0, HEAD);
    }
    kit_box(g, f, KIT_ALU, -SCREEN, SZ0 - 0.12, SCREEN, SZ0 + 0.02, HEAD, GLAZED);
    let face = SZ0 - 0.125;
    kit_quad(g, KIT_TRANSOM, [f.v(SCREEN, HEAD, face), f.v(-SCREEN, HEAD, face), f.v(-SCREEN, GLAZED, face), f.v(SCREEN, GLAZED, face)], out);
    g.cbox(f, 0x55585c, -SCREEN + 0.08, SZ0 - 0.16, SCREEN - 0.08, SZ0 - 0.02, 0.0, 0.015);
    // the fixed panes the leaves slide over, framed, a sticker on each
    for s in [1.0f32, -1.0] {
        let (a, b) = (s * LEAF_W, s * (SCREEN - 0.08));
        let (x0, x1) = (a.min(b), a.max(b));
        kit_box(g, f, KIT_ALU, x0, SZ0 - 0.06, x1, SZ0, 0.0, 0.12);
        kit_box(g, f, KIT_ALU, x0, SZ0 - 0.06, x1, SZ0, HEAD - 0.08, HEAD);
        let post = if s > 0.0 { x0 } else { x1 - 0.06 };
        kit_box(g, f, KIT_ALU, post, SZ0 - 0.06, post + 0.06, SZ0, 0.0, HEAD);
        glass(g, f, x1, x0, SZ0 - 0.03, 0.12, HEAD - 0.08, out);
        let (cx, z) = ((x0 + x1) * 0.5, SZ0 - 0.035);
        kit_quad(g, KIT_MIND, [f.v(cx + 0.3, 1.25, z), f.v(cx - 0.3, 1.25, z), f.v(cx - 0.3, 1.44, z), f.v(cx + 0.3, 1.44, z)], out);
    }
    // the sensor over the middle, its red light on
    g.cbox(f, 0x34363a, -0.34, SZ0 - 0.3, 0.34, SZ0 - 0.12, HEAD + 0.04, HEAD + 0.22);
    let z = SZ0 - 0.305;
    kit_quad(g, KIT_SENSOR, [f.v(0.34, HEAD + 0.04, z), f.v(-0.34, HEAD + 0.04, z), f.v(-0.34, HEAD + 0.22, z), f.v(0.34, HEAD + 0.22, z)], out);
    // the light out of the doors over the mat
    let pos = f.v(0.0, 2.2, SZ0 - 0.9);
    g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Spill, pos, dir: (out + v3(0.0, -0.5, 0.0)).normalize(), color: 0xf2f4ff, power: 0.8 });
}

/// The two leaves of the doors, each a `Slider` of its own about the point in the middle where
/// they meet (`base`: the shop's floor).
fn doors(g: &mut Gen, f: &F, base: f32) {
    let out = f.v(0.0, 0.0, -1.0) - f.v(0.0, 0.0, 0.0);
    let at = f.v(0.0, base, LEAF_Z);
    for s in [1.0f32, -1.0] {
        // drawn into parts of its own, then put back
        let kept = std::mem::take(&mut g.p);
        g.lifted(base, |g| leaf(g, f, s, out));
        let mut p = std::mem::replace(&mut g.p, kept);
        shift(&mut p, -at);
        let dir = (f.v(s, 0.0, 0.0) - f.v(0.0, 0.0, 0.0)).normalize();
        g.p.sliders.push(Slider { leaf: p, at, dir, travel: TRAVEL, sense: f.v(0.0, base, SZ0) });
    }
}

/// One leaf, shut, on side `s` of the middle (in the lifted frame): brushed aluminium stiles and
/// rails, the glass, the stop strips across it, the sticker, the rubber where they meet.
fn leaf(g: &mut Gen, f: &F, s: f32, out: V3) {
    let (x0, x1) = if s > 0.0 { (0.0, LEAF_W) } else { (-LEAF_W, 0.0) };
    let (z0, z1) = (LEAF_Z - 0.03, LEAF_Z + 0.03);
    kit_box(g, f, KIT_ALU, x0, z0, x0 + 0.06, z1, 0.02, LEAF_H);
    kit_box(g, f, KIT_ALU, x1 - 0.06, z0, x1, z1, 0.02, LEAF_H);
    kit_box(g, f, KIT_ALU, x0 + 0.06, z0, x1 - 0.06, z1, LEAF_H - 0.08, LEAF_H);
    kit_box(g, f, KIT_ALU, x0 + 0.06, z0, x1 - 0.06, z1, 0.02, 0.16);
    let meet = if s > 0.0 { x0 } else { x1 - 0.015 };
    g.cbox(f, 0x161616, meet, z0 - 0.005, meet + 0.015, z1 + 0.005, 0.05, LEAF_H - 0.02);
    glass(g, f, x1 - 0.06, x0 + 0.06, LEAF_Z, 0.16, LEAF_H - 0.08, out);
    let z = LEAF_Z - 0.006;
    for y in [0.95f32, 1.5] {
        kit_quad(g, KIT_STRIP, [f.v(x1 - 0.06, y, z), f.v(x0 + 0.06, y, z), f.v(x0 + 0.06, y + 0.07, z), f.v(x1 - 0.06, y + 0.07, z)], out);
    }
    let c = (x0 + x1) * 0.5;
    kit_quad(g, KIT_AUTO, [f.v(c + 0.26, 1.18, z), f.v(c - 0.26, 1.18, z), f.v(c - 0.26, 1.34, z), f.v(c + 0.26, 1.34, z)], out);
}

/// Moves everything in `p` by `d`.
fn shift(p: &mut Parts, d: V3) {
    let geos = [&mut p.solid, &mut p.glow, &mut p.gloss, &mut p.lamp].into_iter().chain(p.tex.iter_mut().map(|t| &mut t.1)).chain(p.glass.iter_mut().map(|t| &mut t.1));
    for geo in geos {
        for v in &mut geo.v {
            v.position += d;
        }
    }
}

/// A pane of see-through glass on the wall plane `z`, from local x `a` (on the left seen from
/// the front) to `b`, `y0` to `y1`, facing out.
fn glass(g: &mut Gen, f: &F, a: f32, b: f32, z: f32, y0: f32, y1: f32, out: V3) {
    let q = [f.v(a, y0, z), f.v(b, y0, z), f.v(b, y1, z), f.v(a, y1, z)];
    facing(g.p.glass(T_ATLAS3), q, [(0.0, 0.0); 4], out);
}

/// A quad wound so that it faces `want`.
fn facing(geo: &mut Geo, q: [V3; 4], uv: [(f32, f32); 4], want: V3) {
    let n = (q[1] - q[0]).cross(&(q[2] - q[0]));
    if n.dot(&want) >= 0.0 {
        geo.quad(q, uv);
    } else {
        geo.quad([q[3], q[2], q[1], q[0]], [uv[3], uv[2], uv[1], uv[0]]);
    }
}

/// The UV rectangle of a piece of a slot painted `m` metres across and down (`r`: left, top,
/// width, height in the slot's metres): (texture, u0, v0, u1, v1).
fn piece_uv(slot: usize, m: (f32, f32), r: (f32, f32, f32, f32)) -> (usize, f32, f32, f32, f32) {
    let (t, u0, v0, u1, v1) = slot_uv(slot);
    let u = |s: f32| u0 + (u1 - u0) * s / m.0;
    let v = |k: f32| v0 + (v1 - v0) * k / m.1;
    (t, u(r.0), v(r.1), u(r.0 + r.2), v(r.1 + r.3))
}

/// A piece of a facade slot (`r`: left, top, right, bottom in the slot's metres; the slot
/// painted `m` metres) on the wall from `a` to `b` (`a` on the left seen from the front), `y0`
/// to `y1`.
#[allow(clippy::too_many_arguments)]
fn slot_piece(g: &mut Gen, f: &F, slot: usize, m: (f32, f32), r: (f32, f32, f32, f32), a: (f32, f32), b: (f32, f32), y0: f32, y1: f32) {
    let (t, ua, va, ub, vb) = piece_uv(slot, m, (r.0, r.1, r.2 - r.0, r.3 - r.1));
    g.p.tex(t).quad([f.v(a.0, y0, a.1), f.v(b.0, y0, b.1), f.v(b.0, y1, b.1), f.v(a.0, y1, a.1)], [(ua, vb), (ub, vb), (ub, va), (ua, va)]);
}

/// A piece of the doors' kit sheet on a quad (`q` from its bottom left, seen from where it faces,
/// round anticlockwise), wound to face `want`.
fn kit_quad(g: &mut Gen, r: (f32, f32, f32, f32), q: [V3; 4], want: V3) {
    let (t, u0, v0, u1, v1) = piece_uv(F_SUPER_KIT, KIT_M, r);
    facing(g.p.tex(t), q, [(u0, v1), (u1, v1), (u1, v0), (u0, v0)], want);
}

/// A box (as `Gen::cbox`) faced all round with a piece of the kit sheet (brushed aluminium).
#[allow(clippy::too_many_arguments)]
fn kit_box(g: &mut Gen, f: &F, r: (f32, f32, f32, f32), x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
    let (t, u0, v0, u1, v1) = piece_uv(F_SUPER_KIT, KIT_M, r);
    let m = f.mat((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
    let mut geo = Geo::default();
    geo.cuboid_m(&m, v3((x1 - x0).abs(), y1 - y0, (z1 - z0).abs()), (1.0, 1.0, 1.0));
    for v in &mut geo.v {
        v.tex_coord.x = u0 + (u1 - u0) * v.tex_coord.x.clamp(0.0, 1.0);
        v.tex_coord.y = v0 + (v1 - v0) * v.tex_coord.y.clamp(0.0, 1.0);
    }
    g.p.tex(t).append(&geo, &Matrix4::identity());
}

/// A lit box (a light fitting), as `Gen::cbox`.
#[allow(clippy::too_many_arguments)]
fn gbox(g: &mut Gen, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
    let m = f.mat((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
    g.p.glow(hex).cuboid_m(&m, v3((x1 - x0).abs(), y1 - y0, (z1 - z0).abs()), (1.0, 1.0, 1.0));
}

#[cfg(test)]
mod tests {
    use crate::tex::{slot_uv, F_SUPER_KIT, F_SUPER_LOBBY, F_SUPER_WIN_A, F_SUPER_WIN_B};

    /// Both supermarkets have their pair of automatic doors: two leaves of glass meeting in the
    /// middle of the doorway and sliding apart along the front, the lobby behind them, and shop
    /// windows of their own (each shop showing both halves of the offers).
    #[test]
    fn the_supermarkets_have_sliding_doors_and_shop_windows() {
        for (name, x, z) in [("Kwik Valu", -1081.0f32, -512.0f32), ("Savemore", -433.0, -516.0)] {
            let (ci, cj) = crate::grid::cell_of(x, z);
            let mut found = None;
            for (di, dj) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                let (_, p) = crate::town::gen_cell(ci + di, cj + dj);
                if !p.sliders.is_empty() {
                    found = Some(p);
                    break;
                }
            }
            let p = found.unwrap_or_else(|| panic!("{name}: no sliding doors near ({x}, {z})"));
            assert_eq!(p.sliders.len(), 2, "{name}: two leaves");
            let (a, b) = (&p.sliders[0], &p.sliders[1]);
            println!("{name}: doors at ({:.1}, {:.2}, {:.1}), opening along ({:.2}, {:.2})", a.at.x, a.at.y, a.at.z, a.dir.x, a.dir.z);
            assert!((a.at - b.at).norm() < 1e-3, "{name}: the leaves meet in the middle");
            assert!(a.dir.dot(&b.dir) < -0.99 && a.dir.y.abs() < 1e-4, "{name}: they slide apart, level");
            assert!((a.sense - a.at).norm() < 0.5, "{name}: watched at the doorway");
            for s in [a, b] {
                assert!(s.leaf.glass.iter().any(|g| !g.1.is_empty()), "{name}: a leaf is glazed");
                assert!(s.travel > 0.9 && s.travel < 1.2);
                // written about its own place: nothing of it further away than the leaf is tall
                let far = s.leaf.tex.iter().flat_map(|t| t.1.v.iter()).chain(s.leaf.glass.iter().flat_map(|t| t.1.v.iter())).map(|v| v.position.norm()).fold(0.0f32, f32::max);
                assert!(far < 2.9, "{name}: a leaf reaches {far} m from its pivot");
            }
            // the windows, the lobby's wall and the kit, each from its own slot
            let atlas = p.tex.iter().find(|t| t.0 == crate::tex::T_ATLAS3).map(|t| &t.1).expect("the front's slots");
            let uses = |slot: usize| {
                let (_, u0, v0, u1, v1) = slot_uv(slot);
                atlas.v.iter().any(|v| v.tex_coord.x >= u0 && v.tex_coord.x <= u1 && v.tex_coord.y >= v0 && v.tex_coord.y <= v1)
            };
            for (slot, what) in [(F_SUPER_WIN_A, "window A"), (F_SUPER_WIN_B, "window B"), (F_SUPER_LOBBY, "the lobby"), (F_SUPER_KIT, "the kit")] {
                assert!(uses(slot), "{name}: {what}");
            }
        }
    }
}
