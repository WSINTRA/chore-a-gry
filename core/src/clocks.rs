//! The soft clocks: a secret, not on the map. In a clearing deep in the pines on Skelby Moor,
//! south of Raven Gill Lane (`place clocks "The Soft Hour"`, map/data/network.txt), an old oak
//! long dead stands bare among the plantation, and pocket watches the size of dinner plates hang
//! over its branches gone soft as wet cloth: three over its limbs, one slumped over the edge of a
//! stump at its foot (with ants on it), one over a fallen limb on the ground. Their hands turn,
//! some of them backwards, on a tick that limps; the ticking is heard within `HEAR` metres, and
//! the rest of the world goes quiet as he comes in (`hush`). A deer track leaves the lane for it.
//! The first time he comes up to the tree: "TIME'S GONE SOFT" (`Sim::finds`, saved).
//!
//! This file is how the clocks move: the limping tick and the time on each dial
//! (`ticks`, `Dial::hands`), and the feature (`Clocks`: the ticking, the hush, the toast, the
//! `clocks` command). Where everything stands (`layout`) and how a dial lies draped over what
//! holds it (`Dial::at`) are `town/softclocks.rs`, from which the tile builds them
//! (`town/clocks.rs`); the hands and the ants are posed by `render/clocks.rs`.
use crate::feature::{Cx, Feature};
use crate::math::{smooth01, v3, V3};
use crate::roads;
use crate::sim::{Fx, Kept, Known, Sim};

/// Where the clocks stand and how they lie (`town::softclocks`).
pub(crate) use crate::town::softclocks::{keeps_clear, layout, Dial, Support, CLEAR};
/// The ticking is heard within this many metres of the snag.
pub(crate) const HEAR: f32 = 8.0;
/// Within this the world's other sounds fall away.
const HUSH: f32 = 30.0;
/// The first time he comes this near the snag, the toast.
const FIND: f32 = 7.0;
/// `Sim::finds`: the clocks found.
pub(crate) const FOUND_CLOCKS: u32 = 1;
/// The secrets he has found in a save (`app::systems::KEPT`): `fd=`, only once he has found
/// one (a game without is saved as it always was).
pub(crate) const KEPT: Kept = Kept { key: "fd", save: |s| (s.finds != 0).then(|| s.finds.to_string()), load: |s, v| s.finds = v.parse().unwrap_or(0) };

/// The limping tick: the seconds between one tick and the next, round and round (a clock that
/// has gone soft keeps poor time).
const LIMP: [f32; 7] = [1.0, 1.0, 0.93, 1.13, 1.0, 0.96, 1.27];

/// How many ticks there have been by `t` seconds of the game's running time.
pub(crate) fn ticks(t: f32) -> u64 {
    let cycle: f32 = LIMP.iter().sum();
    let t = t.max(0.0);
    let n = (t / cycle).floor();
    let mut r = t - n * cycle;
    let mut k = 0u64;
    for d in LIMP {
        if r < d {
            break;
        }
        r -= d;
        k += 1;
    }
    n as u64 * LIMP.len() as u64 + k
}

/// How loud the ticking is at `d` metres from the snag, 0..1.
pub(crate) fn loudness(d: f32) -> f32 {
    (1.0 - d / HEAR).clamp(0.0, 1.0).powf(1.5)
}

/// How far the world's other sounds have gone down at `d` metres, 0..1.
pub(crate) fn hush(d: f32) -> f32 {
    smooth01(1.0 - d / HUSH)
}

/// How far the player is from the snag.
fn dist_to(s: &Sim) -> Option<f32> {
    let l = layout()?;
    Some((s.him().x - l.c[0]).hypot(s.him().z - l.c[1]))
}

/// The feature: the ticking and the hush (the page's `clocks` panel), the toast the first time,
/// the `clocks` command.
pub(crate) struct Clocks;

