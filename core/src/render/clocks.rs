//! The soft clocks' hands and ants (`clocks.rs`; the watches themselves are the tile's,
//! `town/clocks.rs`). Made when the camera comes within `NEAR` of the oak: the hands of every
//! watch made again at each tick, bent over the face they lie on as the face is (so not one rigid
//! piece to turn), blued steel with a fleck of lume that shows after dark; and a few ants going
//! their rounds over the flat of the stump's watch, moved every frame.
use super::*;
use crate::clocks::{layout, ticks, Dial, Support};

/// Nearer than this the hands and the ants are drawn.
const NEAR: f32 = 60.0;
/// How many ants.
const ANTS: usize = 6;
/// Blued steel, and the lume.
const STEEL: u32 = 0x1c2948;
const LUME: u32 = 0x5f8a66;

#[derive(Default)]
pub(super) struct ClocksGfx {
    hands: Vec<H>,
    tick: Option<u64>,
    ants: Vec<H>,
}

/// One hand: a strip from `tail` behind the arbor at `o` (disc coordinates) to `len` in front of
/// it at `ang` (clockwise from XII), `width(s)` either side at `s` along it, `lift` off the face;
/// with `lume`, a fleck of it near the tip.
fn hand(p: &mut Parts, d: &Dial, o: (f32, f32), ang: f32, tail: f32, len: f32, lift: f32, width: impl Fn(f32) -> f32, lume: bool) {
    let (dir, perp) = ((ang.sin(), ang.cos()), (ang.cos(), -ang.sin()));
    let at = |s: f32, w: f32, up: f32| d.at(o.0 + dir.0 * s + perp.0 * w, o.1 + dir.1 * s + perp.1 * w, up);
    let n = 10;
    for k in 0..n {
        let (s0, s1) = (-tail + (len + tail) * k as f32 / n as f32, -tail + (len + tail) * (k + 1) as f32 / n as f32);
        let (w0, w1) = (width(s0), width(s1));
        let c = [at(s0, -w0, lift), at(s0, w0, lift), at(s1, w1, lift), at(s1, -w1, lift)];
        strip(p.gloss(STEEL), c);
    }
    if lume {
        let (s0, s1) = (len * 0.62, len * 0.8);
        let (w0, w1) = (width(s0) * 0.55, width(s1) * 0.55);
        let c = [at(s0, -w0, lift + 0.0015), at(s0, w0, lift + 0.0015), at(s1, w1, lift + 0.0015), at(s1, -w1, lift + 0.0015)];
        strip(p.lamp(LUME), c);
    }
}

/// A quad of points on the face (with their normals), facing out.
fn strip(g: &mut Geo, c: [(V3, V3); 4]) {
    let (p, n) = (c.map(|x| x.0), c.map(|x| x.1));
    let face = (p[1] - p[0]).cross(&(p[2] - p[0]));
    if face.dot(&(n[0] + n[2])) >= 0.0 {
        g.quad_n(p, [(0.0, 0.0); 4], n);
    } else {
        g.quad_n([p[3], p[2], p[1], p[0]], [(0.0, 0.0); 4], [n[3], n[2], n[1], n[0]]);
    }
}

/// The hands of a watch after `n` ticks: the hour hand with its spade, the long minute hand, the
/// small seconds over the VI.
fn hands_parts(d: &Dial, n: u64) -> Parts {
    let mut p = Parts::default();
    let (h, m, s) = d.hands(n);
    hand(&mut p, d, (0.0, 0.0), h, 0.08, 0.5, 0.005, |s| if s < 0.0 { 0.024 } else if s < 0.3 { 0.022 - 0.008 * s / 0.3 } else if s < 0.44 { 0.014 + 0.024 * (PI * (s - 0.3) / 0.14).sin() } else { 0.012 * (1.0 - (s - 0.44) / 0.06).max(0.15) }, true);
    hand(&mut p, d, (0.0, 0.0), m, 0.1, 0.74, 0.008, |s| if s < 0.0 { 0.018 } else { 0.016 - 0.012 * s / 0.74 }, true);
    let sub = crate::tex::DIAL_SUB;
    hand(&mut p, d, (0.0, sub.0), s, 0.04, sub.1 * 0.9, 0.006, |_| 0.005, false);
    p
}

