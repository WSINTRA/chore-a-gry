//! Fire, smoke, sparks and the rest of what is thrown into the air: simulated here, the same on
//! both clients, and handed over as sprites (`gfx::Scene::sprites`) for a client that draws them
//! (WebGPU: `webgpu/src/fire.rs`, `fire.wesl`), or as plain spinning nodes for one that does not
//! (WebGL, the fallback).
//!
//! A burning car is not a stream of events from the simulation but a state (`Car::burn`,
//! `Car::wreck_t`, `Car::hp`) that this file reads every frame and turns into fires at the places
//! a car burns: the engine bay first, then the cabin (out of the broken windows), the boot, the
//! fuel run out under it and the four tyres, each with its own rise and fall
//! (`car_fires`). Each fire is drawn as a few standing sheets of flame that the client animates,
//! with tongues of flame breaking off, embers, and smoke: thick, oily black where it leaves the
//! fire and greying as it thins, rising hot and slowing as it cools, carried off by the wind the
//! higher it gets, so the column leans and bends. Far fires make fewer, larger puffs. After the
//! flames the wreck smoulders with a thin grey thread for a while, then the simulation clears it.
//!
//! Each fire also lights its surroundings (`LightKind::Fire` in `Scene::lights`, flickering), and
//! its light falls on the smoke above it (`Sprite::glow`), so a column glows orange at its foot
//! after dark. An explosion is a flash, a ball of fire, a burst of sparks, embers and debris, a
//! ring of dust along the ground and a heave of black smoke, and leaves soot on the ground.
//!
//! Costs: a car well alight is about 40 flame sprites, 150-250 puffs and 30 embers near the
//! camera (fewer, larger puffs beyond `Tune::lod`); the whole list is capped at `Tune::max`.
use crate::gfx::{Light, LightKind, Mat, Scene, Sprite, SpriteKind, H};
use crate::math::{hash_n, smooth};
use crate::meshgen::Geo;
use crate::math::{V3, v3};
use crate::sim::{Car, Fx};
#[cfg(test)]
use crate::sim::CarKind;
use crate::world::ground_y;
use nalgebra::{Matrix4, UnitQuaternion, Vector3};
use std::collections::HashMap;

/// Seconds a car burns before it goes up (the simulation's fuse, `Sim::hurt_car`).
pub const FUSE: f32 = 3.2;
/// Seconds after the explosion that a wreck is still in flames ...
pub(crate) const WRECK_FLAMES: f32 = 55.0;
/// ... and gives off thin smoke ...
pub(crate) const WRECK_SMOULDER: f32 = 140.0;
/// ... and when the simulation takes it away (`Sim::car_physics`).
pub const WRECK_GONE: f32 = 170.0;
/// Where the `burn` command puts a wreck it makes: long burnt out, a last thread of smoke.
pub const COLD_WRECK: f32 = 115.0;

/// The way the wind blows (x, z), the same as the WebGPU client's trees (`surfaces.rs`): off the sea.
pub const WIND_DIR: [f32; 2] = [-0.83, 0.56];

/// The numbers that decide how it looks, changed while the game runs with `gfx fx_<name> <value>`.
#[derive(Clone, Debug)]
pub struct Tune {
    /// how many puffs of smoke a fire gives off (1 = as chosen)
    pub(crate) smoke: f32,
    /// how long a puff lives, and how big it grows (multiples)
    pub(crate) smoke_life: f32,
    pub(crate) smoke_size: f32,
    /// how tall and wide the flames stand (multiple)
    pub(crate) flame: f32,
    /// how many embers fly (multiple)
    pub(crate) embers: f32,
    /// wind, metres a second well above the ground (less near it)
    pub(crate) wind: f32,
    /// out to this distance from the camera a fire is at full detail; beyond, fewer larger puffs
    pub(crate) lod: f32,
    /// at most this many sprites at once
    pub(crate) max: f32,
    /// how strongly a fire lights its surroundings (multiple of `power`)
    pub(crate) light: f32,
}

impl Default for Tune {
    fn default() -> Self {
        Tune { smoke: 1.0, smoke_life: 1.0, smoke_size: 1.0, flame: 1.0, embers: 1.0, wind: 2.6, lod: 45.0, max: 3000.0, light: 1.0 }
    }
}

impl Tune {
    /// Sets `fx_<name>`; false when the name is not one of these.
    pub fn set(&mut self, name: &str, v: f32) -> bool {
        let Some(n) = name.strip_prefix("fx_") else { return false };
        let f = match n {
            "smoke" => &mut self.smoke,
            "smoke_life" => &mut self.smoke_life,
            "smoke_size" => &mut self.smoke_size,
            "flame" => &mut self.flame,
            "embers" => &mut self.embers,
            "wind" => &mut self.wind,
            "lod" => &mut self.lod,
            "max" => &mut self.max,
            "light" => &mut self.light,
            _ => return false,
        };
        *f = v;
        true
    }
}

/// One particle.
#[derive(Clone)]
struct P {
    kind: SpriteKind,
    p: V3,
    v: V3,
    age: f32,
    life: f32,
    s0: f32,
    s1: f32,
    rot: f32,
    spin: f32,
    seed: f32,
    /// colour (or strength) at birth and at death
    c0: [f32; 4],
    c1: [f32; 4],
    /// rising speed when hot (m/s), and how quickly it cools (s)
    rise: f32,
    cool: f32,
    /// how quickly it takes up the speed of the air round it (per second); 0 = ballistic
    drag: f32,
    grav: f32,
    /// a flame tongue's or spark's length against its width
    stretch: f32,
    /// the ground under where it was born
    gy: f32,
}

/// One place a car is burning this frame.
#[derive(Clone, Copy)]
struct Fire {
    at: V3,
    /// spread of the burning area (m)
    spread: f32,
    /// flame height at full strength (m)
    h: f32,
    /// 0..1
    i: f32,
    /// puffs of smoke a second at full strength, and how black (0 white steam .. 1 oily black)
    smoke: f32,
    dark: f32,
    /// which of the car's fires, for the seeds
    slot: u32,
}

/// What is kept per burning car between frames: the fractions of a puff, tongue or ember owed.
#[derive(Default)]
struct Burning {
    owed: [[f32; 3]; 10],
    seen: bool,
}

