//! Procedural geometry: plain vertex data with no engine types. `Geo` is a mesh under
//! construction; `Geo::build` freezes it into a shared `gfx::Mesh` that the clients upload.
use nalgebra::{Matrix4, Point3, Vector2, Vector3, Vector4};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// One vertex. The tangent's w is the handedness of the bitangent (for normal maps).
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub position: V3,
    pub tex_coord: Vector2<f32>,
    pub normal: V3,
    pub tangent: Vector4<f32>,
}

/// Three vertex indices, counter-clockwise seen from the front.
#[derive(Clone, Copy, Debug)]
pub struct TriangleDefinition(pub [u32; 3]);

/// Which bones move a vertex of a skinned mesh, and how much: up to four, the weights adding up
/// to 255 (an unused slot is bone 0 with weight 0). The bones are indices into the list a skinned
/// scene node carries (`gfx::Skin::bones`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Influence {
    pub bone: [u8; 4],
    pub weight: [u8; 4],
}

/// A finished mesh. `id` is unique for the life of the program, so clients can cache by it.
pub struct MeshData {
    pub id: u64,
    pub v: Vec<Vertex>,
    pub t: Vec<TriangleDefinition>,
    /// One per vertex when the mesh is skinned, empty when it is not (nearly every mesh).
    pub w: Vec<Influence>,
}

use crate::math::{v3, V3};

#[derive(Default, Clone)]
pub struct Geo {
    pub(crate) v: Vec<Vertex>,
    pub(crate) t: Vec<TriangleDefinition>,
    /// When set, every vertex gets this UV (palette lookup).
    pub(crate) uv_fix: Option<(f32, f32)>,
    /// Bone influences, one per vertex, of a skinned mesh read from a file; empty otherwise. The
    /// shape-building functions here know nothing of it.
    pub(crate) w: Vec<Influence>,
}

impl Geo {
    /// Quad with corners in counter-clockwise order when seen from the front.
    pub fn quad(&mut self, p: [V3; 4], uv: [(f32, f32); 4]) {
        let mut n = (p[1] - p[0]).cross(&(p[2] - p[0]));
        if n.norm() < 1e-9 {
            n = (p[2] - p[0]).cross(&(p[3] - p[0]));
        }
        let n = if n.norm() > 1e-9 { n.normalize() } else { Vector3::y() };
        self.quad_n(p, uv, [n; 4]);
    }

    /// Quad with explicit vertex normals (smooth shading, foliage cards).
    /// A quad with its own tangents (open water carries the way it runs in them: see
    /// `town::graph::water_square`).
    pub fn quad_t(&mut self, p: [V3; 4], uv: [(f32, f32); 4], nm: [V3; 4], tan: [Vector4<f32>; 4]) {
        let b = self.v.len() as u32;
        for i in 0..4 {
            self.v.push(Vertex { position: p[i], tex_coord: Vector2::new(uv[i].0, uv[i].1), normal: nm[i], tangent: tan[i] });
        }
        self.t.push(TriangleDefinition([b, b + 1, b + 2]));
        self.t.push(TriangleDefinition([b, b + 2, b + 3]));
    }

    pub fn quad_n(&mut self, p: [V3; 4], uv: [(f32, f32); 4], nm: [V3; 4]) {
        // tangent frame from the UV gradient so normal maps light correctly
        let (e1, e2) = (p[1] - p[0], p[3] - p[0]);
        let (du1, dv1, du2, dv2) = (uv[1].0 - uv[0].0, uv[1].1 - uv[0].1, uv[3].0 - uv[0].0, uv[3].1 - uv[0].1);
        let det = du1 * dv2 - du2 * dv1;
        let mut tan = Vector4::new(1.0, 0.0, 0.0, 1.0);
        if self.uv_fix.is_none() && det.abs() > 1e-9 {
            let t = (e1 * dv2 - e2 * dv1) / det;
            let bt = (e2 * du1 - e1 * du2) / det;
            if let Some(t) = t.try_normalize(1e-9) {
                let w = if nm[0].cross(&t).dot(&bt) < 0.0 { -1.0 } else { 1.0 };
                tan = Vector4::new(t.x, t.y, t.z, w);
            }
        }
        let b = self.v.len() as u32;
        for i in 0..4 {
            self.v.push(Vertex {
                position: p[i],
                tex_coord: match self.uv_fix {
                    Some(f) => Vector2::new(f.0, f.1),
                    None => Vector2::new(uv[i].0, uv[i].1),
                },
                normal: nm[i],
                tangent: tan,
            });
        }
        let ok = |a: V3, b: V3, c: V3| (b - a).cross(&(c - a)).norm() > 1e-9;
        if ok(p[0], p[1], p[2]) {
            self.t.push(TriangleDefinition([b, b + 1, b + 2]));
        }
        if ok(p[0], p[2], p[3]) {
            self.t.push(TriangleDefinition([b, b + 2, b + 3]));
        }
    }

    pub fn quad2(&mut self, p: [V3; 4], uv: [(f32, f32); 4]) {
        self.quad(p, uv);
        self.quad([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]]);
    }

    /// Box of `size` centered at origin, transformed by `m`. `rep` = (u repeat along x, u repeat along z, v repeat along y).
    pub fn cuboid_m(&mut self, m: &Matrix4<f32>, s: V3, rep: (f32, f32, f32)) {
        let (hx, hy, hz) = (s.x * 0.5, s.y * 0.5, s.z * 0.5);
        let p = |x: f32, y: f32, z: f32| m.transform_point(&Point3::new(x * hx, y * hy, z * hz)).coords;
        let (rx, rz, ry) = rep;
        // +z
        self.quad([p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)], [(0., ry), (rx, ry), (rx, 0.), (0., 0.)]);
        // -z
        self.quad([p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)], [(0., ry), (rx, ry), (rx, 0.), (0., 0.)]);
        // +x
        self.quad([p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)], [(0., ry), (rz, ry), (rz, 0.), (0., 0.)]);
        // -x
        self.quad([p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)], [(0., ry), (rz, ry), (rz, 0.), (0., 0.)]);
        // +y
        self.quad([p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)], [(0., rz), (rx, rz), (rx, 0.), (0., 0.)]);
        // -y
        self.quad([p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.)], [(0., rz), (rx, rz), (rx, 0.), (0., 0.)]);
    }

    /// Axis aligned box.
    pub fn cuboid(&mut self, c: V3, s: V3) {
        self.cuboid_m(&Matrix4::new_translation(&c), s, (1.0, 1.0, 1.0));
    }

    pub fn cuboid_rep(&mut self, c: V3, s: V3, rep: (f32, f32, f32)) {
        self.cuboid_m(&Matrix4::new_translation(&c), s, rep);
    }

    /// Tapered prism along +Y from y=0 to y=h (r1 == 0 gives a cone).
    pub fn prism(&mut self, m: &Matrix4<f32>, r0: f32, r1: f32, h: f32, sides: usize, caps: bool) {
        let pt = |x: f32, y: f32, z: f32| m.transform_point(&Point3::new(x, y, z)).coords;
        for i in 0..sides {
            let a0 = i as f32 / sides as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / sides as f32 * std::f32::consts::TAU;
            let (s0, c0, s1, c1) = (a0.sin(), a0.cos(), a1.sin(), a1.cos());
            let (u0, u1) = (i as f32 / sides as f32, (i + 1) as f32 / sides as f32);
            // a1 is counter-clockwise from a0 around +Y when x = sin, z = cos.
            self.quad(
                [pt(s0 * r0, 0.0, c0 * r0), pt(s1 * r0, 0.0, c1 * r0), pt(s1 * r1, h, c1 * r1), pt(s0 * r1, h, c0 * r1)],
                [(u0, 1.0), (u1, 1.0), (u1, 0.0), (u0, 0.0)],
            );
            if caps {
                if r1 > 1e-4 {
                    self.quad([pt(0.0, h, 0.0), pt(s0 * r1, h, c0 * r1), pt(s1 * r1, h, c1 * r1), pt(0.0, h, 0.0)], [(0.5, 0.5); 4]);
                }
                if r0 > 1e-4 {
                    self.quad([pt(0.0, 0.0, 0.0), pt(s1 * r0, 0.0, c1 * r0), pt(s0 * r0, 0.0, c0 * r0), pt(0.0, 0.0, 0.0)], [(0.5, 0.5); 4]);
                }
            }
        }
    }

    pub fn append(&mut self, other: &Geo, m: &Matrix4<f32>) {
        let b = self.v.len() as u32;
        for v in &other.v {
            let mut v = *v;
            v.position = m.transform_point(&Point3::from(v.position)).coords;
            let n = m.transform_vector(&v.normal);
            v.normal = if n.norm() > 1e-9 { n.normalize() } else { v.normal };
            self.v.push(v);
        }
        for t in &other.t {
            self.t.push(TriangleDefinition([t.0[0] + b, t.0[1] + b, t.0[2] + b]));
        }
    }

    /// Skins a stack of rings with smooth (area-weighted) normals.
    ///
    /// Every ring has the same point count. With rings advancing along an axis A, ring points must
    /// run counter-clockwise when (u, v, A) is right-handed, e.g. x->y for rings stacked along +z,
    /// or z->x (x = sin, z = cos) for rings stacked along +y. Two rings at the same place give a
    /// hard crease. `uv(segment, strip)` returns the palette UV of a quad, or None to leave a hole.
    pub fn loft(&mut self, rings: &[Vec<V3>], closed: bool, uv: impl Fn(usize, usize) -> Option<(f32, f32)>, caps: (Option<(f32, f32)>, Option<(f32, f32)>)) {
        let (nr, np) = (rings.len(), rings[0].len());
        let strips = if closed { np } else { np - 1 };
        let mut nm = vec![vec![Vector3::zeros(); np]; nr];
        for r in 0..nr - 1 {
            for i in 0..strips {
                let j = (i + 1) % np;
                let (a, b, c, d) = (rings[r][i], rings[r][j], rings[r + 1][j], rings[r + 1][i]);
                let n = (b - a).cross(&(d - a)) + (d - c).cross(&(b - c));
                nm[r][i] += n;
                nm[r][j] += n;
                nm[r + 1][j] += n;
                nm[r + 1][i] += n;
            }
        }
        let keep = self.uv_fix;
        for r in 0..nr - 1 {
            for i in 0..strips {
                let Some(c) = uv(r, i) else { continue };
                let j = (i + 1) % np;
                let p = [rings[r][i], rings[r][j], rings[r + 1][j], rings[r + 1][i]];
                let face = (p[1] - p[0]).cross(&(p[3] - p[0])) + (p[3] - p[2]).cross(&(p[1] - p[2]));
                if face.norm() < 1e-9 {
                    continue;
                }
                let fnm = face.normalize();
                let f = |v: V3| v.try_normalize(1e-9).unwrap_or(fnm);
                self.uv_fix = Some(c);
                self.quad_n(p, [(0.0, 0.0); 4], [f(nm[r][i]), f(nm[r][j]), f(nm[r + 1][j]), f(nm[r + 1][i])]);
            }
        }
        for (ring, c, flip) in [(&rings[0], caps.0, true), (&rings[nr - 1], caps.1, false)] {
            let Some(c) = c else { continue };
            self.uv_fix = Some(c);
            let mid = ring.iter().fold(Vector3::zeros(), |a, b| a + b) / np as f32;
            for i in 0..np {
                let j = (i + 1) % np;
                if flip {
                    self.quad([mid, ring[j], ring[i], mid], [(0.0, 0.0); 4]);
                } else {
                    self.quad([mid, ring[i], ring[j], mid], [(0.0, 0.0); 4]);
                }
            }
        }
        self.uv_fix = keep;
    }

    /// Smooth tube along +Y in the frame `m`: `sec` = (y, radius x, radius z, centre offset z).
    pub fn tube(&mut self, m: &Matrix4<f32>, sec: &[(f32, f32, f32, f32)], sides: usize, uv: impl Fn(usize, usize) -> Option<(f32, f32)>, caps: (Option<(f32, f32)>, Option<(f32, f32)>)) {
        let rings: Vec<Vec<V3>> = sec
            .iter()
            .map(|s| {
                (0..sides)
                    .map(|k| {
                        let a = k as f32 / sides as f32 * std::f32::consts::TAU;
                        m.transform_point(&Point3::new(a.sin() * s.1, s.0, a.cos() * s.2 + s.3)).coords
                    })
                    .collect()
            })
            .collect();
        self.loft(&rings, true, uv, caps);
    }

    /// Ellipsoid centred at `c` with radii `r`.
    pub fn ball(&mut self, c: V3, r: V3, sides: usize, stacks: usize, col: (f32, f32)) {
        let sec: Vec<(f32, f32, f32, f32)> = (0..=stacks)
            .map(|k| {
                let a = k as f32 / stacks as f32 * std::f32::consts::PI;
                (-a.cos() * r.y, a.sin() * r.x, a.sin() * r.z, 0.0)
            })
            .collect();
        self.tube(&Matrix4::new_translation(&c), &sec, sides, |_, _| Some(col), (None, None));
    }

    pub fn is_empty(&self) -> bool {
        self.t.is_empty()
    }

    pub fn build(self) -> crate::gfx::Mesh {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Arc::new(MeshData { id: NEXT.fetch_add(1, Ordering::Relaxed), v: self.v, t: self.t, w: self.w })
    }
}

