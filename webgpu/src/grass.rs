//! Grass you can stand in: tufts and wildflowers scattered over the grass near the camera.
//!
//! The core draws grass as a flat texture. Here every triangle the core gives the grass
//! textures (`T_GRASS`: verges, gardens, the green; `T_FIELD`: pasture) is filed by the 8 m tile
//! it lies in, and for the tiles within reach of the camera a mesh of tufts is made: crossed
//! cards from a small atlas of grass clumps and flowers, placed by a random stream that depends
//! only on the tile, so a tile always grows the same grass. Tiles out of reach are dropped.
//! The foliage material (`leaf.wesl`) bends the tufts in the wind and sinks them into the ground
//! over the last metres of their range, so there is no edge to see, and beyond the first few
//! metres gives them the colour of the ground they grow on, so that blades too thin for a pixel
//! do not flicker against it.
//!
//! At every quality preset (the author's choice: `low` keeps them, harness/tasks/performance.md).
//! Tufts cast no shadows and are not in the core's scene at all.
use crate::mats;
use crate::surfaces::{Foliage, Leaf, Surfaces, GRASS_FADE};
use crate::Feed;
use bevy::{
    asset::RenderAssetUsages,
    camera::primitives::Aabb,
    light::NotShadowCaster,
    mesh::Indices,
    prelude::*,
    render::render_resource::PrimitiveTopology,
};
use chore_core::gfx::Mat;
use chore_core::meshgen::MeshData;
use chore_core::tex;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Side of a tile, metres (the core cuts its ground on the same 8 m lattice).
const TILE: f32 = 8.0;
/// Tiles whose middle is nearer than this have tufts.
const REACH: f32 = GRASS_FADE.1 + 3.0;
/// Tufts per square metre where the grass is thickest.
const DENSITY: f32 = 11.0;
/// Tiles built per frame at most, so walking into new grass never costs a frame.
const PER_FRAME: usize = 3;

/// A triangle of grass: its corners, how thick the grass grows on it (0..1), the mean colour of
/// its texture (`pack_colour`), and the scene node it came from.
struct Tri {
    p: [Vec3; 3],
    lush: f32,
    ground: f32,
    node: u32,
}

/// A colour (sRGB bytes) in one number for a vertex colour channel: six bits a channel, so that
/// it comes through the interpolation between a card's corners unchanged (`leaf.wesl` unpacks
/// it). Without one (-1) a tuft keeps its own colour into the distance.
fn pack_colour(c: Option<[u8; 3]>) -> f32 {
    c.map_or(-1.0, |c| {
        let [r, g, b] = c.map(|v| ((v as f32 / 255.0 * 63.0).round() as u32).min(63));
        ((r * 64 + g) * 64 + b) as f32
    })
}

#[derive(Resource, Default)]
pub struct Grass {
    /// grass triangles by tile
    tiles: HashMap<(i32, i32), Vec<Tri>>,
    /// which tiles each scene node has triangles in
    nodes: HashMap<u32, Vec<(i32, i32)>>,
    /// the tuft meshes that exist
    built: HashMap<(i32, i32), Entity>,
    /// tiles whose triangles changed since they were built
    stale: HashSet<(i32, i32)>,
    atlas: Option<Handle<Image>>,
}

/// What the mirror saw this frame: nodes made (with their surfaces) and nodes removed.
#[derive(Default)]
pub struct Seen {
    pub made: Vec<(u32, Vec<(Arc<MeshData>, Mat)>)>,
    pub gone: Vec<u32>,
}

impl Seen {
    /// Is this a surface grass grows on?
    pub fn wanted(m: &Mat) -> bool {
        matches!(m, Mat::Tex(t) if tex::traits(*t).grass > 0.0)
    }
}

fn tile_of(p: Vec3) -> (i32, i32) {
    ((p.x / TILE).floor() as i32, (p.z / TILE).floor() as i32)
}

