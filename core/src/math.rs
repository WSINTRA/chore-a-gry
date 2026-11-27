//! Small pure helpers that everything uses: vectors, rotations, easing, angles, hashes and the
//! seeded random numbers. A leaf: it depends on nothing else in the crate. Where two modules
//! had a helper of the same name doing different things, both are kept here under names of
//! their own (`wrap_angle` / `wrap_angle_euclid`, `hash` / `hash_n` / `hash_xz`, `mix` / `mix3`).
use nalgebra::{UnitQuaternion, Vector3};
use std::f32::consts::{PI, TAU};

pub type V3 = Vector3<f32>;

pub fn v3(x: f32, y: f32, z: f32) -> V3 {
    Vector3::new(x, y, z)
}

pub fn rot_y(a: f32) -> UnitQuaternion<f32> {
    UnitQuaternion::from_axis_angle(&Vector3::y_axis(), a)
}
pub(crate) fn rot_x(a: f32) -> UnitQuaternion<f32> {
    UnitQuaternion::from_axis_angle(&Vector3::x_axis(), a)
}
pub(crate) fn rot_z(a: f32) -> UnitQuaternion<f32> {
    UnitQuaternion::from_axis_angle(&Vector3::z_axis(), a)
}

/// Smoothstep of `x` from `a` (0) to `b` (1).
pub fn smooth(x: f32, a: f32, b: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smoothstep of `x` over 0..1.
pub fn smooth01(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A vector `t` of the way from `a` to `b`.
pub fn mix(a: V3, b: V3, t: f32) -> V3 {
    a + (b - a) * t
}

/// A colour (or any three numbers) `t` of the way from `a` to `b`.
pub fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// An angle brought into -PI..PI by whole turns.
pub fn wrap_angle(mut a: f32) -> f32 {
    while a > PI {
        a -= TAU;
    }
    while a < -PI {
        a += TAU;
    }
    a
}

/// An angle brought into -PI..PI with `rem_euclid` (not always bit for bit `wrap_angle`).
pub fn wrap_angle_euclid(a: f32) -> f32 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

/// From angle `a` `t` of the way to `b`, the short way round.
pub fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    a + wrap_angle(b - a) * t.clamp(0.0, 1.0)
}

/// A hash of two integers and a salt.
pub fn hash(a: i32, b: i32, salt: u32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x85eb_ca6b) ^ (b as u32).wrapping_mul(0xc2b2_ae35) ^ salt.wrapping_mul(0x27d4_eb2f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

/// A number in 0..1 from one integer, the same every time.
pub fn hash_n(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9e37_79b9) ^ 0x85eb_ca6b;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297a_2d39);
    x ^= x >> 15;
    (x >> 8) as f32 / 16_777_216.0
}

