//! The map seen from a long way off: for any cell, a cheap stand-in for what `gen_cell` will
//! build there, worked out from the same plan and rules without building the cell. Buildings
//! are plain boxes with a roof colour, a little smaller than the real thing so that they are
//! hidden inside it once the real cell is loaded; trees, woods and hedges are low blobs and
//! strips that the renderer leaves out wherever the real cell is drawn (`render.rs`,
//! `far_terrain`).
use super::*;
use super::graph::{abutment_square, field_at, field_land, field_poly, flats_on, folly_face, front_bulbs, gate_half, ground_tex, hill_cover, hill_wood, inside, kept_clear, lamp_off, lamp_spots, off_road, pieces, scatter, terrace_garden, viaduct_piers, water_kind, water_square, Flats, FIELD, FLATS_DECK, FLATS_TOWER, VIADUCT_PIER};
use crate::grid::{road_x, road_z, CELL};
use crate::math::hash;
use crate::meshgen::Geo;
use crate::roads::layout::{Land as Use2, PlotKind};
use crate::roads::{self, add, dist, ground, left, lerp, mul, sub, unit, Class, Net, P};

#[derive(Default)]
pub struct FarCell {
    /// Buildings and structures (palette colours). Safe to draw under the real cell.
    pub(crate) hard: Geo,
    /// Trees, woods, hedges and walls, and the low landmarks (whose boxes cannot be made to sit
    /// inside the real buildings). Only for cells that are not loaded.
    pub(crate) soft: Geo,
    /// What is lit after dark, as specks in palette colours drawn with the street lamps'
    /// material and shown only after dark: windows on the fronts of the houses' boxes and the
    /// warning lights on the stacks (safe to draw over the real cell: a window is inside the
    /// real house)...
    pub(crate) lit: Geo,
    /// ... and the street lamps and the illuminations along the Front (only where the real cell,
    /// which has its own, is not loaded).
    pub(crate) lit_soft: Geo,
    /// What the middle of the block is covered with (a tiling texture id).
    pub(crate) inner: usize,
    /// What lies between the block and the carriageway.
    pub verge: usize,
}

pub(super) fn col(g: &mut Geo, hex: u32) -> &mut Geo {
    g.uv_fix = Some(pal_uv(hex));
    g
}

/// A tree as a blob on the ground: broadleaf (a flattened ball) or, `pine`, a cone.
pub(super) fn blob(g: &mut Geo, x: f32, z: f32, h: f32, pine: bool, shade: u32) {
    let y = ground_y(x, z);
    let hex = if pine { [0x24402a, 0x1f3826, 0x2a4630][shade as usize % 3] } else { [0x35542b, 0x2f4a26, 0x3d5c2e, 0x2a4322][shade as usize % 4] };
    if pine {
        col(g, hex).prism(&tr(x, y + h * 0.18, z), h * 0.26, 0.05, h * 0.82, 6, false);
    } else {
        g.ball(v3(x, y + h * 0.62, z), v3(h * 0.42, h * 0.4, h * 0.42), 6, 4, pal_uv(hex));
    }
}

/// The skyline: the tiles the distant map draws wherever the camera is (`render::far`, its own
/// layer of nodes beside the square of tiles round the camera, so that the client culls it as a
/// whole when it is out of view): every tile a `hill` covers, and the tiles of the named places
/// whose kind stands on the skyline (`PlaceKind::skyline`: Beck Lane Ground, whose stands and
/// floodlit roofs are seen from across the town; a tall landmark, the power station's cooling
/// towers or the mast on Raven Howe, would be that flag on its kind, its stand-in being its
/// kind's `far` as ever). Their stand-ins are the ordinary far tiles (`far_cell`), which lie inside
/// or under the real things, so nothing pops or shows through when the real tiles load. Not the
/// camera's far plane: on WebGPU that only ever bounded the culling frustum, which Bevy tests
/// without its far plane, and the projection has none (`webgpu/src/sky.rs`).
pub fn skyline_cells() -> &'static Vec<(i32, i32)> {
    static C: std::sync::OnceLock<Vec<(i32, i32)>> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        let kinds: Vec<&str> = super::places::KINDS.iter().filter(|k| k.skyline).map(|k| k.name).collect();
        skyline_of(crate::roads::net(), &kinds)
    })
}