// ---------------------------------------------------------------------------------------------
// Models authored in Blender (see assets/*.py), stored in the simple "HWM1" mesh format
// ---------------------------------------------------------------------------------------------

pub struct Model {
    pub(crate) name: String,
    /// When the part is skinned (`geo.w` is not empty) the positions are in the model's space in
    /// its rest pose and `pivot` is zero.
    pub(crate) geo: Geo,
    pub(crate) height: f32,
    /// Where the part hinges, in the model's space; vertices are stored relative to it.
    pub(crate) pivot: V3,
}

/// A bone of a skinned model ("HWM3"). A skinned vertex goes where its bones take it:
/// the sum over its bones of weight x (the bone's present transform x a move by minus its
/// `pivot`) x rest position.
#[derive(Clone, Debug)]
pub struct Bone {
    pub(crate) name: String,
    /// Index of the bone it hangs from, -1 for none.
    pub(crate) parent: i32,
    /// The joint it turns about, in the model's space in the rest pose.
    pub(crate) pivot: V3,
    /// 0: driven by the game's part of the same name. 1: a helper the game derives, which sits
    /// at bone `b`'s joint turned exactly halfway between bones `a` and `b`, pushed out by
    /// `bulge` (metres in its own frame) times the sine of half the angle between them.
    pub(crate) kind: u32,
    pub(crate) a: i32,
    pub(crate) b: i32,
    pub(crate) bulge: V3,
}

/// What a mesh file holds: its parts and, for a skinned one, its bones.
pub(crate) struct Hwm {
    pub(crate) models: Vec<Model>,
    pub(crate) bones: Vec<Bone>,
}

/// The parts of a mesh file (see `parse_hwm_file`).
pub fn parse_hwm(bytes: &[u8]) -> Vec<Model> {
    parse_hwm_file(bytes).models
}

/// Reads a mesh file, little-endian throughout:
///
/// ```text
/// "HWM1" | "HWM2" | "HWM3"
/// u32 mesh_count
/// HWM3: u32 bone_count, then per bone name[16], i32 parent, f32 pivot[3], u32 kind, i32 a,
///       i32 b, f32 bulge[3]
/// per mesh: name[16], u32 vertex_count, u32 triangle_count, (HWM2, HWM3) f32 pivot[3],
///       (HWM3) u32 flags, the vertices, u32 indices[3 * triangle_count]
/// vertex: f32 position[3] (relative to the pivot), normal[3], uv[2]; when flags & 1 (a skinned
///       mesh) followed by u8 bone[4], u8 weight[4]
/// ```
pub(crate) fn parse_hwm_file(bytes: &[u8]) -> Hwm {
    let u32_at = |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
    let f32_at = |o: usize| f32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
    let name_at = |o: usize| String::from_utf8_lossy(&bytes[o..o + 16]).trim_end_matches('\0').to_string();
    let version = match &bytes[0..4] {
        b"HWM1" => 1,
        b"HWM2" => 2,
        b"HWM3" => 3,
        _ => panic!("bad mesh file"),
    };
    let count = u32_at(4) as usize;
    let mut o = 8;
    let mut bones = vec![];
    if version >= 3 {
        let n = u32_at(o) as usize;
        o += 4;
        for _ in 0..n {
            let v = |k: usize| v3(f32_at(o + k), f32_at(o + k + 4), f32_at(o + k + 8));
            bones.push(Bone { name: name_at(o), parent: u32_at(o + 16) as i32, pivot: v(20), kind: u32_at(o + 32), a: u32_at(o + 36) as i32, b: u32_at(o + 40) as i32, bulge: v(44) });
            o += 56;
        }
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let name = name_at(o);
        let (nv, nt) = (u32_at(o + 16) as usize, u32_at(o + 20) as usize);
        o += 24;
        let mut pivot = v3(0.0, 0.0, 0.0);
        if version >= 2 {
            pivot = v3(f32_at(o), f32_at(o + 4), f32_at(o + 8));
            o += 12;
        }
        let mut skinned = false;
        if version >= 3 {
            skinned = u32_at(o) & 1 != 0;
            o += 4;
        }
        let mut geo = Geo::default();
        let mut height = 0.0f32;
        for _ in 0..nv {
            let f: Vec<f32> = (0..8).map(|k| f32_at(o + k * 4)).collect();
            o += 32;
            height = height.max(f[1]);
            geo.v.push(Vertex { position: v3(f[0], f[1], f[2]), tex_coord: Vector2::new(f[6], f[7]), normal: v3(f[3], f[4], f[5]), tangent: Vector4::new(1.0, 0.0, 0.0, 1.0) });
            if skinned {
                geo.w.push(Influence { bone: [bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]], weight: [bytes[o + 4], bytes[o + 5], bytes[o + 6], bytes[o + 7]] });
                o += 8;
            }
        }
        for _ in 0..nt {
            geo.t.push(TriangleDefinition([u32_at(o), u32_at(o + 4), u32_at(o + 8)]));
            o += 12;
        }
        mend_normals(&mut geo);
        hwm_tangents(&mut geo);
        out.push(Model { name, geo, height, pivot });
    }
    Hwm { models: out, bones }
}

/// A few vertices of the delivered files carry no normal at all (0, 0, 0): give each the
/// area-weighted normal of the triangles that use it. A renderer normalises what it is given, and
/// nothing divided by nothing poisons the pixel (and, through bloom and TAA, its neighbours).
fn mend_normals(geo: &mut Geo) {
    let bad: Vec<usize> = geo.v.iter().enumerate().filter(|(_, v)| !((v.normal.norm() - 1.0).abs() < 0.05)).map(|(i, _)| i).collect();
    if bad.is_empty() {
        return;
    }
    let mut sum: std::collections::HashMap<usize, V3> = bad.iter().map(|i| (*i, V3::zeros())).collect();
    for t in &geo.t {
        let [a, b, c] = t.0.map(|i| i as usize);
        if [a, b, c].iter().any(|i| sum.contains_key(i)) {
            let n = (geo.v[b].position - geo.v[a].position).cross(&(geo.v[c].position - geo.v[a].position));
            for i in [a, b, c] {
                if let Some(s) = sum.get_mut(&i) {
                    *s += n;
                }
            }
        }
    }
    for (i, n) in sum {
        geo.v[i].normal = n.try_normalize(1e-12).or_else(|| geo.v[i].normal.try_normalize(1e-6)).unwrap_or_else(Vector3::y);
    }
}

/// Tangents for a Blender-built mesh, in the frame its normal map was baked in (assets/MAPS.md):
/// the tangent runs towards increasing u and the bitangent towards DEcreasing v (up the image,
/// the OpenGL convention), so `w` is the opposite of what `Geo::quad_n` gives the game's own
/// quads. Per vertex: the area-weighted sum over its triangles, made perpendicular to the normal
/// (vertices are already split along UV seams and hard edges, so nothing is averaged across them).
fn hwm_tangents(geo: &mut Geo) {
    let n = geo.v.len();
    let (mut tan, mut bit) = (vec![V3::zeros(); n], vec![V3::zeros(); n]);
    for t in &geo.t {
        let [a, b, c] = t.0.map(|i| i as usize);
        let (e1, e2) = (geo.v[b].position - geo.v[a].position, geo.v[c].position - geo.v[a].position);
        let (d1, d2) = (geo.v[b].tex_coord - geo.v[a].tex_coord, geo.v[c].tex_coord - geo.v[a].tex_coord);
        let det = d1.x * d2.y - d2.x * d1.y;
        if det.abs() < 1e-12 {
            continue;
        }
        // dP/du and dP/dv, weighted by the triangle's area (their length before dividing by the
        // UV area is proportional to it)
        let (dpdu, dpdv) = ((e1 * d2.y - e2 * d1.y) / det, (e2 * d1.x - e1 * d2.x) / det);
        let area = e1.cross(&e2).norm();
        let (Some(tu), Some(tv)) = (dpdu.try_normalize(1e-12), dpdv.try_normalize(1e-12)) else { continue };
        for i in [a, b, c] {
            tan[i] += tu * area;
            bit[i] -= tv * area;
        }
    }
    for (i, v) in geo.v.iter_mut().enumerate() {
        let nrm = v.normal;
        let t = tan[i] - nrm * nrm.dot(&tan[i]);
        // (a sum that lies along the normal, as where two UV islands run opposite ways, is no
        // direction at all: what is left of it after the subtraction is rounding)
        let t = match t.try_normalize((tan[i].norm() * 1e-3).max(1e-9)) {
            Some(t) => t,
            // no usable UV gradient here: any direction in the surface will do
            None => {
                let up = if nrm.y.abs() < 0.9 { Vector3::y() } else { Vector3::x() };
                up.cross(&nrm).try_normalize(1e-9).unwrap_or_else(Vector3::x)
            }
        };
        let w = if nrm.cross(&t).dot(&bit[i]) < 0.0 { -1.0 } else { 1.0 };
        v.tangent = Vector4::new(t.x, t.y, t.z, w);
    }
}