/// Soot left on the ground by an explosion away from a car.
struct Scar {
    p: V3,
    size: f32,
    age: f32,
    rot: f32,
}

/// The plain nodes standing in for sprites on a client that cannot draw them.
struct Diamonds {
    /// per group: the nodes, and how many were showing last frame
    groups: Vec<(Vec<H>, usize)>,
}

/// The stand-ins' groups: colour, lit, how many at most. Smoke has none: an opaque diamond
/// cannot thin out as a puff does, and the steam and smoke of every damaged engine in the street
/// stood over the cars as rows of white and black octahedra metres across (P33).
const GROUPS: [(u32, bool, usize); 6] = [
    (0xff7a1a, true, 90),  // 0 flame
    (0xffc83d, true, 50),  // 1 fireball
    (0xffe9a8, true, 80),  // 2 ember, spark
    (0x332a22, false, 40), // 3 debris
    (0xb01020, false, 30), // 4 blood
    (0xbfe6ff, false, 60), // 5 water
];

pub struct Effects {
    pub(crate) tune: Tune,
    parts: Vec<P>,
    burning: HashMap<u32, Burning>,
    flashes: Vec<(V3, f32, f32)>,
    scars: Vec<Scar>,
    rng: u32,
    time: f32,
    /// the client draws `Scene::sprites` itself
    native: bool,
    /// it lights the scene by the hour, so fires go into `Scene::lights`
    lights: bool,
    diamonds: Option<Diamonds>,
    fires: Vec<Fire>,
    /// light sources this frame, for the glow on the smoke: where, how strong
    glows: Vec<(V3, f32)>,
    /// camp fires kept going (`Fx::Hearth`): where, and when it last had a flame
    hearths: Vec<(V3, f32)>,
}

/// How strongly a camp fire lights the faces round it (a multiple of the fire light's `power`;
/// a car well alight is up to 1.8). Its light stands this high over the fire.
const HEARTH_LIGHT: f32 = 0.34;
const HEARTH_LIGHT_Y: f32 = 0.55;

fn lerp4(a: [f32; 4], b: [f32; 4], k: f32) -> [f32; 4] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k, a[3] + (b[3] - a[3]) * k]
}

/// Rises from 0 at `a` to 1 at `b`, holds to `c`, falls back to 0 at `d`.
fn hump(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    smooth(t, a, b) * (1.0 - smooth(t, c, d))
}


/// A flicker about 1: a few unrelated waves.
fn flicker(t: f32, s: f32) -> f32 {
    0.8 + 0.1 * (t * 11.0 + s * 7.0).sin() + 0.06 * (t * 23.7 + s * 3.0).sin() + 0.04 * (t * 41.3 + s).sin()
}

/// The fires of one car this frame, at the places a car burns, by the stage of the burn.
fn car_fires(c: &Car, out: &mut Vec<Fire>) {
    // nothing burning, smoking or steaming (most cars: the ones at the kerb above all)
    let cold = c.wreck && c.wreck_t >= WRECK_SMOULDER;
    if cold || (!c.wreck && c.burn < 0.0 && (c.hp >= 45.0 || c.is_trap())) {
        return;
    }
    let sp = c.kind.spec();
    let (hl, hw) = (sp.len * 0.5, sp.w * 0.5);
    let roof = 0.85 + sp.h;
    let (fwd, side) = (v3(c.h.sin(), 0.0, c.h.cos()), v3(c.h.cos(), 0.0, -c.h.sin()));
    let base = v3(c.x, ground_y(c.x, c.z), c.z);
    let at = |f: f32, s: f32, y: f32| base + fwd * f + side * s + v3(0.0, y, 0.0);
    let mut push = |slot: u32, at: V3, spread: f32, h: f32, i: f32, smoke: f32, dark: f32| {
        if i > 0.01 {
            out.push(Fire { at, spread, h, i: i.min(1.0), smoke, dark, slot });
        }
    };
    let engine = hl - 0.75;
    if c.wreck {
        let t = c.wreck_t;
        // the blast has opened the bonnet and spilt the fuel: everything is going at once, the
        // engine and the spilt fuel burn out first, the cabin and boot hold longest, then the tyres
        push(0, at(engine, 0.0, 0.7), hw * 0.75, 1.5, hump(t, -1.0, 0.5, 16.0, 38.0), 4.0, 1.0);
        push(1, at(-0.15, 0.0, roof - 0.45), hw * 0.85, 2.0, hump(t, -1.0, 3.0, 26.0, WRECK_FLAMES - 5.0), 5.0, 1.0);
        push(2, at(-(hl - 0.55), 0.0, 0.8), hw * 0.6, 1.3, 0.85 * hump(t, 3.0, 12.0, 28.0, WRECK_FLAMES - 8.0), 3.0, 1.0);
        push(3, at(-hl * 0.25, 0.0, 0.08), 1.25, 0.9, 0.9 * hump(t, -1.0, 0.3, 7.0, 20.0), 2.5, 1.0);
        for k in 0..4u32 {
            let (f, s) = (if k < 2 { 1.0 } else { -1.0 }, if k % 2 == 0 { 1.0 } else { -1.0 });
            let d = hash_n(c.id * 4 + k) * 6.0;
            // the tyres catch late and burn long, then glow and smoke on their own
            let i = 0.6 * hump(t, 3.0 + d, 10.0 + d, 34.0 + d, WRECK_FLAMES + 5.0 + d);
            push(4 + k, at(f * (hl - 0.85), s * (hw - 0.05), 0.32), 0.28, 0.8, i, 1.6, 1.0);
        }
        // smouldering: a thin grey thread from the shell, getting thinner
        let sm = smooth(t, WRECK_FLAMES - 15.0, WRECK_FLAMES) * (1.0 - smooth(t, WRECK_SMOULDER - 50.0, WRECK_SMOULDER));
        if sm > 0.01 {
            out.push(Fire { at: at(-0.2, 0.0, roof - 0.6), spread: hw * 0.6, h: 0.0, i: sm, smoke: 1.6, dark: 0.15, slot: 8 });
        }
    } else if c.burn >= 0.0 {
        // under the bonnet, growing; it finds its way into the cabin before it goes up
        let t = FUSE - c.burn;
        push(0, at(engine, 0.0, 0.75), hw * 0.7, 1.2, 0.35 + 0.65 * smooth(t, 0.0, FUSE), 7.0, 0.9);
        push(1, at(0.35, 0.0, roof - 0.5), hw * 0.5, 0.9, 0.45 * smooth(t, 1.4, FUSE), 1.5, 1.0);
    } else if c.hp < 45.0 && !c.is_trap() {
        // a damaged engine: steam, then dark smoke, then flames licking out of the grille
        let bad = 1.0 - (c.hp / 45.0).clamp(0.0, 1.0);
        let dark = smooth(bad, 0.35, 0.8);
        if c.hp < 10.0 {
            push(0, at(engine + 0.3, 0.0, 0.7), hw * 0.4, 0.6, 0.4 * smooth(10.0 - c.hp, 0.0, 6.0), 0.0, 1.0);
        }
        out.push(Fire { at: at(engine + 0.2, 0.0, 0.85), spread: hw * 0.5, h: 0.0, i: 0.4 + 0.6 * bad, smoke: 3.5, dark, slot: 9 });
    }
}

