//! What the fighting, Mallone's organisation and the town's prejudice put up in the world, as
//! nodes of the scene (BOXING HOOK, GANG HOOK, PREJUDICE HOOK in `Render::sync`):
//!
//! - the Skelby Gazette's billboards, lettered with the headline of the day (`prejudice.rs`:
//!   it follows the story and gets it wrong), rebuilt when it changes;
//! - the ring of stakes and rope where a fair fight is had (`fight.rs`, the venue the player
//!   is at or the fight going on);
//! - the boards over Mallone's respectable fronts, the skip hire and the boxing club (`gang.rs`).
//!
//! Everything is built only near the camera and taken away again further off.
use super::*;
use crate::gfx::H;

/// The renderer's part of it (`Render::extra`).
#[derive(Default)]
pub struct Extra {
    /// Billboards that have nodes: index into `prejudice::billboards`, the node, the headline it carries.
    boards: Vec<(usize, H, usize)>,
    ring: Option<((i32, i32), H)>,
    fronts: Vec<(usize, H)>,
}

const VIEW: f32 = 170.0;

/// A rectangle facing `n` (both sides), centred on `c`, `w` along `r` and `h` up.
fn rect(g: &mut Geo, c: V3, r: V3, w: f32, h: f32) {
    let up = v3(0.0, 1.0, 0.0);
    let (a, b) = (r * (w * 0.5), up * (h * 0.5));
    g.quad2([c - a - b, c + a - b, c + a + b, c - a + b], [(0.0, 0.0); 4]);
}

/// Capitals in 5 x 7 pixels, `px` metres to the pixel, centred on `c`, reading along `r`,
/// standing `lift` out from the face along `n`.
fn letters(g: &mut Geo, text: &str, c: V3, r: V3, n: V3, px: f32) {
    let count = text.chars().count() as f32;
    let w = count * 6.0 * px - px;
    let up = v3(0.0, 1.0, 0.0);
    let start = c - r * (w * 0.5) + up * (3.5 * px) + n * 0.012;
    for (k, ch) in text.chars().enumerate() {
        let Some(rows) = crate::tex::glyph_rows(ch) else { continue };
        for (row, bits) in rows.iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) != 0 {
                    let p = start + r * ((k as f32 * 6.0 + col as f32 + 0.5) * px) - up * ((row as f32 + 0.5) * px);
                    let (a, b) = (r * (px * 0.5), up * (px * 0.5));
                    g.quad2([p - a - b, p + a - b, p + a + b, p - a + b], [(0.0, 0.0); 4]);
                }
            }
        }
    }
}

/// Breaks a headline into lines of at most `n` characters, at spaces.
fn wrap_words(s: &str, n: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for w in s.split(' ') {
        match out.last_mut() {
            Some(l) if l.len() + 1 + w.len() <= n => {
                l.push(' ');
                l.push_str(w);
            }
            _ => out.push(w.to_string()),
        }
    }
    out
}

/// One billboard: a poster on two posts, the masthead in a red band, the headline under it.
fn billboard(scene: &mut Scene, mats: &Mats, x: f32, z: f32, face: f32, headline: &str) -> H {
    let mut p = Parts::default();
    let y0 = ground_y(x, z);
    let n = v3(face.sin(), 0.0, face.cos());
    // read from in front: left to right along the viewer's right
    let r = v3(face.cos(), 0.0, -face.sin());
    let (w, h, foot) = (3.6, 2.3, 0.55);
    let mid = v3(x, y0 + foot + h * 0.5, z);
    for s in [-1.0f32, 1.0] {
        let q = v3(x, y0, z) + r * (s * (w * 0.5 - 0.25)) - n * 0.08;
        p.col(0x4a4038).cuboid(q + v3(0.0, (foot + h) * 0.5, 0.0), v3(0.09, foot + h, 0.09));
    }
    // the frame and the back of the board
    p.col(0x2e3a2c).cuboid_m(&(Matrix4::new_translation(&(mid - n * 0.05)) * Matrix4::from_axis_angle(&Vector3::y_axis(), face)), v3(w + 0.14, h + 0.14, 0.08), (1.0, 1.0, 1.0));
    rect(p.col(0xeeeadc), mid + n * 0.0, r, w, h);
    let band = mid + v3(0.0, h * 0.5 - 0.26, 0.0);
    rect(p.col(0xb8231c), band + n * 0.006, r, w - 0.12, 0.4);
    letters(p.col(0xf6f2e6), "SKELBY GAZETTE", band + n * 0.004, r, n, 0.036);
    let lines = wrap_words(headline, 14);
    let px = 0.038;
    let step = 9.5 * px;
    let top = mid.y + h * 0.5 - 0.62;
    for (k, l) in lines.iter().enumerate() {
        letters(p.col(0x15130f), l, v3(mid.x, top - k as f32 * step, mid.z), r, n, px);
    }
    parts_node(scene, mats, p, true)
}