/// The skyline of a network with these kinds of place on it (`skyline_cells`).
pub(crate) fn skyline_of(n: &crate::roads::Net, kinds: &[&str]) -> Vec<(i32, i32)> {
    let mut v = super::quarry::hill_cells(n);
    for pl in n.layout.places.iter().filter(|p| kinds.contains(&p.kind.as_str())) {
        // (a site reaches `half` either way from its point, and may lie across tiles)
        let r = pl.half.max(1.0);
        let (c0, c1) = (crate::grid::cell_of(pl.x - r, pl.z - r), crate::grid::cell_of(pl.x + r, pl.z + r));
        for cj in c0.1..=c1.1 {
            for ci in c0.0..=c1.0 {
                if !v.contains(&(ci, cj)) {
                    v.push((ci, cj));
                }
            }
        }
    }
    v
}

/// The stand-in for a cell. Cheap: a few height samples and a handful of boxes.
pub fn far_cell(ci: i32, cj: i32) -> FarCell {
    far_tile(ci, cj)
}

/// The low-detail ground of a tile for the far map: the land in four squares, and the roads
/// across it as plain strips. `sink`: how far below the true height it is drawn, and further
/// wherever a flat forty-metre square would stand proud of the ground (`ground::far_drop`: the
/// far map is drawn under the loaded tiles too, and stood up through them on the moor's hollows
/// and The Quarry's foot, over a car, a horse and trap and the camera).
pub fn far_ground_graph(p: &mut Parts, ci: i32, cj: i32, sink: f32) {
    let n = roads::net();
    let (x0, z0) = (road_x(ci), road_z(cj));
    if x0 > n.layout.shore(z0 + 40.0) + 60.0 {
        return;
    }
    const H: f32 = 40.0;
    let gr = ground::ground();
    for j in 0..2 {
        for i in 0..2 {
            let (xa, za) = (x0 + i as f32 * H, z0 + j as f32 * H);
            // where a beck runs, on the four-metre lattice, so that the land does not bridge its
            // channel (and cover it, and its water, from close to), with the water in them
            // and by a bridge, so that the embankments do not reach out over the way under it
            // (a 40 m square from the top of an embankment to the road below stood over that road)
            let by_bridge = gr.decks.iter().any(|d| !d.viaduct && dist(d.at, [xa + H * 0.5, za + H * 0.5]) < d.half + 60.0 + H);
            let m = if by_bridge || gr.near_beck(n, xa + H * 0.5, za + H * 0.5, H * 0.75) { (H / ground::STEP) as usize } else { 1 };
            let s = H / m as f32;
            let at = |a: usize, b: usize| (xa + a as f32 * s, za + b as f32 * s);
            let ys: Vec<f32> = (0..(m + 1) * (m + 1)).map(|k| { let (x, z) = at(k % (m + 1), k / (m + 1)); ground::land(x, z) }).collect();
            for b in 0..m {
                for a in 0..m {
                    let q = [(a, b + 1), (a + 1, b + 1), (a + 1, b), (a, b)];
                    let c = [xa + (a as f32 + 0.5) * s, za + (b as f32 + 0.5) * s];
                    let t = ground_tex(n, c);
                    let (tu, tv) = tile_m(t);
                    let v = q.map(|k| { let (x, z) = at(k.0, k.1); v3(x, ys[k.1 * (m + 1) + k.0] - sink - ground::far_drop(x, z), z) });
                    match ground::abutment_line(&v.map(|q| [q.x, q.z])).filter(|_| m > 1) {
                        Some(line) => abutment_square(p, &|q| ground_tex(n, q), v, line, sink + ground::far_drop(c[0], c[1])),
                        None => p.tex(t).quad(v, v.map(|q| (q.x / tu, q.z / tv))),
                    }
                    // the harbour's water and the becks' (the sea is the renderer's, from the
                    // shore out)
                    if c[0] < n.layout.shore(c[1]) {
                        let corners = q.map(|k| { let (x, z) = at(k.0, k.1); (ground::water_level(x, z), ys[k.1 * (m + 1) + k.0]) });
                        if let Some((wy, body)) = water_square(c, corners) {
                            let (wu, wv) = tile_m(T_WATER);
                            let v = std::array::from_fn::<_, 4, _>(|k| v3(v[k].x, wy[k] - sink - ground::far_drop(v[k].x, v[k].z), v[k].z));
                            p.water(water_kind(body)).quad(v, v.map(|q| (q.x / wu, q.z / wv)));
                        }
                    }
                }
            }
        }
    }
    let (tu, tv) = tile_m(T_TARMAC);
    for e in n.edges_in(x0, z0, x0 + CELL, z0 + CELL) {
        let ed = &n.edges[e as usize];
        if matches!(ed.class, Class::Alley | Class::Path | Class::Track) {
            continue;
        }
        let half = ed.class.half();
        let m = ed.pts.len();
        let mut k = 0;
        while k + 1 < m {
            let k2 = (k + 3).min(m - 1);
            let (a, b) = (ed.pts[k], ed.pts[k2]);
            if inside(x0, z0, lerp(a, b, 0.5)) {
                let l = mul(left(unit(sub(b, a))), half);
                let (ya, yb) = (gr.ys[e as usize][k] - sink - ground::far_drop(a[0], a[1]) + 0.25, gr.ys[e as usize][k2] - sink - ground::far_drop(b[0], b[1]) + 0.25);
                let v = [v3(a[0] + l[0], ya, a[1] + l[1]), v3(a[0] - l[0], ya, a[1] - l[1]), v3(b[0] - l[0], yb, b[1] - l[1]), v3(b[0] + l[0], yb, b[1] + l[1])];
                p.tex(T_TARMAC).quad(v, v.map(|q| (q.x / tu, q.z / tv)));
            }
            k = k2;
        }
    }
}