/// Which group of `GROUPS` stands in for a sprite on a client that cannot draw sprites, if any.
/// Every kind is decided here (the match has no catch-all): smoke, soot and shimmer are left out.
fn stand_in_group(s: &Sprite) -> Option<usize> {
    Some(match s.kind {
        SpriteKind::Flame => 0,
        SpriteKind::Fireball => 1,
        SpriteKind::Ember | SpriteKind::Spark => 2,
        SpriteKind::Debris => 3,
        SpriteKind::Drop if s.color[0] > s.color[1] * 2.0 => 4,
        SpriteKind::Drop => 5,
        SpriteKind::Smoke | SpriteKind::Scorch | SpriteKind::Heat => return None,
    })
}

impl Effects {
    pub fn new(native: bool, lights: bool) -> Self {
        Effects { tune: Tune::default(), parts: Vec::with_capacity(4096), burning: HashMap::new(), flashes: vec![], scars: vec![], rng: 0x1234_5679, time: 0.0, native, lights, diamonds: None, fires: vec![], glows: vec![], hearths: vec![] }
    }

    /// Starts the effects' random numbers again from a seed (the harness's `seed` command).
    pub fn reseed(&mut self, seed: u32) {
        self.rng = seed.wrapping_mul(0x9e37_79b9) ^ 0x1234_5679 | 1;
    }

    fn r(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / 16_777_216.0
    }
    fn rs(&mut self) -> f32 {
        self.r() * 2.0 - 1.0
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.r()
    }
    /// A random direction, more up than down when `up` > 0.
    fn dir(&mut self, up: f32) -> V3 {
        loop {
            let d = v3(self.rs(), self.rs(), self.rs());
            let n = d.norm();
            if n > 0.05 && n <= 1.0 {
                let d = d / n;
                return v3(d.x, d.y.abs() * up + d.y * (1.0 - up), d.z).normalize();
            }
        }
    }

    fn room(&self) -> bool {
        (self.parts.len() as f32) < self.tune.max
    }

    /// The wind at a height above the ground: slack near it, full higher up.
    fn wind_at(&self, h: f32) -> V3 {
        let k = self.tune.wind * (0.3 + 0.7 * smooth(h, 0.0, 10.0));
        v3(WIND_DIR[0] * k, 0.0, WIND_DIR[1] * k)
    }

    fn puff(&mut self, p: V3, v: V3, life: f32, s0: f32, s1: f32, dark: f32, opacity: f32) {
        if !self.room() {
            return;
        }
        // oily soot is near black and greys as it thins; steam is white
        let a0 = 0.03 + 0.62 * (1.0 - dark);
        let a1 = 0.2 + 0.5 * (1.0 - dark);
        let (rot, spin, seed) = (self.r() * 6.283, self.rs() * 0.35, self.r());
        let tint = |a: f32| [a, a * 0.97, a * 0.94, opacity];
        let gy = ground_y(p.x, p.z);
        let hot = dark > 0.5;
        self.parts.push(P { kind: SpriteKind::Smoke, p, v, age: 0.0, life, s0, s1, rot, spin, seed, c0: tint(a0), c1: tint(a1), rise: if hot { 3.2 } else { 1.4 }, cool: if hot { 4.5 } else { 2.5 }, drag: 0.9, grav: 0.0, stretch: 0.0, gy });
    }

    fn ember(&mut self, p: V3, v: V3, life: f32, hot: f32) {
        if !self.room() {
            return;
        }
        let (seed, size) = (self.r(), self.range(0.018, 0.04));
        let c = [1.0, 0.42 + 0.2 * hot, 0.12, 1.0];
        self.parts.push(P { kind: SpriteKind::Ember, p, v, age: 0.0, life, s0: size, s1: size * 0.6, rot: 0.0, spin: 0.0, seed, c0: c, c1: [1.0, 0.25, 0.05, 0.0], rise: 1.2, cool: 1.5, drag: 0.7, grav: 0.4, stretch: 0.0, gy: ground_y(p.x, p.z) });
    }

    fn spark(&mut self, p: V3, v: V3, life: f32, size: f32) {
        if !self.room() {
            return;
        }
        let seed = self.r();
        self.parts.push(P { kind: SpriteKind::Spark, p, v, age: 0.0, life, s0: size, s1: size * 0.5, rot: 0.0, spin: 0.0, seed, c0: [1.0, 0.85, 0.55, 1.0], c1: [1.0, 0.4, 0.1, 0.0], rise: 0.0, cool: 1.0, drag: 0.0, grav: 9.8, stretch: 0.035, gy: ground_y(p.x, p.z) });
    }

    fn drop(&mut self, p: V3, v: V3, life: f32, size: f32, c: [f32; 4], grav: f32) {
        if !self.room() {
            return;
        }
        let seed = self.r();
        let mut c1 = c;
        c1[3] = 0.0;
        self.parts.push(P { kind: SpriteKind::Drop, p, v, age: 0.0, life, s0: size, s1: size * 1.4, rot: 0.0, spin: 0.0, seed, c0: c, c1, rise: 0.0, cool: 1.0, drag: 0.0, grav, stretch: 0.0, gy: ground_y(p.x, p.z) });
    }