/// The shipped model files (`game/assets/<name>.hwm` with the atlas `<name>.png`), parsed once.
/// Native builds compile the files in (feature `embed-models`); the WebGPU
/// client downloads them and hands them over with `provide_model` before the simulation is made.
macro_rules! shipped {
    ($n:literal; $($name:literal),* $(,)?) => {
        pub const MODEL_FILES: [&str; $n] = [$($name),*];
        const PNG_FILES: [&str; $n] = [$(concat!($name, ".png")),*];
        #[cfg(feature = "embed-models")]
        static EMBEDDED: [&[u8]; $n] = [$(include_bytes!(concat!("../../game/assets/", $name, ".hwm"))),*];
        static MODELS: [std::sync::OnceLock<Hwm>; $n] = [const { std::sync::OnceLock::new() }; $n];
    };
}
shipped!(75;
    // (the order is the model ids, and the texture ids `T_*` follow it: never reorder or insert,
    // only append, and move `M_*` and `PERSON_*` with it)
    "vardo",
    "horse",
    "cart",
    "hound",
    "hare",
    "player",
    "trees",
    "car_sedan",
    "car_sports",
    "car_van",
    "car_police",
    "car_swat",
    "car_hatch",
    "car_mini",
    "car_jeep",
    "person_trackie",
    "person_shell",
    "person_stripes",
    "person_redwhite",
    "person_oldlad",
    "person_puffer",
    "person_coat",
    "person_workman",
    "person_hoodie",
    "person_denim",
    "person_bobby_hivis",
    "person_bobby_jumper",
    "person_armed",
    "person_abraham",
    "person_sophi",
    "person_maureen",
    "person_lieutenant",
    "person_mallone",
    "person_constable",
    "prop_fridge",
    "prop_washer",
    "prop_cooker",
    "prop_bale",
    "prop_roundbale",
    "prop_roundbale_hay",
    "prop_stall",
    "prop_board",
    "prop_phonebox",
    "prop_postbox",
    "prop_wheelie",
    "prop_trolley",
    "prop_cone",
    "prop_bench",
    "prop_skip",
    "prop_beacon",
    // street furniture of our own (assets/furniture.py; each family has parts, `Gen::model0_part`)
    "prop_lamp",
    "prop_railing",
    "prop_cabinet",
    "prop_pole",
    "prop_signal",
    "prop_armco",
    "prop_signs",
    // third-party models (assets/blendswap.py, assets/blendswap/CREDITS.md), each behind its
    // `BLENDSWAP_*` switch in town.rs
    "bs_busstop",
    "bs_shelter",
    "bs_dockcrane",
    "bs_prison",
    // models of our own made after the third-party ones (their texture ids follow on)
    "prop_prisongate",
    // more animals, after the rest so that adding them renumbered nothing
    "sheep",
    // the town bus (assets/bus.py), a vehicle like the others but last, so nothing renumbers
    "car_bus",
    // the named cast who used to wear a townsperson's model (`CAST_MODELS` from `CAST_OWN` on):
    // last, so nothing renumbers
    "person_lad_one",
    "person_lad_two",
    "person_dealer",
    "person_brenda",
    // more townsfolk and the busker (assets/people.py `FOLK`), and what they carry (assets/props.py
    // `folk`): last, so nothing renumbers
    "person_pensioner",
    "person_mum",
    "person_postie",
    "person_headscarf",
    "person_goth",
    "person_busker",
    "prop_folk",
);
const M_CARS: usize = 7;
const M_PEOPLE: usize = M_CARS + 8;
const M_PROPS: usize = M_PEOPLE + PERSON_COUNT;
const M_SHEEP: usize = M_PROPS + PROP_COUNT + BLENDSWAP_COUNT;
const M_BUS: usize = M_SHEEP + 1;
const M_CAST_MORE: usize = M_BUS + 1;
const M_FOLK: usize = M_CAST_MORE + CAST_MORE;
const M_FOLK_PROP: usize = M_FOLK + FOLK_COUNT;

/// The vehicles, in the order of `sim::CarKind` (the trap is `cart_models`).
pub(crate) const CAR_COUNT: usize = 8;
/// `CarKind::Bus as usize`: the bus comes after the trap, and its model and atlas after every
/// other (`car_file`, `car_tex`).
pub(crate) const CAR_BUS: usize = 9;
/// Slots of the vehicles' delivery notes, indexed by `CarKind as usize` (the trap's is empty).
const CAR_SLOTS: usize = CAR_BUS + 1;

/// Index into `MODEL_FILES` of vehicle `i` (`CarKind as usize`), if it is a Blender-built one.
fn car_file(i: usize) -> Option<usize> {
    match i {
        _ if i < CAR_COUNT => Some(M_CARS + i),
        CAR_BUS => Some(M_BUS),
        _ => None,
    }
}
/// The townspeople and police: the ten pedestrian looks in the order the game has always
/// numbered them, then the two beat bobbies and the armed officer, then the story's named cast
/// (`CAST_MODELS`).
pub const PERSON_COUNT: usize = 19;
/// The first of the named cast's own models, in the order of `CAST_MODELS`.
pub const PERSON_CAST: usize = 13;
/// The story's people who have a model of their own (`story/cast.txt`, look `person:<name>`).
/// The first `CAST_OWN` are person models `PERSON_CAST..`; the rest (`CAST_MORE` of them: those
/// who wore a townsperson's model until 2026-11-25, so a stranger in the street looked like
/// them) are person models `PERSON_COUNT..`, with their files and atlases after every other
/// (`cast_person`).
pub const CAST_MODELS: [&str; CAST_OWN + CAST_MORE] = ["abraham", "sophi", "maureen", "lieutenant", "mallone", "constable", "lad_one", "lad_two", "dealer", "brenda"];
pub const CAST_OWN: usize = 6;
pub const CAST_MORE: usize = 4;
pub(crate) const PERSON_BOBBY: usize = 10;
pub(crate) const PERSON_ARMED: usize = 12;

/// The person model of the named cast member `i` (an index into `CAST_MODELS`).
pub fn cast_person(i: usize) -> usize {
    if i < CAST_OWN { PERSON_CAST + i } else { PERSON_COUNT + (i - CAST_OWN) }
}

/// Index into `MODEL_FILES` of person model `i` (the later cast's files, then the townsfolk's,
/// come after every other).
fn person_file(i: usize) -> usize {
    if i < PERSON_COUNT {
        M_PEOPLE + i
    } else if i < PERSON_FOLK {
        M_CAST_MORE + (i - PERSON_COUNT)
    } else {
        M_FOLK + (i - PERSON_FOLK)
    }
}
/// The townsfolk after the later cast (`FOLK`): person models `PERSON_FOLK..PERSON_FOLK +
/// FOLK_COUNT`, whose files come after every other (`M_FOLK`).
pub const PERSON_FOLK: usize = PERSON_COUNT + CAST_MORE;
pub const FOLK_COUNT: usize = 6;
/// The townsfolk by name, in the order of their files: the five that walk the town
/// (`sim::folk_look`) and the busker, who only plays in the market place.
pub const FOLK: [&str; FOLK_COUNT] = ["pensioner", "mum", "postie", "headscarf", "goth", "busker"];
pub const FOLK_PENSIONER: usize = 0;
pub const FOLK_MUM: usize = 1;
pub const FOLK_POSTIE: usize = 2;
pub const FOLK_HEADSCARF: usize = 3;
pub const FOLK_GOTH: usize = 4;
pub const FOLK_BUSKER: usize = 5;
/// How many of the townsfolk a passer-by may be (the busker is not one).
pub const FOLK_WALKERS: usize = 5;
/// The women are built on the men's joints: draw them smaller (the puffer jacket, the long coat,
/// Sophi, Maureen and Brenda; the pensioner, the mum, the woman in the headscarf and the goth girl).
pub const PERSON_WOMEN: [usize; 9] = [5, 6, 14, 15, PERSON_COUNT + 3, PERSON_FOLK + FOLK_PENSIONER, PERSON_FOLK + FOLK_MUM, PERSON_FOLK + FOLK_HEADSCARF, PERSON_FOLK + FOLK_GOTH];

/// Props, in the order of the files above.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PropModel {
    Fridge,
    Washer,
    Cooker,
    Bale,
    RoundBale,
    RoundBaleHay,
    Stall,
    Board,
    PhoneBox,
    PostBox,
    Wheelie,
    Trolley,
    Cone,
    Bench,
    Skip,
    Beacon,
    // street furniture (assets/furniture.py): parts steel, concrete
    Lamp,
    // parts panel, post
    Railing,
    // parts bt, signal
    Cabinet,
    Pole,
    Signal,
    Armco,
    // parts roundabout, school, limit30, mini, primary
    Signs,
    // third-party models (assets/blendswap/CREDITS.md)
    /// Russian Bus Stop, singroff, CC0: the estates' bus shelter.
    BsBusStop,
    /// Bus Shelter, oparaskos, CC-BY 3.0: the glass shelter in town.
    BsShelter,
    /// Crane, yazjack, CC0: the gantry crane on the staithe.
    BsDockCrane,
    /// Prison, nathanblanchard12, CC-BY 3.0: a cell block, the inner wings of HMP North Sands.
    BsPrison,
    // ours again, after the third-party ones so that nothing is renumbered
    /// HMP North Sands' gatehouse (assets/prison_gate.py): the arch's dressings, the gates
    /// (parts `gate_l`, `gate_r`, `wicket`), windows, the visitors' door, its fittings, the sign.
    PrisonGate,
}
/// How many of the props are the game's own (their texture ids run from `tex::T_PROPS`).
pub(crate) const PROP_COUNT: usize = PropModel::BsBusStop as usize;
/// The models after them: the third-party ones, then any of ours added since (their texture ids
/// run from `tex::T_BLENDSWAP`, after every other slot, so that adding one renumbers nothing).
pub(crate) const BLENDSWAP_COUNT: usize = PropModel::PrisonGate as usize + 1 - PROP_COUNT;

/// Hands over the bytes of `<name>.hwm`. Later calls for the same name are ignored.
pub fn provide_model(name: &str, bytes: &[u8]) {
    if let Some(i) = MODEL_FILES.iter().position(|n| *n == name) {
        let _ = MODELS[i].set(parse_hwm_file(bytes));
    }
}

fn file(i: usize) -> &'static Hwm {
    #[cfg(feature = "embed-models")]
    return MODELS[i].get_or_init(|| parse_hwm_file(EMBEDDED[i]));
    #[cfg(not(feature = "embed-models"))]
    return MODELS[i].get().unwrap_or_else(|| panic!("model {}.hwm was not provided before use", MODEL_FILES[i]));
}

fn model(i: usize) -> &'static [Model] {
    &file(i).models
}

/// A vehicle (assets/CARS.md): `body`, `body_paint`, `wheel_{fl,fr,rl,rr}`, `door_{fl,fr}` and
/// their `_paint`, on the police kinds `light_l`/`light_r`, on the van `rack`. +x is forward, +z
/// the driver's side. `i` is `CarKind as usize`.
pub fn car_models(i: usize) -> &'static [Model] {
    model(car_file(i).unwrap_or_else(|| panic!("vehicle {i} has no model")))
}

/// The file name of vehicle `i`'s model (`car_<kind>`).
pub fn car_name(i: usize) -> &'static str {
    car_file(i).map_or("?", |f| MODEL_FILES[f])
}

/// A townsperson or officer, on the player's parts and pivots (assets/PEOPLE.md): either the
/// eleven rigid parts or one skinned mesh `skin` with the bones of `person_bones`. `i` from
/// `PERSON_COUNT` on is one of the later named cast (`cast_person`), from `PERSON_FOLK` on one of
/// the townsfolk (`FOLK`).
pub fn person_models(i: usize) -> &'static [Model] {
    model(person_file(i))
}

/// The bones of a townsperson's skinned mesh; empty when the model is rigid parts.
pub fn person_bones(i: usize) -> &'static [Bone] {
    &file(person_file(i)).bones
}


/// What the townsfolk carry that the game holds for them (assets/props.py `folk`): parts `pram`,
/// `shoptrolley`, `guitar`, `case`, each about its own origin (assets/PEOPLE.md).
pub fn folk_props() -> &'static [Model] {
    model(M_FOLK_PROP)
}

pub fn prop_models(p: PropModel) -> &'static [Model] {
    model(M_PROPS + p as usize)
}