impl Grass {
    /// Files the grass triangles of new nodes and forgets those of removed ones.
    pub fn note(&mut self, seen: &mut Seen, mats: &mats::Mats) {
        for node in seen.gone.drain(..) {
            for k in self.nodes.remove(&node).unwrap_or_default() {
                if let Some(v) = self.tiles.get_mut(&k) {
                    v.retain(|t| t.node != node);
                    if v.is_empty() {
                        self.tiles.remove(&k);
                    }
                }
                self.stale.extend((-1..=1).flat_map(|j| (-1..=1).map(move |i| (k.0 + i, k.1 + j))));
            }
        }
        for (node, surfs) in seen.made.drain(..) {
            let mut keys: Vec<(i32, i32)> = vec![];
            for (mesh, mat) in &surfs {
                let (lush, ground) = match mat {
                    Mat::Tex(t) => (tex::traits(*t).grass, pack_colour(mats.mean(*t))),
                    _ => (1.0, -1.0),
                };
                for t in &mesh.t {
                    let p = t.0.map(|i| crate::mirror::v3(&mesh.v[i as usize].position));
                    // the distant land is drawn in great slabs, sunk under the real ground: not that
                    let long = (p[1] - p[0]).length().max((p[2] - p[1]).length()).max((p[0] - p[2]).length());
                    if long > TILE * 1.5 {
                        continue;
                    }
                    let k = tile_of((p[0] + p[1] + p[2]) / 3.0);
                    self.tiles.entry(k).or_default().push(Tri { p, lush, ground, node });
                    if !keys.contains(&k) {
                        keys.push(k);
                    }
                }
            }
            if !keys.is_empty() {
                // (and the tiles round them: where their grass stops may have changed)
                self.stale.extend(keys.iter().flat_map(|k| (-1..=1).flat_map(move |j| (-1..=1).map(move |i| (k.0 + i, k.1 + j)))));
                self.nodes.entry(node).or_default().extend(keys);
            }
        }
    }
}

struct Rng(u32);
impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

/// A slow noise over the map: where the grass grows long and where it is cropped short.
fn patch(x: f32, z: f32) -> f32 {
    let h = |i: i32, j: i32| {
        let mut n = (i as u32).wrapping_mul(0x9e37_79b1) ^ (j as u32).wrapping_mul(0x85eb_ca6b);
        n ^= n >> 15;
        n = n.wrapping_mul(0x2c1b_3c6d);
        n ^= n >> 12;
        (n & 0xffff) as f32 / 65535.0
    };
    let (fx, fz) = (x / 5.0, z / 5.0);
    let (i, j) = (fx.floor(), fz.floor());
    let (u, v) = (fx - i, fz - j);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let (i, j) = (i as i32, j as i32);
    (h(i, j) * (1.0 - u) + h(i + 1, j) * u) * (1.0 - v) + (h(i, j + 1) * (1.0 - u) + h(i + 1, j + 1) * u) * v
}

/// Number of pictures across the atlas: three clumps of grass, then daisies, buttercups, clover.
const KINDS: usize = 6;
const CELL: u32 = 128;