/// A speck of light for the far map's night: a small box at a point, `w` wide.
fn speck(g: &mut crate::meshgen::Geo, hex: u32, c: V3, w: f32) {
    far::col(g, hex).cuboid(c, v3(w, w, w));
}

/// A box in a site's frame from (x0, z0) to (x1, z1), `h` high, set on the ground at its middle
/// and a little inside the real thing.
fn site_box(g: &mut crate::meshgen::Geo, f: &F, (x0, z0, x1, z1): (f32, f32, f32, f32), h: f32, hex: u32) {
    let (mx, mz) = f.p((x0 + x1) * 0.5, (z0 + z1) * 0.5);
    let gy = ground_y(mx, mz);
    g.uv_fix = Some(pal_uv(hex));
    g.cuboid_m(&f.mat((x0 + x1) * 0.5, gy + h * 0.5 - 0.6, (z0 + z1) * 0.5), v3((x1 - x0 - 1.2).max(0.4), h, (z1 - z0 - 1.2).max(0.4)), (1.0, 1.0, 1.0));
}

/// The far map's stand-in for a landmark. The cooling towers and the gas holder are drums a
/// little lower and smaller than the real thing (`hard`: they show from kilometres off); the
/// lower buildings are boxes that are drawn only where the real tile is not (`soft`), so that
/// they are there from a distance and never show through the real thing close to. After dark the
/// stack and the towers carry red warning lights (`lit`).
fn place_far(out: &mut FarCell, pl: &roads::layout::Place) {
    match place_kind(&pl.kind).far {
        Some(far) => far(out, pl),
        None => old_far(out, pl),
    }
}