    /// Takes one of the simulation's effect events.
    pub fn event(&mut self, fx: &Fx) {
        match fx {
            Fx::Explosion { p, size } => self.explosion(*p, *size),
            Fx::Smoke { p, dark } => {
                let v = v3(self.rs() * 0.4, 1.6 + self.r(), self.rs() * 0.4);
                let life = self.range(1.6, 2.6);
                self.puff(*p, v, life, 0.35, 2.0, if *dark { 0.9 } else { 0.1 }, if *dark { 0.8 } else { 0.45 });
            }
            Fx::Fire { p } => {
                let v = v3(self.rs() * 0.5, 2.0 + self.r() * 2.0, self.rs() * 0.5);
                self.tongue(*p, v, 0.5, 0.35, 1.0);
            }
            Fx::Hearth { p } => {
                // the fire it is a flame of, which lights its surroundings while it burns
                let t = self.time;
                match self.hearths.iter_mut().find(|h| (h.0 - *p).xz().norm() < 1.5) {
                    Some(h) => h.1 = t,
                    None => self.hearths.push((*p, t)),
                }
                // two or three tongues a knee high, licking up off the logs
                for _ in 0..2 {
                    let v = v3(self.rs() * 0.25, 0.9 + self.r() * 0.8, self.rs() * 0.25);
                    let q = *p + v3(self.rs() * 0.2, 0.0, self.rs() * 0.2);
                    self.tongue(q, v, 0.42, 0.2, 0.9);
                }
            }
            Fx::Spark { p } => {
                for _ in 0..5 {
                    let v = self.dir(0.5) * self.range(2.0, 6.0);
                    let life = self.range(0.12, 0.3);
                    self.spark(*p, v, life, 0.012);
                }
                // a little dust off whatever was hit
                let v = v3(self.rs() * 0.4, 0.5, self.rs() * 0.4);
                self.puff(*p, v, 0.9, 0.08, 0.45, 0.0, 0.3);
            }
            Fx::Water { p } => {
                for _ in 0..2 {
                    let v = v3(self.rs() * 1.6, 9.0 + self.r() * 4.0, self.rs() * 1.6);
                    let s = self.range(0.1, 0.18);
                    self.drop(*p, v, 1.3, s, [0.72, 0.8, 0.86, 0.55], 16.0);
                }
            }
            Fx::Blood { p } => {
                for _ in 0..5 {
                    let v = v3(self.rs() * 1.8, self.r() * 3.0, self.rs() * 1.8);
                    let s = self.range(0.03, 0.06);
                    self.drop(*p, v, 0.45, s, [0.3, 0.015, 0.02, 0.95], 12.0);
                }
            }
            _ => {}
        }
    }

    fn tongue(&mut self, p: V3, v: V3, life: f32, size: f32, i: f32) {
        if !self.room() {
            return;
        }
        let seed = self.r();
        self.parts.push(P { kind: SpriteKind::Flame, p, v, age: 0.0, life, s0: size, s1: size * 0.3, rot: 0.0, spin: 0.0, seed, c0: [1.0, 1.0, 1.0, i], c1: [1.0, 0.8, 0.7, 0.0], rise: 1.5, cool: 1.0, drag: 1.5, grav: 0.0, stretch: 1.8, gy: ground_y(p.x, p.z) });
    }

    fn explosion(&mut self, p: V3, s: f32) {
        self.flashes.push((p + v3(0.0, 0.8, 0.0), 0.0, s));
        // the ball of fire, rolling up into black smoke
        for _ in 0..12 {
            let d = self.dir(0.6);
            let at = p + d * 0.5 * s + v3(0.0, 0.4, 0.0);
            let v = d * self.range(3.0, 8.0) * s + v3(0.0, 2.5, 0.0);
            let (life, seed, rot) = (self.range(0.7, 1.2), self.r(), self.r() * 6.28);
            let s1 = self.range(2.0, 3.2) * s;
            let spin = self.rs() * 1.5;
            if self.room() {
                self.parts.push(P { kind: SpriteKind::Fireball, p: at, v, age: 0.0, life, s0: 0.6 * s, s1, rot, spin, seed, c0: [1.0; 4], c1: [1.0, 1.0, 1.0, 0.0], rise: 2.5, cool: 1.0, drag: 3.0, grav: 0.0, stretch: 0.0, gy: p.y });
            }
        }
        for _ in 0..18 {
            let d = self.dir(0.7);
            let v = d * self.range(1.0, 4.5) * s + v3(0.0, self.range(2.0, 5.0), 0.0);
            let life = self.range(7.0, 11.0) * self.tune.smoke_life;
            let (s0, s1) = (1.2 * s, self.range(5.0, 7.5) * s * self.tune.smoke_size);
            self.puff(p + d * 0.8 * s + v3(0.0, 0.8, 0.0), v, life, s0, s1, 0.9, 0.8);
        }
        // a ring of dust thrown out along the ground
        for k in 0..12 {
            let a = k as f32 / 12.0 * 6.283 + self.r() * 0.4;
            let v = v3(a.cos(), 0.15, a.sin()) * self.range(7.0, 10.0) * s;
            let at = v3(p.x, ground_y(p.x, p.z) + 0.4, p.z);
            let life = self.range(2.0, 3.0);
            self.puff(at, v, life, 0.6 * s, 2.4 * s, 0.6, 0.22);
        }
        for _ in 0..(60.0 * s) as usize {
            let v = self.dir(0.75) * self.range(6.0, 24.0) * s;
            let life = self.range(0.5, 1.6);
            self.spark(p + v3(0.0, 0.5, 0.0), v, life, 0.022);
        }
        for _ in 0..(40.0 * s * self.tune.embers) as usize {
            let v = self.dir(0.9) * self.range(1.0, 6.0) + v3(0.0, 3.0, 0.0);
            let life = self.range(2.0, 4.5);
            self.ember(p + v3(0.0, 0.8, 0.0), v, life, 1.0);
        }
        for _ in 0..18 {
            let a = self.r() * 6.283;
            let sp = self.range(4.0, 12.0) * s;
            let v = v3(a.cos() * sp, self.range(5.0, 14.0), a.sin() * sp);
            let (size, seed, rot, spin) = (self.range(0.07, 0.22), self.r(), self.r() * 6.28, self.rs() * 12.0);
            let life = self.range(1.4, 2.2);
            if self.room() {
                let c = [0.05, 0.045, 0.04, 1.0];
                self.parts.push(P { kind: SpriteKind::Debris, p: p + v3(0.0, 0.5, 0.0), v, age: 0.0, life, s0: size, s1: size, rot, spin, seed, c0: c, c1: c, rise: 0.0, cool: 1.0, drag: 0.0, grav: 16.0, stretch: 0.0, gy: ground_y(p.x, p.z) });
            }
        }
        // soot on the ground where it went off (a car leaves its own, see `update`)
        let gy = ground_y(p.x, p.z);
        if p.y - gy < 2.5 && self.scars.len() < 24 {
            let rot = self.r() * 6.28;
            self.scars.push(Scar { p: v3(p.x, crate::world::surface_y(p.x, p.z), p.z), size: 2.2 * s, age: 0.0, rot });
        }
    }