/// The tuft atlas: blades drawn as tapering strokes, dark at the root, with flower heads on
/// the last three.
fn atlas() -> (u32, u32, Vec<u8>) {
    let (w, h) = (CELL * KINDS as u32, CELL);
    let mut px = vec![0u8; (w * h * 4) as usize];
    // (colour everywhere, so the mips do not darken at the edges of the blades)
    for p in px.chunks_exact_mut(4) {
        p.copy_from_slice(&[70, 104, 44, 0]);
    }
    let mut rng = Rng(0x1234_5678);
    let dot = |px: &mut Vec<u8>, x: f32, y: f32, r: f32, c: [f32; 3]| {
        let (x0, x1, y0, y1) = ((x - r).floor() as i32, (x + r).ceil() as i32, (y - r).floor() as i32, (y + r).ceil() as i32);
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                if xx < 0 || yy < 0 || xx >= w as i32 || yy >= h as i32 || (xx as f32 + 0.5 - x).hypot(yy as f32 + 0.5 - y) > r {
                    continue;
                }
                let o = ((yy as u32 * w + xx as u32) * 4) as usize;
                px[o..o + 4].copy_from_slice(&[(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, 255]);
            }
        }
    };
    for kind in 0..KINDS {
        let x0 = (kind as u32 * CELL) as f32;
        let mid = x0 + CELL as f32 * 0.5;
        let blades = if kind < 3 { 44 + kind * 10 } else { 26 };
        for b in 0..blades {
            let root = mid + (rng.f() - 0.5) * CELL as f32 * 0.62;
            let lean = (rng.f() - 0.5) * CELL as f32 * 0.5;
            let tall = CELL as f32 * (0.45 + 0.5 * rng.f()) * if kind >= 3 { 0.7 } else { 1.0 };
            let shade = 0.75 + 0.5 * rng.f();
            let dry = rng.f();
            let steps = 40;
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                // a blade curves over as it rises
                let x = (root + lean * t * t).clamp(x0 + 3.0, x0 + CELL as f32 - 3.0);
                let y = h as f32 - 1.0 - tall * t;
                let green = [0.20 + 0.16 * t + 0.10 * dry * t, 0.31 + 0.22 * t, 0.10 + 0.07 * t];
                dot(&mut px, x, y, 1.25 * (1.0 - t * 0.8) + 0.45, green.map(|c| c * shade));
            }
            // flower heads on some of the stalks
            if kind >= 3 && b % 4 == 0 {
                let (x, y) = ((root + lean).clamp(x0 + 6.0, x0 + CELL as f32 - 6.0), h as f32 - 1.0 - tall);
                match kind {
                    3 => {
                        dot(&mut px, x, y, 3.4, [0.95, 0.95, 0.90]);
                        dot(&mut px, x, y, 1.3, [0.95, 0.78, 0.10]);
                    }
                    4 => dot(&mut px, x, y, 2.6, [0.98, 0.84, 0.08]),
                    _ => dot(&mut px, x, y, 2.8, [0.80, 0.62, 0.74]),
                }
            }
        }
    }
    (w, h, px)
}

/// Is a point (x, z) under a triangle, seen from above?
fn covers(t: &Tri, x: f32, z: f32) -> bool {
    let [a, b, c] = t.p;
    let side = |p: Vec3, q: Vec3| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x);
    let (d0, d1, d2) = (side(a, b), side(b, c), side(c, a));
    let (neg, pos) = (d0 < 0.0 || d1 < 0.0 || d2 < 0.0, d0 > 0.0 || d1 > 0.0 || d2 > 0.0);
    !(neg && pos)
}

/// How far a tuft's card stays inside the grass's own edge, metres, and the least half-width it
/// is narrowed to before it is left out.
const EDGE_IN: f32 = 0.06;
const MIN_WIDE: f32 = 0.05;