/// The stand-ins not yet in the table of kinds (`places::KINDS`).
fn old_far(out: &mut FarCell, pl: &roads::layout::Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    const STONE: u32 = 0x8a857a;
    const BRICK: u32 = 0x8a5a48;
    const SLATE: u32 = 0x4a4e55;
    match pl.kind.as_str() {
        "power" => {
            for (x, z) in [(pl.x - 13.0, pl.z - 8.0), (pl.x + 12.0, pl.z - 12.0)] {
                let gy = ground_y(x, z);
                far::col(&mut out.hard, 0xb8b4aa).prism(&tr(x, gy, z), 9.0, 7.0, 34.0, 10, false);
                for a in [0.0f32, 2.1, 4.2] {
                    speck(&mut out.lit, 0xff2a10, v3(x + 11.2 * a.cos(), gy + 38.3, z + 11.2 * a.sin()), 0.7);
                }
            }
            let (x, z) = (pl.x + 18.0, pl.z + 16.0);
            let gy = ground_y(x, z);
            for y in [30.0, 55.4] {
                speck(&mut out.lit, 0xff2a10, v3(x, gy + y, z), if y > 50.0 { 1.2 } else { 0.9 });
            }
        }
        "gasworks" => {
            let (x, z) = (pl.x - 6.0, pl.z - 4.0);
            far::col(&mut out.hard, 0x6a7a6a).prism(&tr(x, ground_y(x, z), z), 12.0, 12.0, 12.0, 12, false);
        }
        "church" => {
            site_box(&mut out.soft, &f, (-8.0, -2.0, 16.0, 10.0), 11.0, STONE);
            site_box(&mut out.soft, &f, (16.0, 0.5, 22.0, 7.5), 8.0, STONE);
            site_box(&mut out.soft, &f, (-14.0, 1.0, -8.0, 7.0), 19.0, STONE);
        }
        "market" => {
            site_box(&mut out.soft, &f, (-24.0, 20.5, 24.0, 30.5), 9.6, BRICK);
            site_box(&mut out.soft, &f, (-31.0, -24.0, -21.0, 18.0), 9.6, BRICK);
        }
        "postoffice" | "chippy" => {
            site_box(&mut out.soft, &f, (-24.0, -28.5, 24.0, -18.5), 7.5, BRICK);
            site_box(&mut out.soft, &f, (-24.0, 18.5, 24.0, 28.5), 6.6, BRICK);
        }
        "shops" => site_box(&mut out.soft, &f, (-24.0, -14.0, 24.0, -4.0), 6.6, BRICK),
        "pub" => site_box(&mut out.soft, &f, (-27.0, -28.0, -15.0, -18.0), 8.0, BRICK),
        "busstation" => site_box(&mut out.soft, &f, (-26.0, 1.0, 26.0, 9.0), 4.2, SLATE),
        // the plots' sheds and lofts, and their bean rows and sunflowers, as low boxes
        "allotments" => {
            for (r, h, hex) in super::places::allot::far_boxes(&f) {
                site_box(&mut out.soft, &f, r, h, hex);
            }
        }
        // the gatehouse (`town/gatehouse.rs`) and its lodge wings
        "prison" => {
            site_box(&mut out.soft, &f, (-8.6, -29.6, 8.6, -19.4), 10.0, STONE);
            site_box(&mut out.soft, &f, (-14.6, -28.4, 14.6, -21.4), 6.0, STONE);
        }
        "station" => station::station_far(out, pl.x, pl.z),
        "football" => super::stadium::far(out, pl),
        // the places without a site of their own (`far_tile` asks for those in its tile)
        "viaduct" => {
            // the deck as a slab and the piers as posts, inside the real ones; its lamps
            let (n, gr) = (roads::net(), ground::ground());
            let Some(d) = gr.decks.iter().filter(|d| d.viaduct).min_by(|a, b| dist(a.at, [pl.x, pl.z]).total_cmp(&dist(b.at, [pl.x, pl.z]))) else { return };
            let ed = &n.edges[d.e as usize];
            let w = ground::viaduct_half(ed.class) - 0.3;
            let piers = viaduct_piers(d);
            for (i, p) in piers.windows(2).enumerate() {
                let ((a, dir), (b, _)) = (ed.at(p[0]), ed.at(p[1]));
                let (ya, yb) = (gr.profile(n, d.e, p[0]), gr.profile(n, d.e, p[1]));
                let m = lerp(a, b, 0.5);
                let y = (ya + yb) * 0.5;
                let fr = F::free(m[0], m[1], dir[0], dir[1]);
                far::col(&mut out.hard, BRICK).cuboid_m(&fr.mat(0.0, y - 1.2, 0.0), v3(dist(a, b), 1.8, w * 2.0), (1.0, 1.0, 1.0));
                if i > 0 {
                    let foot = ground::land(a[0], a[1]) - 1.0;
                    if ya - 2.0 > foot + 1.0 {
                        let fp = F::free(a[0], a[1], dir[0], dir[1]);
                        far::col(&mut out.hard, BRICK).cuboid_m(&fp.mat(0.0, (foot + ya - 2.0) * 0.5, 0.0), v3(VIADUCT_PIER * 1.6, ya - 2.0 - foot, w * 2.0), (1.0, 1.0, 1.0));
                    }
                }
                if i % 2 == 0 {
                    let side = if i % 4 == 0 { 1.0 } else { -1.0 };
                    let q = add(m, mul(left(dir), side * (ed.class.corridor() - 0.35)));
                    speck(&mut out.lit_soft, 0xffb45a, v3(q[0], y + 7.93, q[1]), 1.1);
                }
            }
        }
        "phonebox" => {
            let gy = ground_y(pl.x, pl.z) + PAVE_Y;
            far::col(&mut out.hard, 0x8a1810).cuboid(v3(pl.x, gy + 1.15, pl.z), v3(0.8, 2.3, 0.8));
            speck(&mut out.lit, 0xfff2d8, v3(pl.x, gy + 1.5, pl.z), 0.6);
        }
        "gate" => {
            let (l, half) = (left(pl.face), gate_half(roads::net(), pl.x, pl.z));
            for side in [-1.0f32, 1.0] {
                let (x, z) = (pl.x + l[0] * side * half, pl.z + l[1] * side * half);
                far::col(&mut out.hard, 0x77736a).cuboid(v3(x, ground_y(x, z) + 0.7, z), v3(0.36, 1.4, 0.36));
            }
        }
        "hide" => {
            super::camp::far(out, pl.x, pl.z, pl.face);
            // the fence round its grazing, as low strips where the real tile is not
            let n = roads::net();
            for a in n.layout.areas.iter().filter(|a| a.kind == "paddock" && dist(roads::poly_centroid(&a.poly), [pl.x, pl.z]) < 200.0) {
                for k in 0..a.poly.len() {
                    let (p, q) = (a.poly[k], a.poly[(k + 1) % a.poly.len()]);
                    let m = lerp(p, q, 0.5);
                    let d = unit(sub(q, p));
                    let fr = F::free(m[0], m[1], d[0], d[1]);
                    far::col(&mut out.soft, 0x6b5236).cuboid_m(&fr.mat(0.0, ground_y(m[0], m[1]) + 0.8, 0.0), v3(dist(p, q), 0.5, 0.08), (1.0, 1.0, 1.0));
                }
            }
        }
        // the shooting box: its walls and dome, a little inside the real ones, always drawn
        // (a light box on the hillside from the town; it must not pop in at 320 m)
        "folly" => {
            let f = F::facing(pl.x, pl.z, folly_face(roads::net(), pl.x, pl.z));
            let gy = places::folly_base(&f);
            far::col(&mut out.hard, 0xb0a07e).cuboid_m(&f.mat(0.0, gy + 1.7, 0.0), v3(4.3, 3.6, 4.3), (1.0, 1.0, 1.0));
            let quarter = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
            far::col(&mut out.hard, 0xa8987a).prism(&(f.mat(0.0, gy + 3.5, 0.0) * quarter), 2.8, 0.2, 2.1, 4, true);
        }
        // the soft clocks' dead oak: a grey pole inside its trunk, where the real tile is not (in
        // the pines' blobs it is hardly seen; the clocks themselves are too small to stand in)
        "clocks" => {
            if let Some(l) = crate::clocks::layout() {
                far::col(&mut out.soft, 0x77736a).cuboid(v3(pl.x, l.y + 2.2, pl.z), v3(0.5, 4.4, 0.5));
            }
        }
        // the farmhouse and the barns (`town/farm.rs`)
        "farm" => super::farm::far(out, pl),
        // a door is the house's, which has its own box
        _ => {}
    }
}