pub fn car_tex(i: usize) -> usize {
    if i == CAR_BUS {
        return crate::tex::T_BUS;
    }
    crate::tex::T_CARS + i
}
pub(crate) fn person_tex(i: usize) -> usize {
    if i < PERSON_COUNT {
        crate::tex::T_PEOPLE + i
    } else if i < PERSON_FOLK {
        crate::tex::T_CAST_MORE + (i - PERSON_COUNT)
    } else {
        crate::tex::T_FOLK + (i - PERSON_FOLK)
    }
}
pub(crate) fn prop_tex(p: PropModel) -> usize {
    match p as usize {
        i if i >= PROP_COUNT => crate::tex::T_BLENDSWAP + (i - PROP_COUNT),
        i => crate::tex::T_PROPS + i,
    }
}

// --- what the vehicles' .json files say (seat, lamps, wheel size) -----------------------------

/// The numbers the game takes from `car_<kind>.json`, turned into the game's vehicle frame:
/// x to the vehicle's left, y up, z ahead.
#[derive(Clone, Debug)]
pub(crate) struct CarInfo {
    /// hip point of the driver
    pub(crate) seat: V3,
    pub(crate) headlamps: Vec<V3>,
    pub(crate) taillamps: Vec<V3>,
    pub(crate) wheel_radius: f32,
    /// how far a front door swings, radians
    pub(crate) door_open: f32,
    /// height of the roof
    pub(crate) height: f32,
    /// where somebody stands to get in at the nearside door (the bus: its entrance)
    pub(crate) door: Option<V3>,
    /// hip point of a passenger, when it is not beside the driver (the bus: a seat in the saloon)
    pub(crate) passenger: Option<V3>,
}

/// Every number after `"key"` up to the bracket that closes its value.
fn json_numbers(text: &str, key: &str) -> Vec<f32> {
    let Some(at) = text.find(&format!("\"{key}\"")) else { return vec![] };
    let rest = &text[at + key.len() + 2..];
    let mut out = vec![];
    let (mut depth, mut tok) = (0i32, String::new());
    for ch in rest.chars() {
        let num = ch.is_ascii_digit() || matches!(ch, '-' | '+' | '.' | 'e' | 'E');
        if num {
            tok.push(ch);
            continue;
        }
        if !tok.is_empty() {
            if let Ok(v) = tok.parse::<f32>() {
                out.push(v);
            }
            tok.clear();
            if depth == 0 {
                break;
            }
        }
        match ch {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth <= 0 {
                    break;
                }
            }
            ',' | '}' if depth == 0 && !out.is_empty() => break,
            _ => {}
        }
    }
    out
}

fn parse_car_info(text: &str) -> Option<CarInfo> {
    // file axes: x forward, y up, z to the right
    let pts = |key: &str| -> Vec<V3> { json_numbers(text, key).chunks_exact(3).map(|c| v3(-c[2], c[1], c[0])).collect() };
    let seat = *pts("driver_seat").first()?;
    let one = |key: &str, or: f32| json_numbers(text, key).first().copied().unwrap_or(or);
    Some(CarInfo { seat, headlamps: pts("headlamps"), taillamps: pts("taillamps"), wheel_radius: one("wheel_radius", 0.3), door_open: one("door_open_deg", 62.0).to_radians(), height: one("height", 1.4), door: pts("door").first().copied(), passenger: pts("passenger_seat").first().copied() })
}

static CAR_INFO: [std::sync::OnceLock<Option<CarInfo>>; CAR_SLOTS] = [const { std::sync::OnceLock::new() }; CAR_SLOTS];

/// Hands over the text of `car_<kind>.json` (the WebGPU client downloads it with the model).
pub fn provide_car_json(name: &str, text: &str) {
    if let Some(i) = (0..CAR_SLOTS).find(|i| car_file(*i).is_some_and(|f| MODEL_FILES[f] == name)) {
        let _ = CAR_INFO[i].set(parse_car_info(text));
    }
}

#[cfg(feature = "embed-models")]
static CAR_JSON: [&str; CAR_SLOTS] = [
    include_str!("../../game/assets/car_sedan.json"),
    include_str!("../../game/assets/car_sports.json"),
    include_str!("../../game/assets/car_van.json"),
    include_str!("../../game/assets/car_police.json"),
    include_str!("../../game/assets/car_swat.json"),
    include_str!("../../game/assets/car_hatch.json"),
    include_str!("../../game/assets/car_mini.json"),
    include_str!("../../game/assets/car_jeep.json"),
    // (the trap has none)
    "",
    include_str!("../../game/assets/car_bus.json"),
];

/// The delivery notes of vehicle `i` (`CarKind as usize`), if its `.json` is to hand and sound.
pub(crate) fn car_info(i: usize) -> Option<&'static CarInfo> {
    let slot = CAR_INFO.get(i)?;
    #[cfg(feature = "embed-models")]
    return slot.get_or_init(|| parse_car_info(CAR_JSON[i])).as_ref();
    #[cfg(not(feature = "embed-models"))]
    return slot.get().and_then(|o| o.as_ref());
}

/// The files besides the models and atlases that a downloading client must fetch.
pub fn car_json_files() -> impl Iterator<Item = &'static str> {
    (0..CAR_SLOTS).filter_map(car_file).map(|f| MODEL_FILES[f])
}

/// A coarse copy of a mesh for drawing from a distance: every vertex in a cube of side `cell` is
/// moved to one point, and the triangles that collapse are dropped. Vertices in the same cube
/// keep apart only if they face different ways or use different parts of the texture (`uv_step`),
/// so sheets back to back survive and the texture does not smear, yet they all share the cube's
/// one position, which keeps the surface closed. `place` holds those positions: pass the same one
/// for meshes that meet each other (a car's paint, trim and glass) so they stay joined.
pub fn coarse(geo: &Geo, cell: f32, uv_step: f32, place: &mut std::collections::HashMap<(i32, i32, i32), V3>) -> Geo {
    use std::collections::{HashMap, HashSet};
    let q = |v: f32, step: f32| (v / step).floor() as i32;
    let mut ids: HashMap<((i32, i32, i32), (i32, i32), u8), u32> = HashMap::new();
    let mut out = Geo::default();
    let map: Vec<u32> = geo
        .v
        .iter()
        .map(|v| {
            let c = (q(v.position.x, cell), q(v.position.y, cell), q(v.position.z, cell));
            let at = *place.entry(c).or_insert(v.position);
            let n = v.normal;
            let facing = if n.x.abs() >= n.y.abs() && n.x.abs() >= n.z.abs() { (n.x < 0.0) as u8 } else if n.y.abs() >= n.z.abs() { 2 + (n.y < 0.0) as u8 } else { 4 + (n.z < 0.0) as u8 };
            *ids.entry((c, (q(v.tex_coord.x, uv_step), q(v.tex_coord.y, uv_step)), facing)).or_insert_with(|| {
                out.v.push(Vertex { position: at, ..*v });
                out.v.len() as u32 - 1
            })
        })
        .collect();
    let mut seen: HashSet<[u32; 3]> = HashSet::new();
    for t in &geo.t {
        let i = [map[t.0[0] as usize], map[t.0[1] as usize], map[t.0[2] as usize]];
        let p = |k: usize| out.v[i[k] as usize].position;
        if (p(1) - p(0)).cross(&(p(2) - p(0))).norm() < 1e-9 {
            continue;
        }
        let mut key = i;
        key.sort_unstable();
        if seen.insert(key) {
            out.t.push(TriangleDefinition(i));
        }
    }
    out
}

/// Splits the window glass off a vehicle part. The panes are the only large sheets in these
/// models that have a twin facing the other way a few millimetres behind them (the inside face
/// of the glass, see assets/cars.py `glass_pair`), which is how they are told from everything
/// else without reading the texture. Returns (the rest, the glass).
pub fn split_glass(geo: &Geo, pivot: V3) -> (Geo, Geo) {
    use std::collections::HashMap;
    struct Tri {
        p: [V3; 3],
        n: V3,
        c: V3,
        area: f32,
    }
    const CELL: f32 = 0.1;
    let cell = |v: f32| (v / CELL).floor() as i32;
    let tris: Vec<Option<Tri>> = geo
        .t
        .iter()
        .map(|t| {
            let p = [geo.v[t.0[0] as usize].position, geo.v[t.0[1] as usize].position, geo.v[t.0[2] as usize].position];
            let n = (p[1] - p[0]).cross(&(p[2] - p[0]));
            let l = n.norm();
            (l > 1e-10).then(|| Tri { p, n: n / l, c: (p[0] + p[1] + p[2]) / 3.0, area: l * 0.5 })
        })
        .collect();
    let mut grid: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        let Some(t) = t else { continue };
        let lo = |k: usize| cell(t.p.iter().map(|q| q[k]).fold(f32::MAX, f32::min) - 0.01);
        let hi = |k: usize| cell(t.p.iter().map(|q| q[k]).fold(f32::MIN, f32::max) + 0.01);
        for x in lo(0)..=hi(0) {
            for y in lo(1)..=hi(1) {
                for z in lo(2)..=hi(2) {
                    grid.entry((x, y, z)).or_default().push(i as u32);
                }
            }
        }
    }
    // a triangle is a candidate when one facing the other way lies 1.5 to 7.5 mm behind its middle
    let paired: Vec<bool> = tris
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let Some(t) = t else { return false };
            let Some(near) = grid.get(&(cell(t.c.x), cell(t.c.y), cell(t.c.z))) else { return false };
            near.iter().any(|&j| {
                let Some(u) = tris[j as usize].as_ref().filter(|_| j as usize != i) else { return false };
                if t.n.dot(&u.n) > -0.9 {
                    return false;
                }
                let d = (t.c - u.p[0]).dot(&t.n);
                if !(0.0015..=0.0075).contains(&d) {
                    return false;
                }
                let q = t.c - t.n * d;
                (0..3).all(|e| (u.p[(e + 1) % 3] - u.p[e]).cross(&(q - u.p[e])).dot(&u.n) >= -1e-5)
            })
        })
        .collect();
    // joined into sheets through shared corners; only a sheet of some size up in the cabin, and
    // more than a hand's breadth tall, is glass (the rubbing strip and sliding-door rail of the
    // police van are double-skinned strips 7 cm tall, which must stay solid)
    let key = |p: &V3| ((p.x * 1e4).round() as i32, (p.y * 1e4).round() as i32, (p.z * 1e4).round() as i32);
    let mut ids: HashMap<(i32, i32, i32), usize> = HashMap::new();
    let mut parent: Vec<usize> = vec![];
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    let mut corner: Vec<usize> = vec![usize::MAX; tris.len()];
    for (i, t) in tris.iter().enumerate() {
        let (Some(t), true) = (t, paired[i]) else { continue };
        let mut first = usize::MAX;
        for p in &t.p {
            let n = parent.len();
            let id = *ids.entry(key(p)).or_insert(n);
            if id == n {
                parent.push(n);
            }
            if first == usize::MAX {
                first = id;
            } else {
                let (a, b) = (find(&mut parent, first), find(&mut parent, id));
                parent[a] = b;
            }
        }
        corner[i] = first;
    }
    // (area, lowest middle of a triangle above the ground, lowest and highest corner)
    let mut sheets: HashMap<usize, (f32, f32, f32, f32)> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        let (Some(t), true) = (t, paired[i]) else { continue };
        let e = sheets.entry(find(&mut parent, corner[i])).or_insert((0.0, f32::MAX, f32::MAX, f32::MIN));
        e.0 += t.area;
        e.1 = e.1.min(t.c.y + pivot.y);
        e.2 = t.p.iter().fold(e.2, |m, q| m.min(q.y));
        e.3 = t.p.iter().fold(e.3, |m, q| m.max(q.y));
    }
    let (mut rest, mut glass) = (Geo::default(), Geo::default());
    let mut map: [HashMap<u32, u32>; 2] = [HashMap::new(), HashMap::new()];
    for (i, t) in geo.t.iter().enumerate() {
        let is_glass = paired[i] && sheets.get(&find(&mut parent, corner[i])).is_some_and(|s| s.0 >= 0.1 && s.1 > 0.7 && s.3 - s.2 > 0.15);
        let (g, m) = if is_glass { (&mut glass, &mut map[1]) } else { (&mut rest, &mut map[0]) };
        let mut idx = [0u32; 3];
        for k in 0..3 {
            idx[k] = *m.entry(t.0[k]).or_insert_with(|| {
                g.v.push(geo.v[t.0[k] as usize]);
                g.v.len() as u32 - 1
            });
        }
        g.t.push(TriangleDefinition(idx));
    }
    (rest, glass)
}