/// A business's board over its yard gate or door: name and the line under it.
fn front_board(scene: &mut Scene, mats: &Mats, f: &crate::gang::Front) -> H {
    let mut p = Parts::default();
    let face = f.face[0].atan2(f.face[1]);
    let (x, z) = (f.x - f.face[0] * 1.2, f.z - f.face[1] * 1.2);
    let y0 = ground_y(x, z);
    let n = v3(face.sin(), 0.0, face.cos());
    let r = v3(face.cos(), 0.0, -face.sin());
    let w = f.name.len() as f32 * 6.0 * 0.05 + 0.6;
    let mid = v3(x, y0 + 2.6, z);
    for s in [-1.0f32, 1.0] {
        let q = v3(x, y0, z) + r * (s * (w * 0.5 - 0.1));
        p.col(0x3a3a3a).cuboid(q + v3(0.0, 1.6, 0.0) - n * 0.06, v3(0.1, 3.2, 0.1));
    }
    let (bg, fg) = if f.key == "club" { (0x1a2a5a, 0xf2e6c8) } else { (0xe8c21a, 0x1a1a1a) };
    rect(p.col(bg), mid, r, w, 0.95);
    letters(p.col(fg), f.name, mid + v3(0.0, 0.16, 0.0), r, n, 0.05);
    letters(p.col(fg), f.line, mid - v3(0.0, 0.25, 0.0), r, n, 0.028);
    parts_node(scene, mats, p, true)
}

/// Stakes and a rope round a fair fight's ring.
fn ring(scene: &mut Scene, mats: &Mats, cx: f32, cz: f32) -> H {
    let mut p = Parts::default();
    let r = crate::fight::RING + 0.6;
    let n = 10;
    let pt = |k: usize| {
        let a = k as f32 / n as f32 * 2.0 * PI;
        let (x, z) = (cx + a.sin() * r, cz + a.cos() * r);
        v3(x, ground_y(x, z), z)
    };
    for k in 0..n {
        let q = pt(k);
        p.col(0x6a5032).cuboid(q + v3(0.0, 0.55, 0.0), v3(0.07, 1.1, 0.07));
        let (a, b) = (pt(k) + v3(0.0, 0.95, 0.0), pt(k + 1) + v3(0.0, 0.95, 0.0));
        // the rope sags a little between stakes
        let m = (a + b) * 0.5 - v3(0.0, 0.08, 0.0);
        for (u, v) in [(a, m), (m, b)] {
            let d = v - u;
            let l = d.norm();
            let yaw = d.x.atan2(d.z);
            let pitch = -(d.y / l).asin();
            let mtx = Matrix4::new_translation(&((u + v) * 0.5)) * Matrix4::from_axis_angle(&Vector3::y_axis(), yaw) * Matrix4::from_axis_angle(&Vector3::x_axis(), pitch);
            p.col(0xc8b48a).cuboid_m(&mtx, v3(0.035, 0.035, l), (1.0, 1.0, 1.0));
        }
    }
    parts_node(scene, mats, p, true)
}

impl Extra {
    pub fn sync(&mut self, scene: &mut Scene, mats: &Mats, sim: &mut Sim) {
        let cam = sim.cam.pos;
        let near = |x: f32, z: f32, r: f32| (x - cam.x).hypot(z - cam.z) < r;
        let loaded = |sim: &Sim, x: f32, z: f32| sim.world.cells.contains_key(&crate::world::cell_of(x, z));
        // billboards, with the headline of the day
        let head = sim.prej.headline();
        self.boards.retain(|&(k, h, was)| {
            let b = crate::prejudice::billboards()[k];
            let keep = was == head && near(b.0, b.1, VIEW + 20.0) && loaded(sim, b.0, b.1);
            if !keep {
                scene.remove(h);
            }
            keep
        });
        for (k, b) in crate::prejudice::billboards().iter().enumerate() {
            if near(b.0, b.1, VIEW) && loaded(sim, b.0, b.1) && !self.boards.iter().any(|q| q.0 == k) {
                let h = billboard(scene, mats, b.0, b.1, b.2, crate::prejudice::HEADLINES[head]);
                self.boards.push((k, h, head));
            }
        }
        // Mallone's fronts
        self.fronts.retain(|&(k, h)| {
            let f = &crate::gang::fronts()[k];
            let keep = near(f.x, f.z, VIEW + 20.0) && loaded(sim, f.x, f.z);
            if !keep {
                scene.remove(h);
            }
            keep
        });
        for (k, f) in crate::gang::fronts().iter().enumerate() {
            if near(f.x, f.z, VIEW) && loaded(sim, f.x, f.z) && !self.fronts.iter().any(|q| q.0 == k) {
                let h = front_board(scene, mats, f);
                self.fronts.push((k, h));
            }
        }
        // the ring
        let want = sim.ring_at().map(|(x, z)| ((x.round() as i32, z.round() as i32), x, z));
        if self.ring.as_ref().map(|r| r.0) != want.map(|w| w.0) {
            if let Some((_, h)) = self.ring.take() {
                scene.remove(h);
            }
            if let Some((key, x, z)) = want {
                self.ring = Some((key, ring(scene, mats, x, z)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
use crate::gfx::H;

    #[test]
    fn headlines_wrap_onto_the_board() {
        for h in crate::prejudice::HEADLINES {
            let lines = wrap_words(h, 14);
            assert!(lines.len() <= 4 && lines.iter().all(|l| l.len() <= 14 || !l.contains(' ')), "{h:?} -> {lines:?}");
        }
    }
}