/// The roof of a stand-in house (`far_tile`): the real roof's pitch (`rise` over half the depth,
/// ridge along the frontage, hipped or gabled) on a box `w` by `d` drawn half a metre in from the
/// real walls, its eaves at `ye`, so that it stays inside the real roof.
fn far_roof(g: &mut crate::meshgen::Geo, f: &F, w: f32, d: f32, ye: f32, rise: f32, hip: bool) {
    let half = d * 0.5;
    let t = half - 0.5;
    let yr = ye + rise * t / half;
    let (a, b) = (0.5, w - 0.5);
    let (ra, rb) = if hip { ((a + t).min(w * 0.5), (b - t).max(w * 0.5)) } else { (a, b) };
    let (z0, z1) = (0.5, d - 0.5);
    let v = |x: f32, y: f32, z: f32| f.v(x, y, z);
    g.quad([v(a, ye, z0), v(ra, yr, half), v(rb, yr, half), v(b, ye, z0)], [(0.0, 0.0); 4]);
    g.quad([v(b, ye, z1), v(rb, yr, half), v(ra, yr, half), v(a, ye, z1)], [(0.0, 0.0); 4]);
    g.quad([v(a, ye, z0), v(a, ye, z1), v(ra, yr, half), v(ra, yr, half)], [(0.0, 0.0); 4]);
    g.quad([v(b, ye, z1), v(b, ye, z0), v(rb, yr, half), v(rb, yr, half)], [(0.0, 0.0); 4]);
}