/// The open-lot wagon and its hearth, as one static model (assets/vardo.py).
pub fn vardo_models() -> &'static [Model] {
    model(0)
}

/// The wagon without the hearth it is baked with (the fire ring, kettle iron, water jack, bucket
/// and seats beside its nearside front, model x > 1.75 and z < -1.08): for a camp that has a fire
/// of its own (`town::camp`).
pub fn vardo_bare() -> &'static Geo {
    static BARE: std::sync::OnceLock<Geo> = std::sync::OnceLock::new();
    BARE.get_or_init(|| {
        let mut g = Geo::default();
        for part in vardo_models() {
            let src = &part.geo;
            let b = g.v.len() as u32;
            g.v.extend(src.v.iter().copied());
            for t in &src.t {
                let c = t.0.iter().map(|&i| src.v[i as usize].position).sum::<V3>() / 3.0;
                if c.x > 1.75 && c.z < -1.08 {
                    continue;
                }
                g.t.push(TriangleDefinition([t.0[0] + b, t.0[1] + b, t.0[2] + b]));
            }
        }
        g
    })
}

/// The cob, as rigid parts with pivots (assets/horse.py): body, neck, head, ear_l, ear_r,
/// {fl,fr,hl,hr}_{u,l} and tail.
pub fn horse_models() -> &'static [Model] {
    model(1)
}

/// The two-wheeled trap (assets/cart.py): body, wheel_l, wheel_r. Origin on the ground under the
/// axle, +x towards the horse.
pub fn cart_models() -> &'static [Model] {
    model(2)
}

/// The running dog (assets/hound.py): body, neck, head, {fl,fr,hl,hr}_{u,l}, tail.
pub fn hound_models() -> &'static [Model] {
    model(3)
}

/// The hare (assets/hare.py): body, head, fl, fr, hl, hr.
pub fn hare_models() -> &'static [Model] {
    model(4)
}

/// The hill ewe (assets/sheep.py): body, neck, head, ear_l, ear_r, horns (shown on the
/// Swaledale only), fl, fr, hl, hr (one piece each) and tail.
pub fn sheep_models() -> &'static [Model] {
    model(M_SHEEP)
}

/// The player (assets/player.py): either rigid parts with pivots at the joints (body, head,
/// thigh_l/r, shin_l/r, upper_l/r, fore_l/r and hand_r, the fist round the pistol grip), or one
/// skinned mesh `skin` weighted to bones of those names (`player_bones`).
pub fn player_models() -> &'static [Model] {
    model(5)
}

/// The bones of the player's skinned mesh; empty when the model is rigid parts.
pub fn player_bones() -> &'static [Bone] {
    &file(5).bones
}

/// Trees: two variants each of oak, ash, thorn and pine, in that order.
pub fn tree_models() -> &'static [Model] {
    model(6)
}

/// Index into `MODEL_FILES` of the model whose atlas a texture id is, if it is a shipped one.
fn atlas_file(t: usize) -> Option<usize> {
    use crate::tex::*;
    Some(match t {
        T_TREES => 6,
        T_VARDO => 0,
        T_HORSE => 1,
        T_PLAYER => 5,
        T_CART => 2,
        T_HOUND => 3,
        T_HARE => 4,
        _ if (T_CARS..T_BANK).contains(&t) => M_CARS + (t - T_CARS),
        _ if (T_BLENDSWAP..T_SHEEP).contains(&t) => M_PROPS + PROP_COUNT + (t - T_BLENDSWAP),
        T_SHEEP => M_SHEEP,
        T_BUS => M_BUS,
        _ if (T_CAST_MORE..T_CAST_MORE + CAST_MORE).contains(&t) => M_CAST_MORE + (t - T_CAST_MORE),
        _ if (T_FOLK..T_FOLK + FOLK_COUNT).contains(&t) => M_FOLK + (t - T_FOLK),
        T_FOLK_PROP => M_FOLK_PROP,
        _ => return None,
    })
}

/// File name (in `game/assets/`) of the PNG atlas shipped for a texture id, if it is not
/// generated in code: a Blender-built model's atlas, or the colour of a photographic surface
/// set (`tex::PHOTO`), whose maps are `assets-webgpu/surf_<set>_n.png`, `_r.png`.
pub fn shipped_png(t: usize) -> Option<&'static str> {
    use crate::tex::*;
    Some(match t {
        T_HORSE_BAY => "horse_bay.png",
        T_HORSE_SKEW => "horse_skewbald.png",
        T_HORSE_GREY => "horse_grey.png",
        T_SHEEP_SWALE => "sheep_swale.png",
        T_SHEEP_DARK => "sheep_dark.png",
        T_SHEEP_LAMB => "sheep_lamb.png",
        T_STRAY_BRINDLE => "hound_brindle.png",
        T_STRAY_TERRIER => "hound_blacktan.png",
        T_STRAY_GREY => "hound_grey.png",
        _ if (T_HORSE_MORE..T_HORSE_MORE + HORSE_MORE).contains(&t) => HORSE_MORE_PNG[t - T_HORSE_MORE],
        T_COLLIE => "hound_collie.png",
        _ => match atlas_file(t) {
            Some(i) => PNG_FILES[i],
            // a tiling surface backed by a photographic set (`tex::PHOTO`)
            None => photo_png(t)?,
        },
    })
}

/// The files of the cob's further coats (`tex::T_HORSE_MORE..`), in the order of `coats` from
/// `coats::CHESTNUT`.
pub const HORSE_MORE_PNG: [&str; crate::tex::HORSE_MORE] = [
    "horse_chestnut.png", "horse_chestnut_flaxen.png", "horse_black.png", "horse_blueroan.png", "horse_dun.png",
    "horse_palomino.png", "horse_dapple.png", "horse_spotted.png", "horse_tricolour.png",
];

/// Uniform roughness of a shipped atlas (the generated textures carry their own, `TexOut::rough`).
pub fn shipped_rough(t: usize) -> f32 {
    if crate::tex::photo_png(t).is_some() {
        // masonry, render, roofs, setts: their maps carry the rest (WebGPU)
        return 0.85;
    }
    if t == crate::tex::T_TREES { 0.92 } else if crate::tex::is_car(t) { 0.6 } else { 0.745 }
}

// ---------------------------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------------------------

pub const fn rgb(hex: u32) -> [u8; 3] {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]
}

/// 5 bits per channel palette, 256x128 texels of RGBA: what `pal_uv` indexes.
pub fn palette_rgba() -> (u32, u32, Vec<u8>) {
    let (w, h) = (256usize, 128usize);
    let mut b = vec![255u8; w * h * 4];
    for bl in 0..32 {
        for g in 0..32 {
            for r in 0..32 {
                let x = r + 32 * (bl % 8);
                let y = g + 32 * (bl / 8);
                let i = (y * w + x) * 4;
                b[i] = (r * 255 / 31) as u8;
                b[i + 1] = (g * 255 / 31) as u8;
                b[i + 2] = (bl * 255 / 31) as u8;
            }
        }
    }
    (w as u32, h as u32, b)
}

pub fn pal_uv(hex: u32) -> (f32, f32) {
    let c = rgb(hex);
    let q = |v: u8| ((v as u32 * 31 + 127) / 255) as f32;
    let (r, g, b) = (q(c[0]), q(c[1]), q(c[2]));
    let x = r + 32.0 * (b % 8.0);
    let y = g + 32.0 * (b / 8.0).floor();
    ((x + 0.5) / 256.0, (y + 0.5) / 128.0)
}

/// Geometry buckets for one object or map cell.
#[derive(Default)]
pub struct Parts {
    pub(crate) solid: Geo,
    pub(crate) glow: Geo,
    pub(crate) gloss: Geo,
    /// street lamps: lit like `glow`, but a client may bring them up at dusk
    pub(crate) lamp: Geo,
    pub(crate) tex: Vec<(usize, Geo)>,
    /// window glass of a Blender-built model placed as scenery (the phone kiosk's panes, its part
    /// `glass`), by the atlas it is unwrapped on: drawn as `gfx::Mat::Glass`, apart from the
    /// solid rest of the model in `tex`, so a client that blends draws only the panes blended
    pub(crate) glass: Vec<(usize, Geo)>,
    /// where the light comes from after dark: street lamps, shop fronts, lit windows
    pub(crate) lights: Vec<crate::gfx::Light>,
    /// the trees of a map cell (texture `T_TREES`) at three levels of detail, nearest first.
    /// Kept apart from `tex` so that the renderer can draw one of them by distance, or just
    /// the middle one on a client without levels of detail.
    pub(crate) trees: [Geo; 3],
    /// small planting drawn by distance like the trees (the allotments' beans and crops, on the
    /// atlases they name): three levels of detail, nearest first, over the trees' ranges; a
    /// client without levels of detail draws the middle one
    pub(crate) veg: [Vec<(usize, Geo)>; 3],
    /// open water (`gfx::Mat::Water`), by kind
    pub(crate) water: Vec<(crate::gfx::WaterKind, Geo)>,
    /// the leaves of a map cell's automatic sliding doors (`town/superstore.rs`), each drawn as
    /// a node of its own that the renderer slides open when someone comes near (`render/doors.rs`)
    pub(crate) sliders: Vec<Slider>,
    /// small things in the palette's colours that are drawn only near by (a farmyard's kit and
    /// clutter, its window bars, its nettles: `town/farm.rs`), out to `render::NEAR_LOD`; a client
    /// without levels of detail draws them with `solid`
    pub(crate) near: Geo,
}

/// One leaf of an automatic sliding door: its geometry is written about `at` (where the leaf
/// stands shut, in the world), and it slides `travel` metres along `dir` to open, while anyone
/// is within a few metres of `sense` (the middle of the doorway, at the foot).
pub struct Slider {
    pub(crate) leaf: Parts,
    pub(crate) at: V3,
    pub(crate) dir: V3,
    pub(crate) travel: f32,
    pub(crate) sense: V3,
}