/// Where the grass of a tile stops: the pieces of its triangles' sides (on the map) beyond which
/// no other grass lies: a verge's kerb, the paving of a site, a garden path. (The sides two grass
/// triangles share, and the seam where the ground's grass runs under a verge's, are not edges.)
/// Each side is looked at in quarters, a few centimetres out from the middle of each.
fn grass_edges(own: &[Tri], near: &[&Tri]) -> Vec<(Vec2, Vec2)> {
    let mut out = vec![];
    for t in own {
        let (x0, x1) = (t.p.iter().map(|v| v.x).fold(f32::MAX, f32::min) - 0.1, t.p.iter().map(|v| v.x).fold(f32::MIN, f32::max) + 0.1);
        let (z0, z1) = (t.p.iter().map(|v| v.z).fold(f32::MAX, f32::min) - 0.1, t.p.iter().map(|v| v.z).fold(f32::MIN, f32::max) + 0.1);
        // (the grass that could lie beside it)
        let by: Vec<&&Tri> = near
            .iter()
            .filter(|o| !std::ptr::eq(**o, t) && o.p.iter().any(|v| v.x >= x0) && o.p.iter().any(|v| v.x <= x1) && o.p.iter().any(|v| v.z >= z0) && o.p.iter().any(|v| v.z <= z1))
            .collect();
        for k in 0..3 {
            let (a, b, c) = (t.p[k].xz(), t.p[(k + 1) % 3].xz(), t.p[(k + 2) % 3].xz());
            let along = b - a;
            if along.length_squared() < 1e-6 {
                continue;
            }
            // out of the triangle, square to the side
            let mut out_n = along.perp().normalize();
            if out_n.dot(c - a) > 0.0 {
                out_n = -out_n;
            }
            for q in 0..4 {
                let (f0, f1) = (q as f32 / 4.0, (q + 1) as f32 / 4.0);
                let m = a + along * ((f0 + f1) * 0.5) + out_n * 0.04;
                if !by.iter().any(|o| covers(o, m.x, m.y)) {
                    out.push((a + along * f0, a + along * f1));
                }
            }
        }
    }
    out
}

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// The tufts of one tile. A tuft's card is kept inside the grass: narrowed to its distance from
/// the grass's edge (`grass_edges`) less `EDGE_IN`, and left out where that leaves too little,
/// so that none hangs over the paving or a kerb beside a lawn or a verge (V33).
fn build(key: (i32, i32), tiles: &HashMap<(i32, i32), Vec<Tri>>) -> Option<(Mesh, Aabb)> {
    let tris = &tiles[&key];
    let near: Vec<&Tri> = (-1..=1).flat_map(|j| (-1..=1).map(move |i| (key.0 + i, key.1 + j))).filter_map(|k| tiles.get(&k)).flatten().collect();
    let edges = grass_edges(tris, &near);
    let mut rng = Rng((key.0 as u32).wrapping_mul(0x9e37_79b1) ^ (key.1 as u32).wrapping_mul(0x85eb_ca6b) | 1);
    let (mut pos, mut nor, mut uv, mut col, mut idx) = (vec![], vec![], vec![], vec![], vec![]);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for t in tris {
        let (e1, e2) = (t.p[1] - t.p[0], t.p[2] - t.p[0]);
        let n = e1.cross(e2);
        let area = n.length() * 0.5;
        // (only what lies more or less flat: banks and ditches keep their texture)
        if area < 1e-4 || (n.y / (2.0 * area)).abs() < 0.75 {
            continue;
        }
        let want = area * DENSITY * t.lush;
        let count = want.floor() as usize + usize::from(rng.f() < want.fract());
        for _ in 0..count {
            let (mut a, mut b) = (rng.f(), rng.f());
            if a + b > 1.0 {
                (a, b) = (1.0 - a, 1.0 - b);
            }
            let p = t.p[0] + e1 * a + e2 * b;
            let (r1, r2, r3, r4) = (rng.f(), rng.f(), rng.f(), rng.f());
            // long grass in patches, short between them, none on the barest ground
            let long = patch(p.x, p.z);
            if r1 > 0.45 + 0.8 * long {
                continue;
            }
            let flower = r2 < 0.03 + 0.04 * (long - 0.5).max(0.0);
            let kind = if flower { 3 + (r3 * 2.999) as usize } else { (r3 * 2.999) as usize };
            let tall = (0.07 + 0.22 * long * long * long + 0.05 * r4) * if flower { 1.2 } else { 1.0 };
            let wide = (tall * (0.9 + 0.5 * r3)).max(0.1);
            // (inside the grass; the numbers are drawn the same either way, so the tufts away
            // from an edge stay where they were)
            let room = edges.iter().map(|(a, b)| seg_dist(p.xz(), *a, *b)).fold(f32::MAX, f32::min) - EDGE_IN;
            let wide = wide.min(room);
            if wide < MIN_WIDE {
                continue;
            }
            let yaw = r4 * std::f32::consts::TAU;
            let (u0, u1) = (kind as f32 / KINDS as f32, (kind + 1) as f32 / KINDS as f32);
            for turn in 0..2 {
                let a = yaw + turn as f32 * 1.7;
                let side = Vec3::new(a.cos(), 0.0, a.sin()) * wide;
                let base = pos.len() as u32;
                for (s, v) in [(-1.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let q = p + side * s + Vec3::Y * (tall * v - 0.02);
                    lo = lo.min(q);
                    hi = hi.max(q);
                    pos.push([q.x, q.y, q.z]);
                    // lit as the lawn is, with a lean outwards so a tuft has a round to it
                    let n = (Vec3::Y + side * s * 0.6).normalize();
                    nor.push([n.x, n.y, n.z]);
                    uv.push([if s < 0.0 { u0 } else { u1 }, 1.0 - v]);
                    col.push([v, (r1 / (0.45 + 0.8 * long)).min(1.0), tall, t.ground]);
                }
                idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
    }
    if pos.is_empty() {
        return None;
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(Indices::U32(idx));
    // (room for the wind)
    Some((mesh, Aabb::from_min_max(lo - Vec3::splat(0.3), hi + Vec3::splat(0.3))))
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    feed: Res<Feed>,
    tune: Res<crate::sky::Tune>,
    mut grass: ResMut<Grass>,
    mut surfaces: ResMut<Surfaces>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut leaves: ResMut<Assets<Foliage>>,
) {
    let g = &mut *grass;
    if tune.grass < 0.5 {
        for (_, e) in g.built.drain() {
            commands.entity(e).try_despawn();
        }
        return;
    }
    if surfaces.grass.is_none() {
        let (w, h, px) = atlas();
        let mut img = mats::image(w, h, px, true, false);
        img.sampler = bevy::image::ImageSampler::linear();
        let img = images.add(img);
        g.atlas = Some(img.clone());
        surfaces.grass = Some(leaves.add(Foliage {
            base: StandardMaterial {
                base_color_texture: Some(img),
                alpha_mode: AlphaMode::Mask(0.5),
                perceptual_roughness: 0.85,
                reflectance: 0.3,
                // a card seen from either side, with the one normal it was given
                cull_mode: None,
                diffuse_transmission: 0.25,
                ..default()
            },
            // still, until `surfaces::update` gives it the wind (not at all when the page started
            // on the low preset), but sinking out of sight over the last metres all the same
            extension: Leaf { params: Vec4::new(0.0, 0.0, 0.0, tune.leaf_glow), wind: Vec4::new(1.0, 0.0, GRASS_FADE.0, GRASS_FADE.1) },
        }));
    }
    let Some(material) = surfaces.grass.clone() else { return };
    // out of reach, or changed under us: gone (a changed one is made again below)
    let cam = feed.cam;
    let far = |k: &(i32, i32)| ((k.0 as f32 + 0.5) * TILE - cam.x).hypot((k.1 as f32 + 0.5) * TILE - cam.z);
    let stale = std::mem::take(&mut g.stale);
    g.built.retain(|k, e| {
        let keep = far(k) < REACH + TILE && !stale.contains(k);
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });
    // within reach and not there yet: the nearest first
    let (ci, cj) = tile_of(cam);
    let r = (REACH / TILE).ceil() as i32;
    let mut want: Vec<(f32, (i32, i32))> = vec![];
    for j in cj - r..=cj + r {
        for i in ci - r..=ci + r {
            let k = (i, j);
            if g.tiles.contains_key(&k) && !g.built.contains_key(&k) && far(&k) < REACH {
                want.push((far(&k), k));
            }
        }
    }
    want.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, k) in want.into_iter().take(PER_FRAME) {
        let entity = match build(k, &g.tiles) {
            Some((mesh, aabb)) => commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material.clone()), aabb, Transform::IDENTITY, NotShadowCaster)).id(),
            // nothing grows here: remember that with an empty entity
            None => commands.spawn(Transform::IDENTITY).id(),
        };
        g.built.insert(k, entity);
    }
}