/// The far map's stand-in for a tile: its houses as plain boxes with roofs, its woods as blobs,
/// and after dark its lit windows and street lamps as specks.
pub(super) fn far_tile(ci: i32, cj: i32) -> FarCell {
    let n = roads::net();
    let (x0, z0) = (road_x(ci), road_z(cj));
    let mut out = FarCell { inner: T_GRASS, verge: T_GRASS, ..Default::default() };
    for i in n.plots_in(x0, z0, x0 + CELL, z0 + CELL) {
        let p = &n.plots[i as usize];
        let (ez, ex) = ((p.nx, p.nz), (p.nz, -p.nx));
        // The stand-in is drawn whatever is loaded, so it must lie wholly inside the real
        // building: the box half a metre in from its walls and under its eaves, the roof the
        // real roof's shape half a metre lower. Every builder's frame starts at the left end of
        // the plot's frontage (`build_plot`), and so does this one.
        // (frontage, depth, set back from the pavement, moved along the frontage, height to the
        // eaves, wall, roof, the roof's rise (0: flat) and whether it is hipped)
        let flats = |s: (f32, f32), d: f32, h: f32| (24.0, d, s.0, s.1, h, 0x9a9890, 0x55524c, 0.0, false);
        let (w, d, back, shift, h, wall, roof, rise, hip) = match p.kind {
            PlotKind::Terrace | PlotKind::Cottage => (4.8, 8.0, terrace_garden(n, i), 0.0, 5.6, 0x8a5a48, 0x4a4e55, 2.4, false),
            PlotKind::Semi | PlotKind::Detached => (12.0, 7.5, 5.3, 0.0, 5.4, 0xb9a48c, 0x8a4a34, 2.5, true),
            PlotKind::Row => (6.0 * (p.w / 6.0).round(), 7.5, 5.3, 0.0, 5.4, 0xb9a48c, 0x8a4a34, 2.5, true),
            PlotKind::Garages => (18.0, 6.0, 8.5, 0.0, 2.4, 0x8a5a48, 0x3a3a3a, 0.0, false),
            PlotKind::Shop => (6.0, 10.0, 0.0, 0.0, 6.6, 0x8a5a48, 0x55524c, 0.0, false),
            PlotKind::Guest => (6.0, 10.0, 0.0, 0.0, 8.4, 0xb8a090, 0x4a4e55, 3.0, false),
            PlotKind::Shed => (24.0, 20.0, 6.0, 0.0, 6.0, 0x8d9aa0, 0x6f777c, 2.2, false),
            PlotKind::Flats => match flats_on(n, i) {
                Flats::Tower(floors) => flats(FLATS_TOWER, 18.0, 3.2 + floors as f32 * 2.8),
                Flats::Deck(floors) => flats(FLATS_DECK, 9.0, floors as f32 * 2.8),
            },
            PlotKind::Place => {
                place_far(&mut out, &n.layout.places[p.place as usize]);
                continue;
            }
        };
        let f = F::free(p.x - ex.0 * p.w * 0.5 + ez.0 * back, p.z - ex.1 * p.w * 0.5 + ez.1 * back, ex.0, ex.1).shift(shift);
        let (mx, mz) = f.p(w * 0.5, d * 0.5);
        let gy = ground_y(mx, mz);
        let g = &mut out.hard;
        g.uv_fix = Some(pal_uv(wall));
        g.cuboid_m(&f.mat(w * 0.5, gy + h * 0.5 - 0.5, d * 0.5), v3(w - 1.0, h, d - 1.0), (1.0, 1.0, 1.0));
        if rise > 0.0 {
            g.uv_fix = Some(pal_uv(roof));
            far_roof(g, &f, w, d, gy + h - 0.5, rise, hip);
        }
        // lit windows, on the front of the box (which is half a metre behind the real front, so
        // the specks are inside the real house once it is there): one in three or so, by hash;
        // a shop's whole window, the works' floodlights over their doors
        let (per, rows, glow): (f32, &[f32], u32) = match p.kind {
            PlotKind::Terrace | PlotKind::Cottage | PlotKind::Guest => (4.8, &[1.6, 4.3], 0x7a6040),
            PlotKind::Semi | PlotKind::Detached | PlotKind::Row => (6.0, &[1.5, 4.1], 0x7a6040),
            PlotKind::Shop => (6.0, &[1.6], 0x8a7a5a),
            PlotKind::Flats => (4.0, &[4.5, 9.0, 13.5, 18.0, 22.5, 27.0][..((h / 4.5) as usize).min(6)], 0x6a6050),
            PlotKind::Shed => (12.0, &[6.4], 0xc08040),
            _ => (0.0, &[], 0),
        };
        if per > 0.0 {
            let k = ((w / per).round() as usize).max(1);
            for (r, y) in rows.iter().enumerate() {
                for b in 0..k {
                    let hsh = hash(n.plot_key(i), (r * 16 + b) as i32, 611);
                    if hsh % 100 >= if p.kind == PlotKind::Shed { 90 } else { 38 } {
                        continue;
                    }
                    let x = (b as f32 + 0.5) * per;
                    let tint = if hsh % 7 == 0 { 0x4a5a7a } else { glow };
                    let m = f.mat(x, gy + y - 0.5, 0.48);
                    let ww = if p.kind == PlotKind::Shop { 2.6 } else { 0.9 };
                    out.lit.uv_fix = Some(pal_uv(tint));
                    out.lit.cuboid_m(&m, v3(ww, 0.8, 0.05), (1.0, 1.0, 1.0));
                }
            }
        }
    }
    // the places without a site: their stand-ins are worked out from their point
    // a hill's crag (`quarry::far`): the far ground's 40 m squares turn the face to a smooth
    // slope, so its rock stands in, always drawn, a little inside the real blocks
    super::quarry::far(&mut out.hard, n, x0, z0);
    for pl in n.layout.places.iter().filter(|p| p.half == 0.0 && inside(x0, z0, [p.x, p.z])) {
        place_far(&mut out, pl);
    }
    // Mallone's warehouse on the staithe and its two cranes (`town/docks.rs`), drawn only where
    // the real tile is not: the warehouse is hollow
    if let Some((ox, oz, gy)) = crate::docks::origin().filter(|o| inside(x0, z0, [o.0, o.1])) {
        use crate::docks::*;
        far::col(&mut out.soft, 0x7d868c).cuboid(v3(ox, gy + EAVES * 0.5 - 0.3, oz), v3(HALF_X * 2.0 - 0.6, EAVES, HALF_Z * 2.0 - 0.6));
        far::col(&mut out.soft, 0x6a7074).cuboid(v3(ox, gy + EAVES + 0.7, oz), v3(HALF_X * 2.0 - 0.6, 1.6, HALF_Z * 1.4));
        for (x, z) in [(-30.0, 31.0), (31.0, 30.0)] {
            let (cx, cz) = (ox + x, oz + z);
            far::col(&mut out.soft, 0xc9a53a).cuboid(v3(cx, gy + 5.5, cz), v3(6.0, 11.0, 6.0));
            far::col(&mut out.soft, 0xc9a53a).cuboid(v3(cx, gy + 19.0, cz + 10.0), v3(0.9, 14.0, 0.9));
        }
        for (x, z) in LAMPS {
            speck(&mut out.lit_soft, 0xffb45a, v3(ox + x, gy + LAMP_H - 0.1, oz + z), 1.1);
        }
    }
    // the street lamps, where the tile puts them (`lamp_spots`), and coloured bulbs strung along
    // the Front
    for e in n.edges_in(x0, z0, x0 + CELL, z0 + CELL) {
        let ed = &n.edges[e as usize];
        let c = ed.class;
        let town_class = matches!(c, Class::Main | Class::Street | Class::Estate | Class::Terrace | Class::Dual);
        if !town_class && c != Class::A {
            continue;
        }
        for (at, side) in lamp_spots(n, e) {
            let (p, d) = ed.at(at);
            if !inside(x0, z0, p) {
                continue;
            }
            let q = add(p, mul(left(d), side * lamp_off(c)));
            let gy = ground_y(q[0], q[1]);
            speck(&mut out.lit_soft, 0xffb45a, v3(q[0], gy + 7.93, q[1]), 1.1);
            // and the pool of sodium light it throws on the road (seen from afar, the streets
            // are lines of orange)
            let r = 6.5;
            out.lit_soft.uv_fix = Some(pal_uv(0x3a1c06));
            out.lit_soft.quad_n([v3(p[0] - r, gy + 0.05, p[1] + r), v3(p[0] + r, gy + 0.05, p[1] + r), v3(p[0] + r, gy + 0.05, p[1] - r), v3(p[0] - r, gy + 0.05, p[1] - r)], [(0.0, 0.0); 4], [Vector3::y(); 4]);
        }
        if n.name(e) == "The Front" {
            for (q, y, hex) in front_bulbs(n, e, x0, z0) {
                speck(&mut out.lit_soft, hex, v3(q[0], y, q[1]), 0.4);
            }
        }
    }
    // woods
    let lay = &n.layout;
    scatter(x0, z0, 20.0, 414, |p, h| {
        if lay.land(p) != Use2::Country || p[0] > lay.shore(p[1]) - 70.0 {
            return;
        }
        let land = field_land(field_at(p).0);
        // (on a hill, where its wood is: `hill_wood`, as the near tile plants it)
        let wooded = if hill_cover(p).is_some() { hill_wood(p, land) } else { matches!(land, Land::Wood | Land::Pines) };
        // (the stand-in keeps off the railway as the trees do, `Gen::tree_kind`)
        if wooded && lay.rail_dist(p, RAIL_TREE_CLEAR + 4.0) >= RAIL_TREE_CLEAR + 4.0 {
            far::blob(&mut out.soft, p[0], p[1], 10.0 + (h % 5) as f32, land == Land::Pines, h % 3);
        }
    });
    far_hedges(&mut out.soft, n, x0, z0);
    out
}