impl Parts {
    pub fn col(&mut self, hex: u32) -> &mut Geo {
        self.solid.uv_fix = Some(pal_uv(hex));
        &mut self.solid
    }
    pub fn glow(&mut self, hex: u32) -> &mut Geo {
        self.glow.uv_fix = Some(pal_uv(hex));
        &mut self.glow
    }
    /// The near-only palette geometry (`near`) in a colour.
    pub fn near(&mut self, hex: u32) -> &mut Geo {
        self.near.uv_fix = Some(pal_uv(hex));
        &mut self.near
    }
    pub fn gloss(&mut self, hex: u32) -> &mut Geo {
        self.gloss.uv_fix = Some(pal_uv(hex));
        &mut self.gloss
    }
    pub fn lamp(&mut self, hex: u32) -> &mut Geo {
        self.lamp.uv_fix = Some(pal_uv(hex));
        &mut self.lamp
    }
    pub fn tex(&mut self, id: usize) -> &mut Geo {
        if let Some(i) = self.tex.iter().position(|w| w.0 == id) {
            return &mut self.tex[i].1;
        }
        self.tex.push((id, Geo::default()));
        &mut self.tex.last_mut().unwrap().1
    }
    pub fn glass(&mut self, id: usize) -> &mut Geo {
        if let Some(i) = self.glass.iter().position(|w| w.0 == id) {
            return &mut self.glass[i].1;
        }
        self.glass.push((id, Geo::default()));
        &mut self.glass.last_mut().unwrap().1
    }
    /// The geometry of level of detail `lod` (0 nearest) of the planting on texture `id`.
    pub fn veg(&mut self, lod: usize, id: usize) -> &mut Geo {
        let l = &mut self.veg[lod];
        if let Some(i) = l.iter().position(|w| w.0 == id) {
            return &mut l[i].1;
        }
        l.push((id, Geo::default()));
        &mut l.last_mut().unwrap().1
    }
    pub fn water(&mut self, k: crate::gfx::WaterKind) -> &mut Geo {
        if let Some(i) = self.water.iter().position(|w| w.0 == k) {
            return &mut self.water[i].1;
        }
        self.water.push((k, Geo::default()));
        &mut self.water.last_mut().unwrap().1
    }
    pub fn is_empty(&self) -> bool {
        self.solid.is_empty() && self.glow.is_empty() && self.gloss.is_empty() && self.lamp.is_empty() && self.tex.iter().all(|t| t.1.is_empty()) && self.glass.iter().all(|t| t.1.is_empty()) && self.water.iter().all(|t| t.1.is_empty()) && self.veg.iter().flatten().all(|t| t.1.is_empty()) && self.sliders.is_empty() && self.near.is_empty()
    }
}

/// A made-up skinned figure in the "HWM3" format, for tests: the eleven bones the game drives at
/// the joints of `models.rs`, a helper at every joint (the left knee's with a bulge), and a mesh
/// `skin` that is a square tube down the left leg, weighted across the knee.
#[cfg(test)]
pub(crate) fn synthetic_hwm3() -> Vec<u8> {
    let joints = crate::models::rest_joints();
    let at = |n: &str| joints.iter().position(|j| j.0 == n).unwrap() as i32;
    let mut out: Vec<u8> = b"HWM3".to_vec();
    let name = |out: &mut Vec<u8>, n: &str| {
        let mut b = [0u8; 16];
        b[..n.len()].copy_from_slice(n.as_bytes());
        out.extend_from_slice(&b);
    };
    let helpers = [("hip_l", "body", "thigh_l"), ("hip_r", "body", "thigh_r"), ("knee_l", "thigh_l", "shin_l"), ("knee_r", "thigh_r", "shin_r"), ("shoulder_l", "body", "upper_l"), ("shoulder_r", "body", "upper_r"), ("elbow_l", "upper_l", "fore_l"), ("elbow_r", "upper_r", "fore_r"), ("neck", "body", "head")];
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&((joints.len() + helpers.len()) as u32).to_le_bytes());
    let parents = [-1, at("body"), at("body"), at("body"), at("thigh_l"), at("thigh_r"), at("body"), at("body"), at("upper_l"), at("upper_r"), at("fore_r")];
    for (k, (n, p)) in joints.iter().enumerate() {
        name(&mut out, n);
        out.extend_from_slice(&parents[k].to_le_bytes());
        p.iter().for_each(|f| out.extend_from_slice(&f.to_le_bytes()));
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(-1i32).to_le_bytes());
        out.extend_from_slice(&(-1i32).to_le_bytes());
        out.extend_from_slice(&[0u8; 12]);
    }
    for (n, a, b) in helpers {
        name(&mut out, n);
        out.extend_from_slice(&at(a).to_le_bytes());
        joints[at(b) as usize].1.iter().for_each(|f| out.extend_from_slice(&f.to_le_bytes()));
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&at(a).to_le_bytes());
        out.extend_from_slice(&at(b).to_le_bytes());
        let bulge: [f32; 3] = if n == "knee_l" { [0.0, 0.0, 0.03] } else { [0.0; 3] };
        bulge.iter().for_each(|f| out.extend_from_slice(&f.to_le_bytes()));
    }
    // the tube: five rings of four, the middle one on the knee
    let (thigh, shin, knee) = (at("thigh_l") as u8, at("shin_l") as u8, (joints.len() + 2) as u8);
    let ys = [0.0f32, 0.2, 0.4, 0.6, 0.8];
    name(&mut out, "skin");
    out.extend_from_slice(&((ys.len() * 4) as u32).to_le_bytes());
    out.extend_from_slice(&(((ys.len() - 1) * 8) as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 12]);
    out.extend_from_slice(&1u32.to_le_bytes());
    for (r, y) in ys.iter().enumerate() {
        for k in 0..4 {
            let a = (k as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
            let (nx, nz) = (a.sin(), a.cos());
            for f in [0.1 + nx * 0.07, *y, nz * 0.07, nx, 0.0, nz, k as f32 / 4.0, 1.0 - y] {
                out.extend_from_slice(&f.to_le_bytes());
            }
            let (bones, weights) = match r {
                0 | 1 => ([shin, 0, 0, 0], [255, 0, 0, 0]),
                2 => ([knee, thigh, shin, 0], [127, 64, 64, 0]),
                _ => ([thigh, 0, 0, 0], [255, 0, 0, 0]),
            };
            out.extend_from_slice(&bones);
            out.extend_from_slice(&weights);
        }
    }
    for r in 0..ys.len() as u32 - 1 {
        for k in 0..4u32 {
            let (a, b, c, d) = (r * 4 + k, r * 4 + (k + 1) % 4, (r + 1) * 4 + (k + 1) % 4, (r + 1) * 4 + k);
            for i in [a, b, c, a, c, d] {
                out.extend_from_slice(&i.to_le_bytes());
            }
        }
    }
    out
}

