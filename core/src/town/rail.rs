//! The branch line: plain track through a country block (`rail`), the level crossing where a
//! road crosses it at a block's edge, and the terminus (`station`): a platform, a small brick
//! station house, the running-in board, buffer stops and a two-car diesel unit standing in.
//! The track runs north to south through the middle of its blocks, off the end of the viaduct.
use super::*;

/// Half the standard gauge.
const GAUGE: f32 = 0.72;

/// Rails and sleepers from `z0` to `z1` along x = `cx`, lying `y` above the ground, or level
/// at absolute height `deck` if given (the viaduct).
pub(super) fn rails(g: &mut Gen, cx: f32, z0: f32, z1: f32, y: f32, deck: Option<f32>) {
    let l = g.lift;
    let h = |x: f32, z: f32, up: f32| deck.unwrap_or_else(|| ground_y(x, z) + y) + up - l;
    let mut z = z0;
    while z < z1 - 1e-3 {
        let zb = (z + 4.0).min(z1);
        for s in [-1.0f32, 1.0] {
            let x = cx + s * GAUGE;
            // the head of the rail, bright, and its dark web
            g.p.col(0x8a8e92).quad([v3(x - 0.035, h(x, zb, 0.16), zb), v3(x + 0.035, h(x, zb, 0.16), zb), v3(x + 0.035, h(x, z, 0.16), z), v3(x - 0.035, h(x, z, 0.16), z)], [(0.0, 0.0); 4]);
            for (xa, xb) in [(x - 0.035, x - 0.035), (x + 0.035, x + 0.035)] {
                g.p.col(0x4a3a30).quad2([v3(xa, h(x, z, 0.0), z), v3(xb, h(x, zb, 0.0), zb), v3(xb, h(x, zb, 0.16), zb), v3(xa, h(x, z, 0.16), z)], [(0.0, 0.0); 4]);
            }
        }
        z = zb;
    }
    let mut z = z0 + 0.35;
    while z < z1 {
        g.p.col(0x4a4034).quad([v3(cx - 1.25, h(cx, z + 0.13, 0.03), z + 0.13), v3(cx + 1.25, h(cx, z + 0.13, 0.03), z + 0.13), v3(cx + 1.25, h(cx, z - 0.13, 0.03), z - 0.13), v3(cx - 1.25, h(cx, z - 0.13, 0.03), z - 0.13)], [(0.0, 0.0); 4]);
        z += 0.7;
    }
}