/// An ant: head, thorax, gaster, nose along +z.
fn ant() -> Parts {
    let mut p = Parts::default();
    let c = p.col(0x150e0a);
    let k = 1.3;
    c.ball(v3(0.0, 0.0022 * k, 0.0048 * k), v3(0.0017, 0.0016, 0.0018) * k, 6, 4, crate::meshgen::pal_uv(0x150e0a));
    c.ball(v3(0.0, 0.0024 * k, 0.0012 * k), v3(0.0013, 0.0014, 0.0024) * k, 6, 4, crate::meshgen::pal_uv(0x150e0a));
    c.ball(v3(0.0, 0.003 * k, -0.0045 * k), v3(0.0024, 0.0023, 0.0034) * k, 6, 4, crate::meshgen::pal_uv(0x150e0a));
    p
}

/// Where ant `k` is on its watch at `t`, as a point of the disc: each goes round its own lopsided
/// loop over the flat of the stump (the side of the face away from where it hangs), some one
/// way, some the other.
fn ant_at(d: &Dial, k: usize, t: f32) -> (f32, f32) {
    let h = crate::math::hash(k as i32, 7, 984);
    let dir = if h % 2 == 0 { 1.0 } else { -1.0 };
    let th = (h % 628) as f32 / 100.0 + dir * t * (0.22 + 0.1 * ((h >> 10) % 100) as f32 / 100.0);
    // in the face's own turn (b' across the stump's edge: the flat is b' < 0)
    let (a1, b1) = (0.3 * th.cos() + 0.05 * (3.1 * th + k as f32).sin(), -0.42 + 0.2 * th.sin() + 0.04 * (2.3 * th).sin());
    let (s, c) = d.turn.sin_cos();
    (a1 * c + b1 * s, -a1 * s + b1 * c)
}

/// The clocks' posing (`render::POSING`).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Street, |r, cx| r.clocks.sync(cx.scene, &r.mats, cx.sim))];

impl ClocksGfx {
    fn clear(&mut self, scene: &mut Scene) {
        for h in self.hands.drain(..).chain(self.ants.drain(..)) {
            scene.remove(h);
        }
        self.tick = None;
    }

    pub(super) fn sync(&mut self, scene: &mut Scene, mats: &Mats, sim: &Sim) {
        let Some(l) = layout() else { return };
        let cam = sim.shot().pos;
        if (l.c[0] - cam.x).hypot(l.c[1] - cam.z) > NEAR {
            if !self.hands.is_empty() {
                self.clear(scene);
            }
            return;
        }
        let n = ticks(sim.time);
        if self.tick != Some(n) {
            for h in self.hands.drain(..) {
                scene.remove(h);
            }
            for d in &l.dials {
                self.hands.push(parts_node(scene, mats, hands_parts(d, n), false));
            }
            self.tick = Some(n);
        }
        let Some(stump) = l.dials.iter().find(|d| matches!(d.support, Support::Stump { .. })) else { return };
        if self.ants.is_empty() {
            for _ in 0..ANTS {
                self.ants.push(parts_node(scene, mats, ant(), false));
            }
        }
        for (k, h) in self.ants.iter().enumerate() {
            let (a, b) = ant_at(stump, k, sim.time);
            let (a2, b2) = ant_at(stump, k, sim.time + 0.1);
            let (p, _) = stump.at(a, b, 0.0015);
            let (q, _) = stump.at(a2, b2, 0.0015);
            set(scene, *h, p, rot_y((q.x - p.x).atan2(q.z - p.z)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ants keep to the flat of the stump's watch (never over the edge, where it hangs).
    #[test]
    fn the_ants_keep_to_the_flat() {
        let l = layout().unwrap();
        let d = l.dials.iter().find(|d| matches!(d.support, Support::Stump { .. })).unwrap();
        let Support::Stump { c, .. } = d.support else { unreachable!() };
        for k in 0..ANTS {
            for i in 0..200 {
                let (a, b) = ant_at(d, k, i as f32 * 0.37);
                assert!(a * a + b * b < 0.95, "ant {k} off the face");
                let (p, n) = d.at(a, b, 0.0);
                assert!((p.y - c.y).abs() < 0.03 && n.y > 0.95, "ant {k} over the edge at {a:.2},{b:.2}");
            }
        }
    }
}