/// The field hedges from afar, where the real tile is not drawn: every 8 m piece of a boundary
/// that is a hedge as a low dark ridge of two faces, as high as the hedge is at its middle and
/// a little wider than its body, in one of a few greens by its line. (Asked of each piece's middle,
/// not every two metres as the tile asks, so a ridge may run a few metres further at a lane.)
fn far_hedges(g: &mut crate::meshgen::Geo, n: &Net, x0: f32, z0: f32) {
    let lay = &n.layout;
    let open = |p: P| lay.land(p) == Use2::Country && p[0] < lay.shore(p[1]) - 70.0;
    let (fi0, fj0) = (((x0 - FIELD) / FIELD).floor() as i32, ((z0 - FIELD) / FIELD).floor() as i32);
    let (fi1, fj1) = (((x0 + CELL + FIELD) / FIELD).floor() as i32, ((z0 + CELL + FIELD) / FIELD).floor() as i32);
    for fj in fj0..=fj1 {
        for fi in fi0..=fi1 {
            let id = (fi, fj);
            let poly = field_poly(id);
            let me = field_land(id);
            let m = poly.len();
            for k in 0..m {
                let ((p, nb), (q, _)) = (poly[k], poly[(k + 1) % m]);
                let other = field_land(nb);
                if nb <= id || me == Land::Moor || other == Land::Moor {
                    continue;
                }
                let len = dist(p, q);
                let near = p[0].max(q[0]) > x0 && p[0].min(q[0]) < x0 + CELL && p[1].max(q[1]) > z0 && p[1].min(q[1]) < z0 + CELL;
                if len < 6.0 || !near {
                    continue;
                }
                let d = unit(sub(q, p));
                let l = hedge::Line::new(p, q, false);
                let lf = left(d);
                let hex = [0x2c4224, 0x31482a, 0x283c20][(l.key % 3) as usize];
                for (s0, s1, _, _) in pieces(0.0, len) {
                    let mid = add(p, mul(d, (s0 + s1) * 0.5));
                    // (nor on the railway or in a farmstead, as the tile's own hedges, `field_boundaries`)
                    if !inside(x0, z0, mid) || !open(mid) || ruggedness(mid[0], mid[1]) > 0.4 || !off_road(n, mid, 1.5) || kept_clear(mid) || lay.rail_dist(mid, RAIL_HEDGE_CLEAR) < RAIL_HEDGE_CLEAR || super::farm::in_farmstead(mid, 1.0) {
                        continue;
                    }
                    let (h, w) = l.far_shape((s0 + s1) * 0.5);
                    let at = |s: f32, x: f32, y: f32| {
                        let c = add(add(p, mul(d, s)), mul(lf, x));
                        v3(c[0], ground_y(c[0], c[1]) + y, c[1])
                    };
                    let (a0, b0) = (at(s0, w, -0.2), at(s1, w, -0.2));
                    let (a1, b1) = (at(s0, 0.0, h), at(s1, 0.0, h));
                    let (a2, b2) = (at(s0, -w, -0.2), at(s1, -w, -0.2));
                    far::col(g, hex).quad([a0, b0, b1, a1], [(0.0, 0.0); 4]);
                    far::col(g, hex).quad([a1, b1, b2, a2], [(0.0, 0.0); 4]);
                }
            }
        }
    }
}