    /// Advances everything by `dt`, makes the fires of the cars, and lists this frame's sprites
    /// (or poses the stand-in nodes) and fire lights.
    pub fn update(&mut self, scene: &mut Scene, cars: &[Car], cam: V3, dt: f32) {
        self.time += dt;
        let t = self.time;
        scene.sprites.clear();

        // fires of the cars this frame
        self.fires.clear();
        self.glows.clear();
        for b in self.burning.values_mut() {
            b.seen = false;
        }
        let mut sprites = std::mem::take(&mut scene.sprites);
        for c in cars {
            let n0 = self.fires.len();
            let mut fires = std::mem::take(&mut self.fires);
            car_fires(c, &mut fires);
            self.fires = fires;
            if self.fires.len() == n0 && !c.wreck && c.burn < 0.0 {
                continue;
            }
            let d = (v3(c.x, cam.y, c.z) - cam).norm();
            let lod = (self.tune.lod / d.max(1.0)).clamp(0.12, 1.0);
            let mut b = self.burning.remove(&c.id).unwrap_or_default();
            b.seen = true;
            // light: where the flames are, as strong as they are
            let (mut sum, mut at) = (0.0f32, V3::zeros());
            for k in n0..self.fires.len() {
                let f = self.fires[k];
                let w = f.i * f.h;
                sum += w;
                at += (f.at + v3(0.0, f.h * f.i * 0.5, 0.0)) * w;
            }
            if sum > 0.05 {
                let at = at / sum;
                let power = (sum / 2.5).min(1.8) * flicker(t, c.id as f32 * 0.37) * self.tune.light;
                self.glows.push((at, power));
                if self.lights {
                    scene.lights.push(Light { kind: LightKind::Fire, pos: at, dir: v3(0.0, -1.0, 0.0), color: 0xff8a3c, power });
                }
            }
            // soot under it once it has burnt a while
            let burnt = if c.wreck { 1.0 + c.wreck_t } else if c.burn >= 0.0 { (FUSE - c.burn) * 0.3 } else { 0.0 };
            if burnt > 0.0 && self.native && d < 400.0 {
                let sp = c.kind.spec();
                let size = sp.len * 0.85 * (0.55 + 0.45 * smooth(burnt, 0.0, 15.0));
                sprites.push(Sprite { kind: SpriteKind::Scorch, pos: v3(c.x, crate::world::surface_y(c.x, c.z) + 0.03, c.z), axis: V3::zeros(), size, rot: c.h + hash_n(c.id) * 0.6, age: 0.0, seed: hash_n(c.id + 7), color: [0.0, 0.0, 0.0, 0.92], glow: [0.0; 4] });
            }
            // emission
            for k in n0..self.fires.len() {
                let f = self.fires[k];
                let slot = f.slot as usize;
                let seed = c.id.wrapping_mul(16) + f.slot;
                let owed = &mut b.owed[slot];
                owed[0] += f.smoke * f.i * self.tune.smoke * lod * dt;
                owed[1] += if f.h > 0.0 { 6.0 * f.i * lod * dt } else { 0.0 };
                owed[2] += if f.h > 0.0 && d < 150.0 { 5.0 * f.i * self.tune.embers * lod.max(0.4) * dt } else { 0.0 };
                let (mut ns, mut nt, mut ne) = (owed[0] as u32, owed[1] as u32, owed[2] as u32);
                owed[0] -= ns as f32;
                owed[1] -= nt as f32;
                owed[2] -= ne as f32;
                let grow = 1.0 / lod.sqrt();
                let top = f.at + v3(0.0, f.h * f.i.sqrt() * 0.85 * self.tune.flame, 0.0);
                while ns > 0 {
                    ns -= 1;
                    let o = v3(self.rs(), 0.0, self.rs()) * f.spread * 0.7;
                    let v = v3(self.rs() * 0.5, self.range(1.5, 2.6), self.rs() * 0.5);
                    let life = self.range(7.0, 11.0) * self.tune.smoke_life * if f.dark < 0.5 { 0.45 } else { 1.0 };
                    let s0 = (0.35 + f.spread * 0.5) * grow;
                    let s1 = self.range(3.2, 5.5) * self.tune.smoke_size * grow * if f.h > 0.0 { 1.0 } else { 0.55 };
                    let op = if f.h > 0.0 { 0.92 } else { 0.35 + 0.5 * f.dark };
                    self.puff(top + o, v, life, s0, s1, f.dark, op);
                }
                while nt > 0 {
                    nt -= 1;
                    let o = v3(self.rs(), 0.0, self.rs()) * f.spread * 0.6;
                    let at = f.at + o + v3(0.0, f.h * f.i * 0.4 * self.tune.flame, 0.0);
                    let v = v3(self.rs() * 0.4, self.range(2.2, 3.8), self.rs() * 0.4);
                    let life = self.range(0.35, 0.65);
                    let size = (0.18 + f.spread * 0.25) * (0.6 + 0.4 * f.i) * self.tune.flame;
                    self.tongue(at, v, life, size, f.i);
                }
                while ne > 0 {
                    ne -= 1;
                    let o = v3(self.rs(), 0.0, self.rs()) * f.spread * 0.5;
                    let v = v3(self.rs() * 1.2, self.range(2.0, 5.5), self.rs() * 1.2);
                    let life = self.range(1.5, 3.5);
                    self.ember(f.at + o + v3(0.0, f.h * f.i * 0.5, 0.0), v, life, f.i);
                }
                // the standing sheets of flame: the body of the fire, licking and swaying
                if f.h > 0.0 && self.native {
                    let n = (1.5 + f.spread * 3.2).round().clamp(2.0, 5.0) as u32;
                    for j in 0..n {
                        let h1 = hash_n(seed * 8 + j);
                        let h2 = hash_n(seed * 8 + j + 101);
                        let along = if n == 1 { 0.0 } else { j as f32 / (n - 1) as f32 * 2.0 - 1.0 };
                        let wob = (t * (0.6 + h1) + h2 * 6.28).sin() * 0.12 * f.spread;
                        let fwd = v3(c.h.sin(), 0.0, c.h.cos());
                        let side = v3(c.h.cos(), 0.0, -c.h.sin());
                        let o = side * (along * f.spread * 0.7 + wob) + fwd * ((h2 - 0.5) * f.spread * 0.6);
                        let hgt = f.h * (0.55 + 0.45 * f.i) * f.i.sqrt() * (0.55 + 0.7 * h1) * self.tune.flame * (0.9 + 0.1 * flicker(t * 0.7, h2));
                        let width = (0.3 + f.spread * 0.55) * (0.7 + 0.3 * f.i) * self.tune.flame * (0.8 + 0.4 * h2);
                        // the wind leans the flames a little
                        let lean = self.wind_at(hgt) * 0.09;
                        let axis = (v3(0.0, 1.0, 0.0) + lean).normalize() * hgt * 0.5;
                        let pos = f.at + o + axis * 0.92;
                        sprites.push(Sprite { kind: SpriteKind::Flame, pos, axis, size: width, rot: 0.0, age: 0.0, seed: h1, color: [1.0, 1.0, 1.0, f.i], glow: [0.0; 4] });
                        if j == 0 && f.i > 0.25 && d < 70.0 {
                            let up = v3(0.0, 1.0, 0.0);
                            sprites.push(Sprite { kind: SpriteKind::Heat, pos: f.at + up * (hgt + 0.9), axis: up * (0.9 + hgt * 0.4), size: f.spread + 0.5, rot: 0.0, age: 0.0, seed: h2, color: [1.0, 1.0, 1.0, f.i], glow: [0.0; 4] });
                        }
                    }
                }
            }
            self.burning.insert(c.id, b);
        }
        self.burning.retain(|_, b| b.seen);

        // camp fires: a low, warm light that flickers, for as long as they are fed flames
        self.hearths.retain(|h| t - h.1 < 0.6);
        for (k, &(p, _)) in self.hearths.iter().enumerate() {
            let power = HEARTH_LIGHT * flicker(t * 1.3, 11.0 + k as f32 * 0.71) * self.tune.light;
            let at = v3(p.x, p.y + HEARTH_LIGHT_Y, p.z);
            self.glows.push((at, power));
            if self.lights {
                scene.lights.push(Light { kind: LightKind::Fire, pos: at, dir: v3(0.0, -1.0, 0.0), color: 0xff9a48, power });
            }
        }

        // explosions' flashes and soot
        for f in self.flashes.iter_mut() {
            f.1 += dt;
        }
        self.flashes.retain(|f| f.1 < 0.45);
        for &(p, age, s) in &self.flashes {
            let k = 1.0 - age / 0.45;
            let power = 7.0 * s * k * k * self.tune.light;
            // (the smoke catches only some of the flash: most of it is the ground lighting up)
            self.glows.push((p, power * 0.3));
            if self.lights {
                scene.lights.push(Light { kind: LightKind::Fire, pos: p, dir: v3(0.0, -1.0, 0.0), color: 0xffcf96, power });
            }
        }
        for s in self.scars.iter_mut() {
            s.age += dt;
        }
        self.scars.retain(|s| s.age < 90.0);
        if self.native {
            for s in &self.scars {
                let a = 0.85 * (1.0 - smooth(s.age, 60.0, 90.0));
                sprites.push(Sprite { kind: SpriteKind::Scorch, pos: s.p + v3(0.0, 0.03, 0.0), axis: V3::zeros(), size: s.size, rot: s.rot, age: 0.0, seed: s.rot / 6.28, color: [0.0, 0.0, 0.0, a], glow: [0.0; 4] });
            }
        }

        // move the particles
        let mut i = 0;
        while i < self.parts.len() {
            let p = &mut self.parts[i];
            p.age += dt;
            if p.age >= p.life {
                self.parts.swap_remove(i);
                continue;
            }
            i += 1;
        }
        let tw = self.tune.wind;
        for p in self.parts.iter_mut() {
            if p.drag > 0.0 {
                let h = p.p.y - p.gy;
                let k = tw * (0.3 + 0.7 * smooth(h, 0.0, 10.0));
                let rise = p.rise * (-p.age / p.cool).exp();
                // eddies: the column rolls and wanders
                let ph = p.seed * 6.283;
                let swirl = v3((p.p.y * 0.55 + t * 0.9 + ph).sin(), 0.0, (p.p.y * 0.43 + t * 0.7 + ph * 1.3).cos()) * (0.35 + 0.25 * smooth(h, 0.0, 8.0));
                let want = v3(WIND_DIR[0] * k, rise, WIND_DIR[1] * k) + swirl;
                p.v += (want - p.v) * (p.drag * dt).min(1.0);
            }
            p.v.y -= p.grav * dt;
            p.p += p.v * dt;
            // bounce sparks and debris off the ground, keep smoke above it
            if p.grav > 0.0 && p.p.y < p.gy + 0.03 {
                p.p.y = p.gy + 0.03;
                p.v.y = -p.v.y * 0.3;
                p.v.x *= 0.5;
                p.v.z *= 0.5;
            }
            // smoke and steam drift over the ground under them as it is where they are now (it
            // was the ground where they were made: a puff carried up a hillside went into it),
            // and grow: each is kept a third of its size above it, so the cloud rides over a
            // slope and only its soft edge meets the ground (the client fades it there, `fire.wesl`)
            if p.kind == SpriteKind::Smoke {
                p.gy = ground_y(p.p.x, p.p.z);
                let k = p.age / p.life;
                let size = p.s0 + (p.s1 - p.s0) * (1.0 - (1.0 - k) * (1.0 - k));
                let floor = p.gy + p.s0 * 0.5 + (size - p.s0) * 0.33;
                if p.p.y < floor {
                    p.p.y = floor;
                    p.v.y = p.v.y.max(0.0);
                }
            }
            p.rot += p.spin * dt;
        }

        // the sprites
        for p in &self.parts {
            let k = p.age / p.life;
            let (size, mut color, axis) = match p.kind {
                SpriteKind::Smoke => {
                    let g = 1.0 - (1.0 - k) * (1.0 - k);
                    let mut c = lerp4(p.c0, p.c1, k.sqrt());
                    // born soft, thinning as it spreads, gone at the end
                    c[3] *= smooth(k, 0.0, 0.06) * (1.0 - smooth(k, 0.45, 1.0));
                    (p.s0 + (p.s1 - p.s0) * g, c, V3::zeros())
                }
                SpriteKind::Flame => {
                    let s = p.s0 + (p.s1 - p.s0) * k;
                    let mut c = lerp4(p.c0, p.c1, k);
                    c[3] *= smooth(k, 0.0, 0.15);
                    (s, c, v3(0.0, s * p.stretch, 0.0))
                }
                SpriteKind::Spark => {
                    let s = p.s0 + (p.s1 - p.s0) * k;
                    (s, lerp4(p.c0, p.c1, k), p.v * p.stretch)
                }
                SpriteKind::Fireball => {
                    let g = 1.0 - (1.0 - k) * (1.0 - k);
                    (p.s0 + (p.s1 - p.s0) * g, p.c0, V3::zeros())
                }
                SpriteKind::Ember => {
                    let mut c = lerp4(p.c0, p.c1, k * k);
                    c[3] *= 0.6 + 0.4 * (t * 17.0 + p.seed * 40.0).sin().abs();
                    (p.s0, c, V3::zeros())
                }
                _ => (p.s0 + (p.s1 - p.s0) * k, lerp4(p.c0, p.c1, k * k * k), V3::zeros()),
            };
            if color[3] <= 0.003 || size <= 0.0 {
                continue;
            }
            let mut glow = [0.0f32; 4];
            if matches!(p.kind, SpriteKind::Smoke | SpriteKind::Debris | SpriteKind::Drop) {
                for &(at, power) in &self.glows {
                    let d2 = (p.p - at).norm_squared();
                    let g = power * 1.8 / (1.0 + d2 / 3.5);
                    glow[0] += g;
                    glow[1] += g * 0.36;
                    glow[2] += g * 0.08;
                }
                // a young puff is deep in the column, an old one out in the open air
                glow[3] = (1.0 - k).powi(2) * 0.7;
            }
            if p.kind == SpriteKind::Flame {
                color[3] = color[3].min(1.0);
            }
            sprites.push(Sprite { kind: p.kind, pos: p.p, axis, size, rot: p.rot, age: k, seed: p.seed, color, glow });
        }

        if self.native {
            scene.sprites = sprites;
        } else {
            self.pose_diamonds(scene, &sprites);
            sprites.clear();
            scene.sprites = sprites;
        }
    }

