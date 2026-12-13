//! The stinger across the road (`stinger.rs`): a chain of scissor links on a carrier, each with
//! its hollow spikes stood up and a yellow tab to catch the eye, out from the kerb as far as it
//! is thrown, and the cord from its near end up to the officer's hand on the verge. Made again
//! when it goes further out or comes in (every `STEP` metres of it), dropped when it is taken up.
use super::*;
use crate::meshgen::pal_uv;
use crate::stinger::{Laid, Stage};

/// How long one link of it is, metres.
const LINK: f32 = 0.5;
/// It is made again each time this much more or less of it is out, metres.
const STEP: f32 = 0.25;
/// The carrier, the links and spikes, the tabs, the cord.
const CARRIER: u32 = 0x2b2d30;
const STEEL: u32 = 0x8a8e94;
const TAB: u32 = 0xe0b81c;
const CORD: u32 = 0x141414;

/// The panda's beacons' glare (`flare`): blue, each the side of its roof that is lit, grown with
/// the distance from the camera to stay `FLARE_PX`-ish pixels across (a car's own roof lights
/// are a pixel at 100 m in daylight), shown out past `FLARE_NEAR` metres, and flashing at
/// `FLARE_HZ`.
const BLUE: u32 = 0x2a6bff;
const FLARE_GROW: f32 = 0.007;
const FLARE_NEAR: f32 = 25.0;
const FLARE_HZ: f32 = 3.0;

#[derive(Default)]
pub(crate) struct StingerGfx {
    node: Option<H>,
    /// The two beacons' glare over the panda's roof, and the time they flash by.
    flare: Option<[H; 2]>,
    t: f32,
    /// How much of it the node shows (metres, a whole number of `STEP`s), and where it lies.
    shown: Option<(i32, [i32; 2])>,
}

/// The stinger's posing (`render::POSING`).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Street, |r, cx| {
    let laid = crate::stinger::of(cx.sim).laid.clone();
    r.stinger.sync(cx.scene, &r.mats, laid.as_ref());
    let panda = laid.as_ref().and_then(|l| l.panda).and_then(|m| cx.sim.car(m.id())).filter(|c| c.blues && !c.wreck).map(|c| (c.x, c.z, c.h));
    r.stinger.flare(cx.scene, cx.sim.shot().pos, panda);
})];

/// The strip `out` metres of it across, in its own frame: from its near end at the origin
/// along +x, the road's way along z, the ground at y 0; and the cord up to the hand of an
/// officer stood `verge` back from it.
fn strip(out: f32, verge: f32, folded: bool) -> Parts {
    let mut p = Parts::default();
    let g = &mut p.solid;
    let bx = |g: &mut Geo, col: u32, c: (f32, f32, f32), s: (f32, f32, f32)| {
        g.uv_fix = Some(pal_uv(col));
        g.cuboid(v3(c.0, c.1, c.2), v3(s.0, s.1, s.2));
    };
    if folded {
        // stood folded at his feet: a short bundle of links
        bx(g, CARRIER, (-0.15, 0.12, 0.0), (0.3, 0.24, 0.6));
        bx(g, TAB, (-0.15, 0.245, 0.0), (0.26, 0.012, 0.5));
        return p;
    }
    let n = (out / LINK).ceil().max(1.0) as usize;
    for k in 0..n {
        let u = k as f32 * LINK;
        let len = (out - u).min(LINK);
        if len <= 0.02 {
            break;
        }
        // the carrier along the middle: wide and black on the grey road, to be seen by from
        // far enough back to swerve (a real one is that wide, its links opened out)
        bx(g, CARRIER, (u + len * 0.5, 0.02, 0.0), (len, 0.04, 0.3));
        // the scissor bars, crossed over it
        for sx in [-1.0f32, 1.0] {
            let a = sx * (0.28f32).atan2(len.max(0.1));
            let l = (len * len + 0.28 * 0.28).sqrt();
            g.uv_fix = Some(pal_uv(STEEL));
            g.cuboid_m(&(Matrix4::new_translation(&v3(u + len * 0.5, 0.03, 0.0)) * rot_y(a).to_homogeneous()), v3(l, 0.02, 0.022), (1.0, 1.0, 1.0));
        }
        // the spikes stood up along both bars
        for t in [0.18f32, 0.5, 0.82].iter() {
            let x = u + len * t;
            if x > out {
                continue;
            }
            for sz in [-1.0f32, 1.0] {
                let z = sz * 0.14 * (1.0 - 2.0 * t).abs();
                bx(g, STEEL, (x, 0.09, z), (0.016, 0.1, 0.016));
            }
        }
        // a yellow tab right across each link, to be seen by: yellow and black down the road
        bx(g, TAB, (u + len.min(LINK) * 0.25, 0.045, 0.0), (len.min(LINK) * 0.45, 0.012, 0.34));
    }
    // the cord: from its near end to his hand
    let (hx, hy) = (-verge + 0.3, 0.95);
    let l = (hx * hx + hy * hy).sqrt();
    g.uv_fix = Some(pal_uv(CORD));
    g.cuboid_m(&(Matrix4::new_translation(&v3(hx * 0.5, hy * 0.5, 0.0)) * rot_z(hy.atan2(hx)).to_homogeneous()), v3(l, 0.012, 0.012), (1.0, 1.0, 1.0));
    p
}