/// The shipped characters that are skinned, by file name: the player and any townsperson whose
/// file has bones.
#[cfg(test)]
pub(crate) fn shipped_skinned() -> Vec<(&'static str, &'static Hwm)> {
    std::iter::once(5).chain(M_PEOPLE..M_PEOPLE + PERSON_COUNT).chain(M_CAST_MORE..M_CAST_MORE + CAST_MORE).chain(M_FOLK..M_FOLK + FOLK_COUNT).map(|i| (MODEL_FILES[i], file(i))).filter(|(_, f)| !f.bones.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A client binds, for every texture id, the PNG `shipped_png` names, or else what
    /// `tex::generate` makes, which for an id it does not know is the sky. Every id but the
    /// reserved one must have one or the other, every shipped file must be in `game/assets/`, and every model file must
    /// have its atlas.
    #[test]
    fn every_model_and_texture_the_core_draws_has_a_source() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../game/assets");
        let sky = crate::tex::generate(crate::tex::T_RESERVED_21).rgba;
        let mut missing = vec![];
        for t in 0..crate::tex::T_COUNT {
            match shipped_png(t) {
                Some(f) if !assets.join(f).is_file() => missing.push(format!("{t}: {f} not in game/assets")),
                Some(_) => {}
                None if t != crate::tex::T_RESERVED_21 && crate::tex::generate(t).rgba == sky => {
                    missing.push(format!("{t}: neither shipped nor generated (it would be drawn in the sky texture)"))
                }
                None => {}
            }
        }
        for (i, name) in MODEL_FILES.iter().enumerate() {
            for ext in ["hwm", "png"] {
                if !assets.join(format!("{name}.{ext}")).is_file() {
                    missing.push(format!("model {i} {name}.{ext} not in game/assets"));
                }
            }
        }
        assert!(missing.is_empty(), "{missing:#?}");
    }

    /// What the WebGPU client downloads from `game/assets-webgpu/` (normal and roughness maps,
    /// compressed meshes, KTX2 copies) is made by `tools/maps` from `game/assets/`, which a bake
    /// rewrites. `game/assets-webgpu/sources.txt` (`tools/maps/src/fresh.rs`) holds a hash of
    /// what each file there was made from: every source must still hash to it, and every
    /// delivered `.png` and `.hwm` must be the source of something. By content, since a checkout
    /// gives files the time they were checked out.
    #[test]
    fn the_webgpu_assets_are_made_from_the_delivered_ones() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let run = "run `cargo run --release --manifest-path tools/maps/Cargo.toml` and commit game/assets-webgpu \
                   (on the build machine: CAG_SLOT=<slot> harness/remote.sh sh '<that command>', then fetch \
                   game/assets-webgpu/ back as harness/README.md says)";
        let list = std::fs::read_to_string(root.join("game/assets-webgpu/sources.txt")).unwrap_or_else(|e| panic!("game/assets-webgpu/sources.txt: {e}; {run}"));
        let fnv = |p: &std::path::Path| {
            let b = std::fs::read(p).unwrap_or_default();
            format!("{:016x}", b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x0100_0000_01b3)))
        };
        let mut hashes: std::collections::HashMap<&str, String> = Default::default();
        let mut stale = vec![];
        for (derived, sources) in list.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(' ')) {
            if !root.join("game/assets-webgpu").join(derived).is_file() {
                stale.push(format!("{derived}: missing"));
            }
            for (src, h) in sources.split(' ').filter_map(|s| s.rsplit_once('=')) {
                let now = hashes.entry(src).or_insert_with(|| fnv(&root.join(src)));
                if now != h {
                    stale.push(format!("{derived}: {src} has changed since it was made"));
                }
            }
        }
        let mut names: Vec<String> = std::fs::read_dir(root.join("game/assets")).unwrap().filter_map(|e| e.ok()?.file_name().into_string().ok()).collect();
        names.sort();
        for f in names.iter().filter(|f| f.ends_with(".png") || f.ends_with(".hwm")) {
            if !hashes.contains_key(format!("game/assets/{f}").as_str()) {
                stale.push(format!("game/assets/{f}: nothing in game/assets-webgpu is made from it"));
            }
        }
        assert!(stale.is_empty(), "game/assets-webgpu is out of date with game/assets: {run}\n{}", stale.join("\n"));
    }

    #[test]
    fn a_skinned_file_is_read_with_its_bones_and_the_older_formats_still_are() {
        let f = parse_hwm_file(&synthetic_hwm3());
        assert_eq!((f.models.len(), f.bones.len()), (1, 20));
        let joints = crate::models::rest_joints();
        for (b, (n, p)) in f.bones.iter().zip(joints) {
            assert!(b.name == n && b.kind == 0 && (b.pivot - v3(p[0], p[1], p[2])).norm() < 1e-6, "{b:?}");
        }
        assert_eq!((f.bones[0].parent, f.bones[4].parent, f.bones[10].parent), (-1, 2, 9));
        let knee = &f.bones[13];
        assert!(knee.name == "knee_l" && knee.kind == 1 && (knee.a, knee.b) == (2, 4) && knee.bulge == v3(0.0, 0.0, 0.03) && knee.pivot == f.bones[4].pivot, "{knee:?}");
        let m = &f.models[0];
        assert!(m.name == "skin" && m.pivot == V3::zeros() && m.geo.v.len() == 20 && m.geo.w.len() == 20 && m.geo.t.len() == 32);
        assert_eq!(m.geo.w[8], Influence { bone: [13, 2, 4, 0], weight: [127, 64, 64, 0] });
        assert!((m.geo.v[19].position.y - 0.8).abs() < 1e-6 && (m.height - 0.8).abs() < 1e-6);
        for (v, w) in m.geo.v.iter().zip(&m.geo.w) {
            let t = v3(v.tangent.x, v.tangent.y, v.tangent.z);
            assert!((t.norm() - 1.0).abs() < 1e-3 && t.dot(&v.normal).abs() < 2e-2 && v.tangent.w.abs() == 1.0, "{v:?}");
            assert_eq!(w.weight.iter().map(|x| *x as u32).sum::<u32>(), 255);
        }
        // the influences travel with the mesh a client is given
        assert_eq!(m.geo.clone().build().w.len(), 20);
        // one triangle in each of the older formats: no pivot, then a pivot, never any bones
        for version in [1, 2] {
            let mut b: Vec<u8> = format!("HWM{version}").into_bytes();
            b.extend_from_slice(&1u32.to_le_bytes());
            b.extend_from_slice(b"part\0\0\0\0\0\0\0\0\0\0\0\0");
            b.extend_from_slice(&3u32.to_le_bytes());
            b.extend_from_slice(&1u32.to_le_bytes());
            if version == 2 {
                [1.0f32, 2.0, 3.0].iter().for_each(|f| b.extend_from_slice(&f.to_le_bytes()));
            }
            for k in 0..3 {
                for f in [k as f32, (k % 2) as f32, 0.0, 0.0, 0.0, if k == 0 { 0.0 } else { 1.0 }, k as f32, (k % 2) as f32] {
                    b.extend_from_slice(&f.to_le_bytes());
                }
            }
            [0u32, 1, 2].iter().for_each(|i| b.extend_from_slice(&i.to_le_bytes()));
            let f = parse_hwm_file(&b);
            let m = &f.models[0];
            assert!(f.bones.is_empty() && m.name == "part" && m.geo.v.len() == 3 && m.geo.w.is_empty() && m.geo.t.len() == 1);
            assert_eq!(m.pivot, if version == 2 { v3(1.0, 2.0, 3.0) } else { V3::zeros() });
            assert_eq!(parse_hwm(&b).len(), 1);
            // the vertex that came without a normal has its triangle's
            assert!((m.geo.v[0].normal - v3(0.0, 0.0, -1.0)).norm() < 1e-6 && m.geo.v[1].normal == v3(0.0, 0.0, 1.0));
        }
    }

    /// Converts nothing: checks each shipped character file that is skinned ("HWM3") against what
    /// the game assumes of it. With no such file yet it passes without looking at anything.
    #[test]
    fn shipped_skinned_characters_fit_the_games_skeleton() {
        let joints = crate::models::rest_joints();
        for (name, f) in shipped_skinned() {
            let skins: Vec<&Model> = f.models.iter().filter(|m| !m.geo.w.is_empty()).collect();
            assert!(skins.len() == 1 && skins[0].name == "skin" && skins[0].pivot.norm() < 1e-6, "{name}: one skinned mesh called skin with no pivot");
            // (Bevy skins with up to 256 bone matrices: room to spare)
            assert!(f.bones.len() <= 96, "{name}: {} bones", f.bones.len());
            for (j, p) in joints {
                let b = f.bones.iter().find(|b| b.name == j).unwrap_or_else(|| panic!("{name} has no bone {j}"));
                assert!(b.kind == 0 && (b.pivot - v3(p[0], p[1], p[2])).norm() < 1e-3, "{name}: bone {j} at {:?}, the game's joint is at {p:?}", b.pivot);
            }
            for b in &f.bones {
                assert!(b.kind <= 1, "{name}: bone {} of kind {}", b.name, b.kind);
                // (the face's and the fingers' bones are driven by `face.rs` and `gesture.rs`)
                // (skeleton v2's trunk and feet, `assets/hwm.py` `HumanSkeleton`: until the game
                // drives them each hangs from its parent, and the figure moves as before)
                const V2: [&str; 7] = ["spine", "spine2", "chest", "chest2", "clav", "foot", "toe"];
                let acted = crate::face::BONES.iter().chain(crate::gesture::BONES.iter()).chain(V2.iter()).any(|n| b.name == *n || b.name.strip_suffix("_l").or(b.name.strip_suffix("_r")) == Some(*n));
                assert!(b.kind == 1 || acted || joints.iter().any(|j| j.0 == b.name), "{name}: the game drives no part called {}", b.name);
                if b.kind == 1 {
                    let part = |i: i32| usize::try_from(i).ok().and_then(|i| f.bones.get(i)).filter(|p| p.kind == 0);
                    let (Some(_), Some(at)) = (part(b.a), part(b.b)) else { panic!("{name}: helper {} must go between two of the game's parts", b.name) };
                    assert!((b.pivot - at.pivot).norm() < 1e-3, "{name}: helper {} is not at the joint of {}", b.name, at.name);
                    assert!(b.bulge.norm() < 0.2, "{name}: helper {} bulges {:?} m", b.name, b.bulge);
                }
            }
            let g = &skins[0].geo;
            assert_eq!(g.w.len(), g.v.len());
            // which side of the figure each limb's own vertices are on
            let mut side = vec![(0.0f32, 0.0f32); f.bones.len()];
            for (k, (v, w)) in g.v.iter().zip(&g.w).enumerate() {
                assert_eq!(w.weight.iter().map(|x| *x as u32).sum::<u32>(), 255, "{name}: weights of vertex {k}");
                for (b, wt) in w.bone.iter().zip(w.weight) {
                    assert!((*b as usize) < f.bones.len() && (wt > 0 || *b == 0), "{name}: vertex {k} bone {b} weight {wt}");
                    if wt > 200 {
                        side[*b as usize].0 += v.position.x;
                        side[*b as usize].1 += 1.0;
                    }
                }
                let t = v3(v.tangent.x, v.tangent.y, v.tangent.z);
                assert!((v.normal.norm() - 1.0).abs() < 1e-2, "{name}: normal of vertex {k}");
                assert!((t.norm() - 1.0).abs() < 1e-3 && t.dot(&v.normal).abs() < 2e-2 && v.tangent.w.abs() == 1.0, "{name}: tangent of vertex {k}");
            }
            for (b, (x, n)) in f.bones.iter().zip(side) {
                let want = if b.name.ends_with("_l") { 1.0 } else if b.name.ends_with("_r") { -1.0 } else { continue };
                // (a face bone may own no vertex outright: the corner of a mouth is shared with the head)
                let game = joints.iter().any(|j| j.0 == b.name);
                assert!(b.kind != 0 || (!game && n == 0.0) || (n > 0.0 && x / n * want > 0.015), "{name}: the vertices of {} are at x {} (+x is the figure's left)", b.name, x / n.max(1.0));
            }
            for t in &g.t {
                assert!(t.0.iter().all(|i| (*i as usize) < g.v.len()), "{name}: triangle index");
            }
            println!("{name}: {} bones, {} vertices, {} triangles", f.bones.len(), g.v.len(), g.t.len());
        }
    }

    /// Pixels (`cell` metres square) of an orthographic view of `g` from the direction turned
    /// `yaw` about y from the front (+z) and raised `pitch`, inside the figure's outline but with
    /// no face turned towards the viewer: the game draws people with their backs culled, so there
    /// it shows what is behind the figure. Only pixels whose nearest face is between heights
    /// `y0` and `y1` are counted.
    fn see_through(g: &Geo, yaw: f32, pitch: f32, cell: f32, y0: f32, y1: f32) -> usize {
        let (cy, sy, cp, sp) = (yaw.cos(), yaw.sin(), pitch.cos(), pitch.sin());
        let q: Vec<V3> = g
            .v
            .iter()
            .map(|v| {
                let p = v.position;
                let (x, z) = (p.x * cy - p.z * sy, p.x * sy + p.z * cy);
                v3(x, p.y * cp - z * sp, p.y * sp + z * cp)
            })
            .collect();
        let (lo, hi) = q.iter().fold((v3(f32::MAX, f32::MAX, 0.0), v3(f32::MIN, f32::MIN, 0.0)), |(lo, hi), p| (lo.inf(p), hi.sup(p)));
        let (nx, ny) = (((hi.x - lo.x) / cell) as usize + 2, ((hi.y - lo.y) / cell) as usize + 2);
        // per pixel: depth and height of the nearest face, whether any face there is a front
        let mut px = vec![(f32::MIN, 0.0f32, false, false); nx * ny];
        for t in &g.t {
            let [a, b, c] = t.0.map(|i| q[i as usize]);
            let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
            if area.abs() < 1e-12 {
                continue;
            }
            let front = area > 0.0;
            let y = t.0.iter().map(|i| g.v[*i as usize].position.y).sum::<f32>() / 3.0;
            let i0 = ((a.x.min(b.x).min(c.x) - lo.x) / cell).floor().max(0.0) as usize;
            let i1 = (((a.x.max(b.x).max(c.x) - lo.x) / cell).ceil() as usize).min(nx - 1);
            let j0 = ((a.y.min(b.y).min(c.y) - lo.y) / cell).floor().max(0.0) as usize;
            let j1 = (((a.y.max(b.y).max(c.y) - lo.y) / cell).ceil() as usize).min(ny - 1);
            for j in j0..=j1 {
                let sy = lo.y + (j as f32 + 0.5) * cell;
                for i in i0..=i1 {
                    let sx = lo.x + (i as f32 + 0.5) * cell;
                    let w0 = ((b.x - sx) * (c.y - sy) - (c.x - sx) * (b.y - sy)) / area;
                    let w1 = ((c.x - sx) * (a.y - sy) - (a.x - sx) * (c.y - sy)) / area;
                    if w0 < 0.0 || w1 < 0.0 || w0 + w1 > 1.0 {
                        continue;
                    }
                    let d = w0 * a.z + w1 * b.z + (1.0 - w0 - w1) * c.z;
                    let p = &mut px[j * nx + i];
                    if !p.3 || d > p.0 {
                        (p.0, p.1) = (d, y);
                    }
                    p.2 |= front;
                    p.3 = true;
                }
            }
        }
        px.iter().filter(|p| p.3 && !p.2 && (y0..=y1).contains(&p.1)).count()
    }

    /// No shipped person shows what is behind them through their clothes: seen from all round,
    /// level and from a little below, every pixel inside the outline from the hips up has a face
    /// turned towards the viewer, but for a few along an outline. (Abraham showed the allotment
    /// through his chest at the foot of his waistcoat's V, 152 pixels from in front, where his
    /// shirt had been trimmed away too high; the inside of an open jacket past its front edge,
    /// the inside of a collar and the underside of a hat's brim were missing the same way.) From
    /// above it is a little less strict: looking down past a collar or the top of a jacket into
    /// the gap round the neck showed up to 41 pixels until the tops that stand off the neck had
    /// that gap floored (`person_kit.Body.neck_fill`, Ladjo's `kerchief_top`).
    #[test]
    fn shipped_people_are_not_see_through() {
        const CELL: f32 = 0.004;
        let mut bad = vec![];
        for (name, f) in shipped_skinned() {
            let Some(skin) = f.models.iter().find(|m| m.name == "skin") else { continue };
            for (pitches, most, label) in [([-0.15f32, 0.0], 16, "level or below"), ([0.3, 0.3], 8, "from above")] {
                let mut worst = (0, 0.0);
                for yaw in [0.0f32, 0.7, -0.7, 1.57, -1.57, 2.4, -2.4, std::f32::consts::PI] {
                    for pitch in pitches {
                        let n = see_through(&skin.geo, yaw, pitch, CELL, 0.9, 2.0);
                        if n > worst.0 {
                            worst = (n, yaw);
                        }
                    }
                }
                println!("{name}: {label}, at most {} see-through pixels of {} mm (turned {})", worst.0, CELL * 1000.0, worst.1);
                if worst.0 > most {
                    bad.push(format!("{name}: {} pixels {label}, turned {}", worst.0, worst.1));
                }
            }
        }
        assert!(bad.is_empty(), "see-through (assets/people.py `chest=1` shows where): {bad:#?}");
    }

    #[test]
    fn see_through_finds_a_hole_and_not_a_closed_box() {
        // a box of twelve triangles facing out, then the same with its front face taken away
        let mut g = Geo::default();
        let c = [(-1.0, 0.0, -1.0), (1.0, 0.0, -1.0), (1.0, 2.0, -1.0), (-1.0, 2.0, -1.0), (-1.0, 0.0, 1.0), (1.0, 0.0, 1.0), (1.0, 2.0, 1.0), (-1.0, 2.0, 1.0)];
        g.v = c.iter().map(|&(x, y, z)| Vertex { position: v3(x * 0.2, y * 0.5 + 0.8, z * 0.2), tex_coord: Vector2::zeros(), normal: V3::zeros(), tangent: Vector4::zeros() }).collect();
        let quads = [[4, 5, 6, 7], [1, 0, 3, 2], [0, 4, 7, 3], [5, 1, 2, 6], [7, 6, 2, 3], [0, 1, 5, 4]];
        g.t = quads.iter().flat_map(|q| [TriangleDefinition([q[0], q[1], q[2]]), TriangleDefinition([q[0], q[2], q[3]])]).collect();
        for (yaw, pitch) in [(0.0, 0.0), (0.7, -0.15), (std::f32::consts::PI, 0.3)] {
            assert_eq!(see_through(&g, yaw, pitch, 0.01, 0.0, 2.0), 0);
        }
        g.t.drain(0..2);
        let n = see_through(&g, 0.0, 0.0, 0.01, 0.0, 2.0);
        assert!((3800..=4100).contains(&n), "{n}");
        // (seen from behind, the front's absence does not show)
        assert_eq!(see_through(&g, std::f32::consts::PI, 0.0, 0.01, 0.0, 2.0), 0);
    }

    #[test]
    fn every_car_has_its_parts_its_notes_and_glass_that_can_be_told_apart() {
        for i in 0..CAR_COUNT {
            let name = MODEL_FILES[M_CARS + i];
            let models = car_models(i);
            let part = |n: &str| models.iter().find(|m| m.name == n).unwrap_or_else(|| panic!("{name} has no {n}"));
            for n in ["body", "wheel_fl", "wheel_fr", "wheel_rl", "wheel_rr", "door_fl", "door_fr"] {
                part(n);
            }
            let info = car_info(i).unwrap_or_else(|| panic!("{name}.json could not be read"));
            // right-hand drive: the seat is on the right (-x), inside the car, and the lamps at its ends
            assert!(info.seat.x < -0.2 && info.seat.x > -0.6 && info.seat.y > 0.4 && info.seat.y < 1.2, "{name} seat {:?}", info.seat);
            assert!(info.headlamps.len() == 2 && info.headlamps[0].z > 1.5 && info.taillamps.len() == 2 && info.taillamps[0].z < -1.5, "{name} lamps");
            assert!((0.2..0.45).contains(&info.wheel_radius) && (0.8..1.3).contains(&info.door_open) && (1.2..2.2).contains(&info.height), "{name} sizes");
            let area = |g: &Geo| g.t.iter().map(|t| (g.v[t.0[1] as usize].position - g.v[t.0[0] as usize].position).cross(&(g.v[t.0[2] as usize].position - g.v[t.0[0] as usize].position)).norm() * 0.5).sum::<f32>();
            let body = part("body");
            let (rest, glass) = split_glass(&body.geo, body.pivot);
            assert_eq!(rest.t.len() + glass.t.len(), body.geo.t.len());
            // both faces of a windscreen, a rear screen and some side glass: 2 to 9 square metres
            let a = area(&glass);
            assert!((2.0..9.0).contains(&a), "{name} body glass {a} m2");
            let door = part("door_fr");
            let a = area(&split_glass(&door.geo, door.pivot).1);
            assert!((0.3..1.6).contains(&a), "{name} door glass {a} m2");
            println!("{name}: {} parts, body glass {:.2} m2 in {} of {} triangles", models.len(), area(&glass), glass.t.len(), body.geo.t.len());
            let all: usize = models.iter().map(|m| m.geo.t.len()).sum();
            for cell in [0.08f32, 0.11, 0.14] {
                let n: usize = models.iter().map(|m| coarse(&m.geo, cell, 1.0 / 24.0, &mut Default::default()).t.len()).sum();
                println!("   coarse at {cell} m: {n} of {all} triangles");
            }
        }
    }

    #[test]
    fn the_bus_has_its_parts_its_notes_and_glass() {
        let models = car_models(CAR_BUS);
        for n in ["body", "wheel_fl", "wheel_fr", "wheel_rl", "wheel_rr", "door_fl", "door_fl2"] {
            assert!(models.iter().any(|m| m.name == n), "car_bus has no {n}");
        }
        // baked in its livery: nothing to tint
        assert!(!models.iter().any(|m| m.name.ends_with("_paint")));
        let tris: usize = models.iter().map(|m| m.geo.t.len()).sum();
        assert!(tris < 8000, "car_bus has {tris} triangles");
        let info = car_info(CAR_BUS).expect("car_bus.json");
        // the driver on the right at the front, a passenger on the left behind the door
        assert!(info.seat.x < -0.3 && info.seat.z > 3.0 && info.seat.y > 1.0, "seat {:?}", info.seat);
        let (door, pass) = (info.door.expect("door"), info.passenger.expect("passenger seat"));
        assert!(door.x > 1.2 && door.z > 3.0 && pass.x > 0.3 && pass.z < door.z, "door {door:?}, passenger {pass:?}");
        // the leaves fold inwards: the front one turns the other way from a car's nearside door
        assert!(info.door_open < -1.2 && (2.5..3.2).contains(&info.height) && (0.4..0.5).contains(&info.wheel_radius));
        let body = models.iter().find(|m| m.name == "body").unwrap();
        let area = |g: &Geo| g.t.iter().map(|t| (g.v[t.0[1] as usize].position - g.v[t.0[0] as usize].position).cross(&(g.v[t.0[2] as usize].position - g.v[t.0[0] as usize].position)).norm() * 0.5).sum::<f32>();
        let glass = area(&split_glass(&body.geo, body.pivot).1);
        // both faces of the windscreen, the rear window and thirteen side windows
        assert!((25.0..45.0).contains(&glass), "car_bus body glass {glass} m2");
        let leaf = models.iter().find(|m| m.name == "door_fl").unwrap();
        assert!(area(&split_glass(&leaf.geo, leaf.pivot).1) > 0.5);
    }

    #[test]
    fn shipped_models_have_tangents_in_the_baked_frame() {
        // a flat panel facing +z with u along +x and v running DOWN the image (down = -y):
        // the bitangent must point up the image, so cross(n, t) = +y gives w = +1
        let mut g = Geo::default();
        let vtx = |x: f32, y: f32, u: f32, v: f32| Vertex { position: v3(x, y, 0.0), tex_coord: Vector2::new(u, v), normal: v3(0.0, 0.0, 1.0), tangent: Vector4::zeros() };
        g.v = vec![vtx(0.0, 0.0, 0.0, 1.0), vtx(1.0, 0.0, 1.0, 1.0), vtx(1.0, 1.0, 1.0, 0.0), vtx(0.0, 1.0, 0.0, 0.0)];
        g.t = vec![TriangleDefinition([0, 1, 2]), TriangleDefinition([0, 2, 3])];
        hwm_tangents(&mut g);
        for v in &g.v {
            assert!((v.tangent - Vector4::new(1.0, 0.0, 0.0, 1.0)).norm() < 1e-5, "{:?}", v.tangent);
        }
        // every shipped model: unit tangents, perpendicular to the normal
        for m in vardo_models().iter().chain(player_models()).chain(car_models(0)) {
            for v in &m.geo.v {
                let t = v3(v.tangent.x, v.tangent.y, v.tangent.z);
                assert!((t.norm() - 1.0).abs() < 1e-3 && t.dot(&v.normal).abs() < 2e-2 && v.tangent.w.abs() == 1.0);
            }
        }
    }

    #[test]
    fn people_and_props_are_all_there() {
        for i in 0..PERSON_FOLK + FOLK_COUNT {
            let m = person_models(i);
            // one skinned mesh, or the eleven rigid parts
            if m.iter().any(|p| !p.geo.w.is_empty()) {
                assert!(!person_bones(i).is_empty());
                continue;
            }
            for n in ["body", "head", "thigh_l", "thigh_r", "shin_l", "shin_r", "upper_l", "upper_r", "fore_l", "fore_r", "hand_r"] {
                assert!(m.iter().any(|p| p.name == n), "{} has no {n}", MODEL_FILES[person_file(i)]);
            }
        }
        // every named cast member's model is their own file, and none is a townsperson's
        for (i, n) in CAST_MODELS.iter().enumerate() {
            let m = cast_person(i);
            assert!(m >= PERSON_CAST, "{n} wears a townsperson's model");
            assert_eq!(MODEL_FILES[person_file(m)], format!("person_{n}"));
            assert_eq!(shipped_png(person_tex(m)), Some(PNG_FILES[person_file(m)]));
            assert!(person_models(m).iter().any(|p| !p.geo.w.is_empty()), "person_{n} is skinned");
        }
        assert_eq!(MODEL_FILES[M_PROPS + PropModel::Beacon as usize], "prop_beacon");
        assert_eq!(MODEL_FILES[M_PROPS + PropModel::BsPrison as usize], "bs_prison");
        assert_eq!(M_FOLK_PROP + 1, MODEL_FILES.len());
        for (i, n) in FOLK.iter().enumerate() {
            assert_eq!(MODEL_FILES[person_file(PERSON_FOLK + i)], format!("person_{n}"));
            assert_eq!(shipped_png(person_tex(PERSON_FOLK + i)), Some(PNG_FILES[person_file(PERSON_FOLK + i)]));
            assert!(person_models(PERSON_FOLK + i).iter().any(|p| !p.geo.w.is_empty()), "person_{n} is skinned");
        }
        assert_eq!(shipped_png(crate::tex::T_FOLK_PROP), Some("prop_folk.png"));
        for p in ["pram", "shoptrolley", "guitar", "case"] {
            assert!(folk_props().iter().any(|m| m.name == p), "prop_folk has no {p}");
        }
        assert_eq!(shipped_png(crate::tex::T_BUS), Some("car_bus.png"));
        assert_eq!(car_name(CAR_BUS), "car_bus");
        assert_eq!(shipped_png(crate::tex::T_SHEEP), Some("sheep.png"));
        assert_eq!(shipped_png(crate::tex::T_SHEEP_LAMB), Some("sheep_lamb.png"));
        for n in ["body", "neck", "head", "ear_l", "ear_r", "horns", "fl", "fr", "hl", "hr", "tail"] {
            assert!(sheep_models().iter().any(|p| p.name == n), "the sheep has no {n}");
        }
        assert_eq!(shipped_png(prop_tex(PropModel::BsPrison)), Some("bs_prison.png"));
        assert_eq!(shipped_png(prop_tex(PropModel::PrisonGate)), Some("prop_prisongate.png"));
        for p in ["body", "gate_l", "gate_r", "wicket"] {
            assert!(prop_models(PropModel::PrisonGate).iter().any(|m| m.name == p), "prop_prisongate has no {p}");
        }
        assert_eq!(shipped_png(prop_tex(PropModel::Beacon)), Some("prop_beacon.png"));
        assert_eq!(MODEL_FILES[M_PROPS + PropModel::Wheelie as usize], "prop_wheelie");
        assert!(prop_models(PropModel::Wheelie).iter().any(|p| p.name == "body_paint"));
        assert_eq!(shipped_png(crate::tex::T_PROPS + PropModel::Skip as usize), Some("prop_skip.png"));
        assert_eq!(shipped_png(crate::tex::T_CARS + 5), Some("car_hatch.png"));
        assert_eq!(shipped_png(crate::tex::T_HORSE_BAY), Some("horse_bay.png"));
    }
}