    /// The fallback: each sprite as a small spinning diamond in a flat colour, as the effects
    /// always used to be drawn (WebGL).
    fn pose_diamonds(&mut self, scene: &mut Scene, sprites: &[Sprite]) {
        let ds = self.diamonds.get_or_insert_with(|| Diamonds {
            groups: GROUPS
                .iter()
                .map(|&(color, glow, n)| {
                    let mut g = Geo::default();
                    g.uv_fix = Some(crate::meshgen::pal_uv(color));
                    g.prism(&Matrix4::new_translation(&v3(0.0, -0.5, 0.0)), 0.0, 0.5, 0.5, 6, false);
                    g.prism(&Matrix4::identity(), 0.5, 0.0, 0.5, 6, false);
                    let m = g.build();
                    let mat = if glow { Mat::Glow } else { Mat::Solid };
                    let nodes = (0..n)
                        .map(|_| {
                            let h = scene.mesh(vec![(m.clone(), mat)], false);
                            scene.node(h).set_visibility(false);
                            h
                        })
                        .collect();
                    (nodes, 0)
                })
                .collect(),
        });
        let mut used = [0usize; GROUPS.len()];
        for s in sprites {
            let Some(g) = stand_in_group(s) else { continue };
            let (nodes, _) = &ds.groups[g];
            if used[g] >= nodes.len() {
                continue;
            }
            let h = nodes[used[g]];
            used[g] += 1;
            let (w, l) = match s.kind {
                // (a flat ball of fire would cover everything: shrink it as it cools)
                SpriteKind::Fireball => (s.size * 0.9 * (1.0 - s.age), s.size * 0.9 * (1.0 - s.age)),
                SpriteKind::Ember | SpriteKind::Spark => (0.12, 0.12 + s.axis.norm() * 2.0),
                _ => (s.size * 2.0, (s.size * 2.0).max(s.axis.norm() * 2.0)),
            };
            let spin = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), s.rot + s.seed * 6.0);
            scene.node(h).set_visibility(true).set_position(s.pos).set_scale(v3(w, l, w)).set_rotation(spin);
        }
        for (g, (nodes, shown)) in ds.groups.iter_mut().enumerate() {
            for h in nodes.iter().take(*shown).skip(used[g]) {
                scene.node(*h).set_visibility(false);
            }
            *shown = used[g];
        }
    }

    /// How many stand-in diamonds are showing (on a client without sprites).
    pub fn stand_ins(&self) -> usize {
        self.diamonds.as_ref().map_or(0, |d| d.groups.iter().map(|g| g.1).sum())
    }

    /// How many particles are alive (for tests and the frame-rate budget).
    pub fn count(&self) -> usize {
        self.parts.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(id: u32) -> Car {
        Car { id, kind: CarKind::Sedan, hp: 100.0, burn: -1.0, x: 10.0, z: 20.0, ..Default::default() }
    }

    #[test]
    fn a_burning_car_smokes_flames_and_lights_up_then_smoulders_and_goes_quiet() {
        let mut fx = Effects::new(true, true);
        let mut scene = Scene::new();
        let cam = v3(10.0, 2.0, 40.0);
        let mut c = car(3);
        c.hp = 0.0;
        c.burn = FUSE;
        let count = |scene: &Scene, k: SpriteKind| scene.sprites.iter().filter(|s| s.kind == k).count();
        for _ in 0..60 {
            c.burn -= 1.0 / 30.0;
            scene.lights.clear();
            fx.update(&mut scene, std::slice::from_ref(&c), cam, 1.0 / 30.0);
        }
        assert!(count(&scene, SpriteKind::Flame) > 3 && count(&scene, SpriteKind::Smoke) > 5, "the engine is alight: {} flames, {} puffs", count(&scene, SpriteKind::Flame), count(&scene, SpriteKind::Smoke));
        assert!(scene.lights.iter().any(|l| l.kind == LightKind::Fire));
        // it goes up, and burns as a wreck
        c.burn = -1.0;
        c.wreck = true;
        fx.event(&Fx::Explosion { p: v3(c.x, 1.0, c.z), size: 1.0 });
        for _ in 0..(20 * 30) {
            c.wreck_t += 1.0 / 30.0;
            scene.lights.clear();
            fx.update(&mut scene, std::slice::from_ref(&c), cam, 1.0 / 30.0);
        }
        let flames = count(&scene, SpriteKind::Flame);
        let smoke = count(&scene, SpriteKind::Smoke);
        assert!(flames > 12 && smoke > 100, "fully alight: {flames} flames, {smoke} puffs");
        let soot: Vec<_> = scene.sprites.iter().filter(|s| s.kind == SpriteKind::Scorch).map(|s| (s.pos, s.size, s.color[3])).collect();
        assert!(soot.len() == 2, "soot under the car and where it went up: {soot:?}");
        assert!(fx.count() as f32 <= fx.tune.max);
        // long after: no flames, no light, a little smoke at most
        c.wreck_t = WRECK_SMOULDER - 20.0;
        for _ in 0..(12 * 30) {
            scene.lights.clear();
            fx.update(&mut scene, std::slice::from_ref(&c), cam, 1.0 / 30.0);
        }
        assert_eq!(count(&scene, SpriteKind::Flame), 0);
        assert!(!scene.lights.iter().any(|l| l.kind == LightKind::Fire));
        let thin = count(&scene, SpriteKind::Smoke);
        assert!(thin > 0 && thin < smoke / 4, "smouldering: {thin} puffs");
    }

    #[test]
    fn smoke_rises_and_drifts_downwind() {
        let mut fx = Effects::new(true, false);
        let mut scene = Scene::new();
        let mut c = car(5);
        c.wreck = true;
        c.wreck_t = 10.0;
        for _ in 0..(8 * 30) {
            fx.update(&mut scene, std::slice::from_ref(&c), v3(0.0, 2.0, 0.0), 1.0 / 30.0);
        }
        let old: Vec<&Sprite> = scene.sprites.iter().filter(|s| s.kind == SpriteKind::Smoke && s.age > 0.5).collect();
        assert!(!old.is_empty());
        let gy = ground_y(c.x, c.z);
        let (mut up, mut down) = (0.0, 0.0);
        for s in &old {
            up += s.pos.y - gy;
            down += (s.pos.x - c.x) * WIND_DIR[0] + (s.pos.z - c.z) * WIND_DIR[1];
        }
        let n = old.len() as f32;
        assert!(up / n > 6.0 && down / n > 3.0, "old smoke {} m up and {} m downwind", up / n, down / n);
    }

    #[test]
    fn a_client_without_sprites_gets_nodes_instead() {
        let mut fx = Effects::new(false, false);
        let mut scene = Scene::new();
        let mut c = car(8);
        c.wreck = true;
        c.wreck_t = 5.0;
        for _ in 0..30 {
            fx.update(&mut scene, std::slice::from_ref(&c), v3(0.0, 2.0, 0.0), 1.0 / 30.0);
        }
        assert!(scene.sprites.is_empty());
        let ch = scene.take_changes();
        assert!(ch.created.len() > 100);
        assert!(fx.stand_ins() > 0, "the burning wreck's flames stand in as diamonds");
    }

    /// P33: on WebGL every damaged car in the street stood under a column of white (steam) or
    /// black (smoke) octahedra metres across, the stand-ins for its puffs. Smoke has no stand-in.
    #[test]
    fn a_damaged_engine_shows_no_stand_ins_on_a_client_without_sprites() {
        for hp in [40.0, 20.0, 12.0] {
            let mut fx = Effects::new(false, false);
            let mut scene = Scene::new();
            let mut c = car(9);
            c.hp = hp;
            for _ in 0..(10 * 30) {
                fx.update(&mut scene, std::slice::from_ref(&c), v3(0.0, 2.0, 0.0), 1.0 / 30.0);
            }
            assert!(fx.count() > 4, "hp {hp}: the engine smokes ({} puffs)", fx.count());
            assert_eq!(fx.stand_ins(), 0, "hp {hp}: no diamonds stand in for its smoke");
        }
        // a sprite of every kind is either drawn by a group or left out on purpose
        for kind in [SpriteKind::Smoke, SpriteKind::Flame, SpriteKind::Spark, SpriteKind::Ember, SpriteKind::Fireball, SpriteKind::Debris, SpriteKind::Drop, SpriteKind::Scorch, SpriteKind::Heat] {
            let s = Sprite { kind, pos: V3::zeros(), axis: V3::zeros(), size: 1.0, rot: 0.0, age: 0.0, seed: 0.0, color: [1.0; 4], glow: [0.0; 4] };
            let g = stand_in_group(&s);
            assert_eq!(g.is_none(), matches!(kind, SpriteKind::Smoke | SpriteKind::Scorch | SpriteKind::Heat), "{kind:?}");
            assert!(g.is_none_or(|g| g < GROUPS.len()));
        }
    }
}
