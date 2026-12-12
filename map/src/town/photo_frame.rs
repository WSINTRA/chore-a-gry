//! A small framed photograph standing on its easel back: the author's own family photograph
//! (`T_PHOTO_GRANDAD`, `game/assets/photo_grandad.png`; not under the project's licence:
//! `CREDITS.md`). It is only ever this picture in this frame: the face is never put on a
//! character, a model or any other texture.
//!
//! The frame is a dark wooden moulding with a thin tarnished-brass slip round the print, a
//! backboard and a strut behind; about 19 cm tall, leant back a little. The print is a single
//! quad behind the moulding's face, its material a touch glossy for the glass (`tex.rs`'s
//! roughness for it; no separate pane, nothing blended). The texture is the photograph's own
//! pixels, unresampled, at the top left of a power-of-two image (its edges carried out into the
//! rest), so the quad's corners are the photograph's corners.
use super::*;

/// The print's size on the texture (`game/assets/photo_grandad.png` is 512 x 1024; the
/// photograph is its top-left 428 x 554).
const U1: f32 = 428.0 / 512.0;
const V1: f32 = 554.0 / 1024.0;
/// The print's height in metres; its width keeps the photograph's shape.
const PRINT_H: f32 = 0.15;
const PRINT_W: f32 = PRINT_H * 428.0 / 554.0;
/// The moulding's width round the print, and its depth.
const MOULD: f32 = 0.022;
const DEPTH: f32 = 0.016;
/// How far it leans back from upright (radians).
const LEAN: f32 = 0.2;

/// The frame standing at (`x`, `z`) on a surface at height `y`, its picture looking along the
/// unit vector `d` on the map.
pub(super) fn photo_frame(g: &mut Gen, x: f32, z: f32, y: f32, d: (f32, f32)) {
    let f = F::free(x, z, d.0, d.1);
    g.lifted(y, |g| {
        // local: x out of the picture, y up, z across it; leant back about its bottom edge
        let lean = f.mat(0.0, 0.0, 0.0) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), LEAN).to_homogeneous();
        let (ow, oh) = (PRINT_W + 2.0 * MOULD, PRINT_H + 2.0 * MOULD);
        let wood = 0x3a2516;
        let bx = |g: &mut Gen, hex: u32, c: V3, s: V3| {
            g.p.col(hex).cuboid_m(&(lean * tr(c.x, c.y, c.z)), s, (1.0, 1.0, 1.0));
        };
        // the moulding: top and bottom rails the full width, the stiles between them
        for cy in [MOULD * 0.5, oh - MOULD * 0.5] {
            bx(g, wood, v3(0.0, cy, 0.0), v3(DEPTH, MOULD, ow));
        }
        for cz in [-1.0f32, 1.0] {
            bx(g, wood, v3(0.0, oh * 0.5, cz * (ow - MOULD) * 0.5), v3(DEPTH, PRINT_H, MOULD));
        }
        // the slip: a thin dull brass line round the print, a little proud of it
        let (slip, sd, sx) = (0x6e5c34, 0.004, DEPTH * 0.5 - 0.004);
        for cy in [MOULD - sd * 0.5, oh - MOULD + sd * 0.5] {
            bx(g, slip, v3(sx, cy, 0.0), v3(0.006, sd, PRINT_W + 2.0 * sd));
        }
        for cz in [-1.0f32, 1.0] {
            bx(g, slip, v3(sx, oh * 0.5, cz * (PRINT_W + sd) * 0.5), v3(0.006, PRINT_H, sd));
        }
        // the backboard
        bx(g, 0x4a3826, v3(-DEPTH * 0.5 - 0.002, oh * 0.5, 0.0), v3(0.004, oh - 0.006, ow - 0.006));
        // the print, under the glass, facing out (corners anticlockwise as seen from the front)
        let px = DEPTH * 0.5 - 0.007;
        let (y0, y1, hz) = (MOULD, MOULD + PRINT_H, PRINT_W * 0.5);
        let p = |y: f32, z: f32| lean.transform_point(&nalgebra::Point3::new(px, y, z)).coords;
        g.p.tex(T_PHOTO_GRANDAD).quad([p(y0, hz), p(y0, -hz), p(y1, -hz), p(y1, hz)], [(0.0, V1), (U1, V1), (U1, 0.0), (0.0, 0.0)]);
        // the strut: from high on the back down to the surface behind, holding it at its lean
        let hinge = lean.transform_point(&nalgebra::Point3::new(-DEPTH * 0.5 - 0.004, oh * 0.72, 0.0)).coords;
        let to_hinge = f.mat(0.0, 0.0, 0.0).try_inverse().unwrap_or_else(Matrix4::identity) * hinge.push(1.0);
        let (hx, hy) = (to_hinge.x, to_hinge.y);
        let foot = hx - 0.07;
        let len = (hx - foot).hypot(hy);
        let a = hy.atan2(hx - foot);
        let m = f.mat((hx + foot) * 0.5, hy * 0.5, 0.0) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), a).to_homogeneous();
        g.p.col(0x4a3826).cuboid_m(&m, v3(len, 0.004, 0.03), (1.0, 1.0, 1.0));
    });
}
