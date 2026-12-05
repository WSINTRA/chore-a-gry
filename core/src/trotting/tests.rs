//! The match's trot in the whole simulation: his trap driven by the reins along the way to the
//! moor (`ride_on::ways`), steered as a player steers it, with Shift held flat out or feathered.
use super::*;
use crate::roads::{self, dist, sub, P};
use crate::sim::{CarKind, Driver, Input, Known, Sim};

/// What a drive in the match's trot came to.
#[derive(Debug, Default)]
pub(super) struct Run {
    /// Seconds to the first break (none: the whole run).
    pub(super) broke: Option<f32>,
    /// The mean speed from `from` seconds on, km/h.
    pub(super) kmh: f32,
    pub(super) secs: f32,
    /// The legs held to a trot every step he was not broken, past the road trot.
    pub(super) trotted: bool,
}

/// Drives his trap along `pts` for `secs`, in the match's trot, Shift as `push` says (asked
/// with his cob's stride), eased off into a sharp bend as anyone would.
pub(super) fn ride(pts: &[P], secs: f32, from: f32, push: impl Fn(&Stride) -> bool) -> Run {
    let mut s = Sim::new(11);
    let p0 = pts[0];
    let aim = sub(pts[2], p0);
    (s.rig().him.x, s.rig().him.z) = (p0[0], p0[1]);
    s.make_town_at(p0[0], p0[1]);
    s.rig().vehicles.clear();
    s.rig().people.clear();
    s.spawn_t = 1.0e9;
    s.dispatch_t = 1.0e9;
    let id = s.spawn_car(CarKind::Trap, p0[0], p0[1], aim[0].atan2(aim[1]), 0);
    s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().driver = Driver::Player;
    s.rig().him.car = Some(id);
    mine(&mut s).practice = true;
    let cum = roads::cumlen(pts);
    let (mut k, mut t, mut sum, mut n) = (0usize, 0.0f32, 0.0f32, 0u32);
    let mut run = Run { trotted: true, ..Default::default() };
    let dt = 1.0 / 60.0;
    let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    while t < secs {
        let Some(c) = s.cars().iter().find(|c| c.id == id) else { break };
        let (x, z, h, v) = (c.x, c.z, c.h, c.fwd());
        if v > 6.5 && !of(&s).stride.broken && !c.long_trot {
            run.trotted = false;
        }
        while k + 1 < pts.len() && dist(pts[k + 1], [x, z]) <= dist(pts[k], [x, z]) {
            k += 1;
        }
        if k + 3 >= pts.len() {
            break;
        }
        let ahead = |m: f32| {
            let mut j = k;
            while j + 1 < pts.len() && cum[j] - cum[k] < m {
                j += 1;
            }
            pts[j]
        };
        let to = sub(ahead(4.0 + v.abs() * 0.6), [x, z]);
        let err = wrap(to[0].atan2(to[1]) - h);
        let far = sub(ahead(24.0), ahead(12.0));
        let bend = wrap(far[0].atan2(far[1]) - h).abs();
        let st = of(&s).stride;
        let broken = st.broken;
        if broken && run.broke.is_none() {
            run.broke = Some(t);
        }
        let inp = Input { fwd: 1.0, strafe: -(err * 2.2).clamp(-1.0, 1.0), sprint: !broken && push(&st) && bend < 0.6, jump: broken, ..Default::default() };
        s.step(&inp, dt);
        t += dt;
        if t > from {
            sum += v * 3.6;
            n += 1;
        }
    }
    run.secs = t;
    run.kmh = sum / n.max(1) as f32;
    run
}

/// The road from The Green to the gate below the mast.
fn the_way() -> Vec<P> {
    crate::ride_on::line(&crate::ride_on::ways().0)
}

/// Held flat out, a cob in the middle of the scale breaks in 8–15 s; feathered (Shift let go on
/// the tell, taken again once he has eased), a driver holds 26–30 km/h for a minute without a
/// break; and the legs keep to a trot past 20 km/h all the while.
#[test]
fn the_long_trot_breaks_held_and_holds_feathered() {
    let pts = the_way();
    let flat = ride(&pts, 40.0, 0.0, |_| true);
    println!("flat out: broke at {:?} s", flat.broke);
    let at = flat.broke.expect("held flat out he never broke");
    assert!((8.0..=15.0).contains(&at), "held flat out he broke at {at:.1} s");
    let on = std::cell::Cell::new(true);
    let feathered = ride(&pts, 75.0, 15.0, |st| {
        if st.telling() {
            on.set(false);
        } else if st.strain < gait::TELL - 0.15 {
            on.set(true);
        }
        on.get()
    });
    println!("feathered: {:.1} km/h over {:.0} s, broke {:?}", feathered.kmh, feathered.secs - 15.0, feathered.broke);
    assert!(feathered.broke.is_none(), "feathered, he broke at {:?}", feathered.broke);
    assert!(feathered.secs >= 74.0, "the way ran out at {:.0} s", feathered.secs);
    assert!((26.0..=30.0).contains(&feathered.kmh), "feathered: {:.1} km/h", feathered.kmh);
    assert!(flat.trotted && feathered.trotted, "the legs went into a canter unbroken");
}