impl StingerGfx {
    /// The glare of the panda's beacons (`BLUE`), flashing side to side, if it is there.
    fn flare(&mut self, scene: &mut Scene, cam: V3, panda: Option<(f32, f32, f32)>) {
        let Some((x, z, h)) = panda else {
            if let Some(f) = self.flare.take() {
                for n in f {
                    scene.remove(n);
                }
            }
            return;
        };
        let f = *self.flare.get_or_insert_with(|| {
            [0, 1].map(|_| {
                let mut g = Geo::default();
                g.uv_fix = Some(pal_uv(BLUE));
                g.cuboid(v3(0.0, 0.0, 0.0), v3(1.0, 0.6, 1.0));
                mesh_node(scene, vec![(g.build(), Mat::Glow)], false)
            })
        });
        self.t += 1.0 / 60.0;
        let y = footing::at(x, z, Asker::Wheel, Hint::NONE).y + 1.62;
        let d = (cam - v3(x, y, z)).norm();
        let size = (d * FLARE_GROW).max(0.12);
        let lit = (self.t * FLARE_HZ * 2.0) as i32 % 2;
        let right = v3(h.cos(), 0.0, -h.sin());
        for (k, n) in f.into_iter().enumerate() {
            let side = if k == 0 { -0.45 } else { 0.45 };
            scene.node(n).set_position(v3(x, y, z) + right * side).set_scale(v3(size, size, size)).set_visibility(d > FLARE_NEAR && k as i32 == lit);
        }
    }

    fn sync(&mut self, scene: &mut Scene, mats: &Mats, laid: Option<&Laid>) {
        let Some(l) = laid else {
            if let Some(h) = self.node.take() {
                scene.remove(h);
            }
            self.shown = None;
            return;
        };
        let out = l.len * l.out;
        let folded = l.stage == Stage::Up || out < 0.05;
        let key = (if folded { -1 } else { (out / STEP).round() as i32 }, [(l.from[0] * 10.0) as i32, (l.from[1] * 10.0) as i32]);
        if self.shown == Some(key) {
            return;
        }
        if let Some(h) = self.node.take() {
            scene.remove(h);
        }
        let shown = if folded { 0.0 } else { key.0 as f32 * STEP };
        let h = mesh_node(scene, parts_surfaces(mats, strip(shown.min(out.max(0.3)), 1.1, folded)), true);
        let across = v3(l.across[0], 0.0, l.across[1]);
        let q = UnitQuaternion::rotation_between(&Vector3::x(), &across).unwrap_or_else(|| rot_y(PI));
        // (on the road where it lies, a hair over it: the near end's height, tipped to the far
        // end's with the camber)
        let tip = ((l.y[1] - l.y[0]) / l.len.max(0.1)).atan();
        scene.node(h).set_position(v3(l.from[0], l.y[0] + 0.005, l.from[1])).set_rotation(q * rot_z(tip));
        self.node = Some(h);
        self.shown = Some(key);
    }
}