impl Feature for Clocks {
    fn name(&self) -> &'static str {
        "clocks"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["clocks"]
    }

    /// `clocks [dist] [side]`: stand `dist` metres (6) from the snag down the deer track, `side`
    /// metres (0) to the right, facing it. `clocks dial <0-4> [dist]`: a camera `dist` metres
    /// (1.6) out in front of that watch looking at it (`photo off` to stop), the player stood
    /// behind it.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let n = |i: usize, d: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
        let Some(l) = layout() else { return };
        if args.first() == Some(&"dial") {
            let Some(d) = l.dials.get(n(1, 0.0) as usize) else { return };
            // from down the track, at the middle of what of it faces that way
            let out = v3(l.face[0], 0.0, l.face[1]);
            let (mid, _) = d.at(0.0, 0.0, 0.0);
            let near: Vec<V3> = (0..81)
                .map(|k| ((k % 9) as f32 / 4.0 - 1.0, (k / 9) as f32 / 4.0 - 1.0))
                .filter(|(a, b)| a * a + b * b <= 1.0)
                .map(|(a, b)| d.at(a, b, 0.0).0)
                .filter(|p| (p - mid).dot(&out) > -0.02)
                .collect();
            let c = near.iter().fold(V3::zeros(), |a, p| a + p) / near.len().max(1) as f32;
            let cam = c + out * n(2, 1.6) + v3(0.0, 0.25, 0.0);
            let back = cam + out * 1.5;
            cx.sim.stand(back.x, back.z, (c.x - back.x).atan2(c.z - back.z));
            let gy = |p: V3| crate::world::ground_y(p.x, p.z);
            cx.camera = Some(([cam.x, cam.y - gy(cam), cam.z], [c.x, c.y - gy(c), c.z]));
            return;
        }
        {
            let (d, side) = (n(0, 6.0), n(1, 0.0));
            let (x, z) = (l.c[0] + l.face[0] * d + l.face[1] * side, l.c[1] + l.face[1] * d - l.face[0] * side);
            cx.sim.stand(x, z, (l.c[0] - x).atan2(l.c[1] - z));
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["clocks_d", "clocks_vol", "clocks_tick", "clocks_found"]
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        let d = dist_to(sim).unwrap_or(-1.0);
        let v = if d >= 0.0 { loudness(d) } else { 0.0 };
        format!(",\"clocks_d\":{d:.1},\"clocks_vol\":{v:.3},\"clocks_tick\":{},\"clocks_found\":{}", ticks(sim.time), sim.finds & FOUND_CLOCKS != 0)
    }

    fn after_story(&mut self, cx: &mut Cx) {
        let s = &mut *cx.sim;
        if s.finds & FOUND_CLOCKS == 0 && dist_to(s).is_some_and(|d| d < FIND) {
            s.finds |= FOUND_CLOCKS;
            s.show(Fx::Sound { name: "discover", vol: 0.6 });
            s.show(Fx::Toast("TIME'S GONE SOFT".into()));
            // (saved with the rest of his progress)
            s.progress.stale();
        }
    }

    fn frame(&mut self, cx: &mut Cx) {
        let Some(l) = layout() else { return };
        let s = &*cx.sim;
        let d = (s.him().x - l.c[0]).hypot(s.him().z - l.c[1]);
        if d > HUSH + 10.0 {
            return;
        }
        let pan = crate::busker::cam_pan(s, l.c[0], l.c[1]);
        crate::js::panel("clocks", &format!("{{\"vol\":{:.3},\"pan\":{pan:.2},\"tick\":{},\"hush\":{:.3}}}", loudness(d), ticks(s.time), hush(d)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::Director;

    /// The clearing is on the map, deep in the wood and well off every road, its trees kept out
    /// of it and off the deer track, and the track runs from the lane's verge to it.
    #[test]
    fn the_clearing_is_deep_in_the_wood_and_clear() {
        let l = layout().expect("the clocks are on the map");
        let n = roads::net();
        let road = n.nearest(l.c[0], l.c[1], 400.0).map_or(400.0, |h| h.d);
        assert!(road > 60.0, "the clearing is {road:.0} m from a road");
        assert!(keeps_clear(l.c) && keeps_clear(l.track[l.track.len() / 2]));
        // (behind the snag, away from the track, the wood stands again)
        assert!(!keeps_clear(roads::add(l.c, roads::mul(l.face, -(CLEAR + 0.5)))));
        let start = l.track[0];
        let h = n.nearest(start[0], start[1], 30.0).expect("the track starts by the lane");
        assert!(h.d > n.edges[h.edge as usize].class.corridor() && h.d < n.edges[h.edge as usize].class.corridor() + 2.0, "{:.1} m", h.d);
        assert!(roads::dist(*l.track.last().unwrap(), l.c) < CLEAR);
        // the snag, the stump and the fallen limb stand in one tile, so the clearing changes no other
        let (ci, cj) = crate::grid::cell_of(l.c[0], l.c[1]);
        for p in [l.c, [l.stump.0.x, l.stump.0.z], [l.log.0.x, l.log.0.z], [l.log.1.x, l.log.1.z]] {
            assert_eq!(crate::grid::cell_of(p[0], p[1]), (ci, cj));
        }
        // it is not on the page's map
        assert!(!crate::town::map_json().contains("The Soft Hour"));
    }

    /// Every dial hangs whole, not torn: neighbouring points of the face stay close; it hangs
    /// down off what holds it; none goes under the ground.
    #[test]
    fn the_dials_hang_soft_and_whole() {
        let l = layout().unwrap();
        assert_eq!(l.dials.len(), 5);
        for (i, d) in l.dials.iter().enumerate() {
            let (top, _) = d.at(0.0, 0.0, 0.0);
            let mut low = f32::MAX;
            for j in 0..=20 {
                for k in 0..=20 {
                    let (a, b) = (j as f32 / 10.0 - 1.0, k as f32 / 10.0 - 1.0);
                    if a * a + b * b > 1.0 {
                        continue;
                    }
                    let (p, n) = d.at(a, b, 0.0);
                    let (q, _) = d.at(a + 0.1, b, 0.0);
                    assert!((q - p).norm() < d.r * 0.35, "dial {i} torn at {a},{b}");
                    assert!(n.norm() > 0.99);
                    assert!(p.y > crate::world::ground_y(p.x, p.z) - 0.02, "dial {i} under the ground at {a},{b}");
                    low = low.min(p.y);
                }
            }
            assert!(top.y - low > d.r * 0.5, "dial {i} does not hang: {:.2}", top.y - low);
        }
    }

    /// The tick limps (no two spans in a row all the same), keeps on, and the hands go the way
    /// their rate says.
    #[test]
    fn the_tick_limps_and_the_hands_turn() {
        assert_eq!(ticks(0.0), 0);
        assert_eq!(ticks(0.99), 0);
        assert_eq!(ticks(1.0), 1);
        let cycle: f32 = LIMP.iter().sum();
        assert_eq!(ticks(cycle * 3.0 + 0.01), 21);
        assert!(LIMP.iter().any(|d| (d - 1.0).abs() > 0.05));
        let l = layout().unwrap();
        let back = l.dials.iter().find(|d| d.rate < 0.0).unwrap();
        let (_, m0, s0) = back.hands(100);
        let (_, m1, s1) = back.hands(101);
        assert!(crate::math::wrap_angle(s1 - s0) < 0.0 && crate::math::wrap_angle(m1 - m0) <= 0.0, "it runs backwards");
        assert!(loudness(0.5) > 0.8 && loudness(HEAR) == 0.0 && loudness(20.0) == 0.0);
        assert!(hush(0.0) > 0.99 && hush(HUSH) == 0.0);
    }

    /// The first time he comes up to the tree he is told, once; it is saved.
    #[test]
    fn found_once_and_saved() {
        let l = layout().unwrap();
        let mut s = Sim::new(5);
        let mut f = Clocks;
        let mut story = Director::new("");
        let mut hour = 12.0;
        s.stand(l.c[0] + l.face[0] * 20.0, l.c[1] + l.face[1] * 20.0, 0.0);
        let mut run = |s: &mut Sim, f: &mut Clocks| {
            let mut cx = Cx::new(s, &mut story, &mut hour);
            f.after_story(&mut cx);
        };
        run(&mut s, &mut f);
        assert_eq!(s.finds, 0);
        s.stand(l.c[0] + l.face[0] * 4.0, l.c[1] + l.face[1] * 4.0, 0.0);
        s.take_shown();
        run(&mut s, &mut f);
        assert_eq!(s.finds, FOUND_CLOCKS);
        assert!(s.shown().iter().any(|x| matches!(x, Fx::Toast(t) if t == "TIME'S GONE SOFT")));
        s.take_shown();
        run(&mut s, &mut f);
        assert!(!s.shown().iter().any(|x| matches!(x, Fx::Toast(_))), "only the once");
        let mut t = Sim::new(5);
        t.extra_load(&s.extra_save());
        assert_eq!(t.finds, FOUND_CLOCKS);
        // (a game that never found them saves as it did)
        assert!(!Sim::new(5).extra_save().contains("fd="));
    }
}