/// A number in 0..1 from a place (to a sixteenth of a metre) and a salt, the same every time.
pub fn hash_xz(x: f32, z: f32, salt: u32) -> f32 {
    let mut h = ((x * 16.0).round() as i32 as u32).wrapping_mul(0x9e37_79b1) ^ ((z * 16.0).round() as i32 as u32).wrapping_mul(0x85eb_ca6b) ^ salt.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

/// Seeded random numbers (mulberry32): the same seed gives the same numbers every time.
pub struct Rng(pub u32);
impl Rng {
    /// A stream of its own, from a seed and a name (`sim::Rngs`): another name, other numbers.
    pub fn named(seed: u32, name: &str) -> Rng {
        let n = name.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
        Rng(hash(seed as i32, n as i32, 0x5eed) | 1)
    }

    /// One entity's dice at one moment: the same seed, id, frame and salt give the same draws,
    /// whatever else was drawn before them.
    pub fn keyed(seed: u32, id: u32, frame: u32, salt: u32) -> Rng {
        Rng(hash(hash(seed as i32, id as i32, salt) as i32, frame as i32, 0x6b3a) | 1)
    }

    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(1 | t);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        (((t ^ (t >> 14)) >> 8) as f32) / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + self.f() * (b - a)
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn idx(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.saturating_sub(1))
    }
    pub fn sign(&mut self) -> f32 {
        if self.f() < 0.5 {
            -1.0
        } else {
            1.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Angles come back into -PI..PI the same both ways, and a turn between two goes the short
    /// way round; smoothstep runs from 0 to 1 and never back.
    #[test]
    fn angles_wrap_and_turn_the_short_way() {
        for k in -400..400 {
            let a = k as f32 * 0.137;
            let (w, e) = (wrap_angle(a), wrap_angle_euclid(a));
            assert!((-PI..=PI).contains(&w) && (-PI..=PI).contains(&e), "{a}: {w} {e}");
            assert!(((w - a) / TAU - ((w - a) / TAU).round()).abs() < 1e-4, "{a} wrapped to {w}, not a whole turn away");
            assert!((w - e).abs() < 1e-3 || (w.abs() - PI).abs() < 1e-3, "{a}: {w} against {e}");
        }
        assert!((lerp_angle(3.0, -3.0, 0.5) - (3.0 + (TAU - 6.0) / 2.0)).abs() < 1e-5, "went the long way");
        assert_eq!(lerp_angle(1.0, 2.0, 2.0), 2.0);
        let mut last = 0.0;
        for k in 0..=100 {
            let s = smooth(k as f32 / 10.0, 2.0, 8.0);
            assert!(s >= last && (0.0..=1.0).contains(&s));
            last = s;
        }
        assert_eq!((smooth(2.0, 2.0, 8.0), smooth(8.0, 2.0, 8.0), smooth01(0.5)), (0.0, 1.0, 0.5));
        assert_eq!(mix3([0.0, 1.0, 2.0], [2.0, 1.0, 0.0], 0.25), [0.5, 1.0, 1.5]);
        assert_eq!(mix(v3(0.0, 0.0, 0.0), v3(4.0, 8.0, -4.0), 0.5), v3(2.0, 4.0, -2.0));
        assert!((rot_y(PI / 2.0) * v3(1.0, 0.0, 0.0) - v3(0.0, 0.0, -1.0)).norm() < 1e-6);
        assert!((rot_x(PI / 2.0) * v3(0.0, 1.0, 0.0) - v3(0.0, 0.0, 1.0)).norm() < 1e-6);
        assert!((rot_z(PI / 2.0) * v3(1.0, 0.0, 0.0) - v3(0.0, 1.0, 0.0)).norm() < 1e-6);
    }

    /// The hashes and the dice: the same every time from the same input, spread evenly over
    /// their range, and different for different inputs; named and keyed streams their own.
    #[test]
    fn hashes_and_dice_are_repeatable_and_even() {
        assert_eq!(hash(3, -7, 11), hash(3, -7, 11));
        assert_ne!(hash(3, -7, 11), hash(-7, 3, 11));
        assert_ne!(hash(3, -7, 11), hash(3, -7, 12));
        let mut bins = [0u32; 10];
        for k in 0..20000u32 {
            let (a, b) = (hash_n(k), hash_xz(k as f32 * 0.37, -(k as f32) * 0.11, 5));
            assert!((0.0..1.0).contains(&a) && (0.0..=1.0).contains(&b));
            bins[(a * 10.0) as usize] += 1;
        }
        assert!(bins.iter().all(|n| (1700..2300).contains(n)), "hash_n is lumpy: {:?}", bins);
        assert_eq!(hash_xz(1.0, 2.0, 3), hash_xz(1.01, 2.01, 3), "a sixteenth of a metre apart");
        let mut r = Rng(99);
        let draws: Vec<f32> = (0..20000).map(|_| r.f()).collect();
        assert!(draws.iter().all(|x| (0.0..1.0).contains(x)));
        let mean = draws.iter().sum::<f32>() / draws.len() as f32;
        assert!((mean - 0.5).abs() < 0.01, "mean {mean}");
        assert_eq!(Rng(99).f(), draws[0]);
        let mut r = Rng(5);
        let idx: Vec<usize> = (0..3000).map(|_| r.idx(3)).collect();
        assert!((0..3).all(|i| idx.iter().filter(|x| **x == i).count() > 850));
        assert_eq!(Rng(5).idx(0), 0);
        let signs = (0..1000).map(|_| r.sign()).sum::<f32>();
        assert!(signs.abs() < 120.0 && (0..1000).all(|_| (2.0..3.0).contains(&r.range(2.0, 3.0))));
        assert!((0..1000).filter(|_| r.chance(0.25)).count().abs_diff(250) < 50);
        assert_eq!(Rng::named(1, "traffic").f(), Rng::named(1, "traffic").f());
        assert_ne!(Rng::named(1, "traffic").f(), Rng::named(1, "police").f());
        assert_ne!(Rng::keyed(1, 2, 3, 4).f(), Rng::keyed(1, 2, 4, 4).f());
        assert_eq!(Rng::keyed(1, 2, 3, 4).f(), Rng::keyed(1, 2, 3, 4).f());
    }
}
