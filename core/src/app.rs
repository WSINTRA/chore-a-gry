//! The game as both clients run it: the simulation, the renderer that poses the scene
//! description, the bridge to the page (input, HUD, audio, saved progress) and the play-test
//! harness's commands and snapshot. A client makes an `App`, calls `frame` once per displayed
//! frame, then draws `scene` from `camera()`.
use crate::feature::{Cx, Feature, Page};
use crate::gfx::{Camera, Caps, Scene};
use crate::sim::{self, Driver, Fx, HKind, Input, Sim};
use crate::{jobs, js, render, world};
use nalgebra::Vector3;
use std::fmt::Write as _;

/// The length of one frame in fixed-step mode (`App::fixed_step`): 1/60 s of game time per
/// `frame` call, whatever the wall clock says.
pub(crate) const FIXED_DT: f32 = 1.0 / 60.0;

/// The seed of every random choice the game makes, until a `seed` command changes it.
pub(crate) const SEED: u32 = 20261;


use crate::sun::DEFAULT_HOUR;
use commands::{lineup, COMMANDS};

pub struct App {
    /// (The clients see the game only through `scene`, `camera` and the fields below.)
    pub(crate) sim: Sim,
    pub render: render::Render,
    pub scene: Scene,
    /// Input gathered by the client itself (the desktop executor's window events); the page's
    /// input arrives through `js` and is added to it.
    pub keys: u32,
    pub pressed: u32,
    pub mdx: f32,
    pub mdy: f32,
    pub wheel: i32,
    hud_t: f32,
    // harness controls (see harness/README.md)
    pub time_scale: f32,
    /// Hour of the day, 0-24 (`time` command). Only the WebGPU client lights the world by it.
    pub hour: f32,
    /// `gfx <name> <value>` commands waiting for the client to take them.
    pub gfx: Vec<(String, f32)>,
    /// Camera override: Orbit(angle from the player's facing, distance, camera height, target height)
    /// or Fixed(position, target).
    photo: Photo,
    snap_t: f32,
    /// wall-clock seconds since the last snapshot, for `fps`
    wall_t: f32,
    frames: u32,
    pub fps: f32,
    /// Fixed-step mode (the harness's `?auto=test`): every `frame` advances exactly `FIXED_DT`
    /// of game time, whatever `real_dt` is, so that a run does not depend on the frame rate.
    /// Only `fps` still follows the wall clock. Off in normal play.
    pub fixed_step: bool,
    /// The game clock: seconds of frames the game has run while it was active, not slowed or
    /// stopped by `speed`. The harness's `wait`, `until` and the other timed steps count it
    /// (snapshot field `clock`), so that with `fixed_step` a scenario does not depend on the
    /// frame rate.
    pub clock: f64,
    /// STORY HOOK: the story director (core/src/story/).
    pub story: crate::story::Director,
    /// Figures the harness is making act (`act ...`).
    pub puppets: crate::gesture::Puppets,
    /// The features wired in through `feature::Feature` (`feature::all`).
    features: crate::feature::Features,
}

#[derive(Clone, Copy)]
enum Photo {
    Off,
    Orbit(f32, f32, f32, f32),
    Fixed([f32; 3], [f32; 3]),
    /// Tracking shot of the nearest coursing field: beside the dog, looking at dog and hare.
    Course(f32, f32),
    /// Orbit round the nearest NPC horse and trap: angle from its heading, distance, height.
    Trap(f32, f32, f32),
    /// The same round the bus.
    Bus(f32, f32, f32),
    /// High over the player looking down at them: height, how far back, compass bearing looked along (degrees).
    Aerial(f32, f32, f32),
}


/// The named place the player is at, if any: the nearest within 60 m of its middle.
pub(crate) fn place_at(x: f32, z: f32) -> Option<&'static str> {
    let lay = &crate::roads::net().layout;
    lay.places.iter().map(|l| (l, (l.x - x).hypot(l.z - z))).filter(|q| q.1 < 60.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0.name.as_str())
}

struct Pos {
    x: f32,
    z: f32,
}

/// Every field the shell's snapshot can carry (`App::snapshot_json` and the `*_snapshot`
/// functions it calls; some only at times, such as the `job_*` fields while a job is on); the
/// features list their own (`Feature::snapshot_keys`). The page adds the `radio_*` fields
/// itself. harness/docs/*.md document each (`gN_*` as `g0_*`); the test
/// `every_snapshot_field_is_listed_and_documented` checks both.
pub const SNAPSHOT_KEYS: &[&str] = &[
    // App::snapshot_json
    "t", "clock", "fps", "x", "y", "z", "heading", "speed", "phase", "hp", "armor", "cash", "weapon", "dead", "ragdoll", "in_car", "car_kmh", "car_hp", "car_upper", "heat", "cars", "humans", "cops", "props", "cells", "district", "prompt", "cam", "cam_yaw", "cam_pitch", "time_scale", "hour", "nodes", "place", "street",
    // Sim::animals_snapshot
    "bus_dist", "bus_wait", "bus_stop", "on_trap", "gait", "wind", "bolting", "car_broken", "boarding", "traps", "trap_dist", "horses", "horses_loose", "horse_dist", "course", "course_runs", "course_gap", "hare_out", "dog_kmh",
];

impl App {
    /// Where the client puts its camera for this frame's `scene`: the follow camera, a harness
    /// camera or a story shot, whichever `frame` chose.
    pub fn camera(&self) -> Camera {
        let c = &self.sim.cam;
        Camera { pos: c.pos, target: c.target, fov: c.fov }
    }

    /// No harness camera is set (`orbit`, `photo` ...): the follow camera is in use.
    fn photo_off(&self) -> bool {
        matches!(self.photo, Photo::Off)
    }

    fn snapshot(&self) {
        js::snapshot(&self.snapshot_json());
    }

    /// The snapshot the harness asserts on, as JSON (harness/docs/*.md, "Snapshot fields").
    pub(crate) fn snapshot_json(&self) -> String {
        let s = &self.sim;
        let p = &s.player;
        let car = s.player_car().map(|i| &s.cars[i]);
        let mut o = String::with_capacity(512);
        let _ = write!(
            o,
            "{{\"t\":{:.2},\"clock\":{:.3},\"fps\":{:.0},\"x\":{:.2},\"y\":{:.2},\"z\":{:.2},\"heading\":{:.3},\"speed\":{:.2},\"phase\":{:.2},\"hp\":{:.0},\"armor\":{:.0},\"cash\":{},\"weapon\":{},\"dead\":{},\"ragdoll\":{},\"in_car\":{},\"car_kmh\":{:.0},\"car_hp\":{:.0},\"car_upper\":{},\"heat\":{},\"cars\":{},\"humans\":{},\"cops\":{},\"props\":{},\"cells\":{},\"district\":\"{}\",\"prompt\":\"{}\",\"cam\":[{:.2},{:.2},{:.2}],\"cam_yaw\":{:.3},\"cam_pitch\":{:.3},\"time_scale\":{},\"hour\":{:.2},\"nodes\":{},\"place\":\"{}\",\"street\":\"{}\"{}{}}}",
            s.time,
            self.clock,
            self.fps,
            p.x,
            p.y,
            p.z,
            p.heading,
            p.speed,
            p.phase,
            p.hp,
            p.armor,
            p.cash,
            p.weapon,
            p.dead,
            p.rag.is_some(),
            car.is_some(),
            car.map_or(0.0, |c| c.speed() * 3.6),
            car.map_or(0.0, |c| c.hp),
            car.is_some_and(|c| c.upper),
            s.heat.level,
            s.cars.len(),
            s.humans.len(),
            s.humans.iter().filter(|h| h.kind != HKind::Ped).count(),
            s.props.len(),
            s.world.cells.len(),
            s.district,
            s.prompt,
            s.cam.pos.x,
            s.cam.pos.y,
            s.cam.pos.z,
            s.cam.yaw,
            s.cam.pitch,
            self.time_scale,
            self.hour,
            self.scene.len(),
            place_at(p.x, p.z).unwrap_or("").replace('"', "'"),
            world::street_at(p.x, p.z).unwrap_or("").replace('"', "'"),
            s.animals_snapshot(),
            // the features' fields
            self.features.iter().map(|f| f.snapshot(s, &self.story)).collect::<String>(),
        );
        o
    }

    /// What the page is told every 20th of a second: the HUD and the features' panels
    /// (`hw.panel` in executor-wasm/main.js).
    fn hud(&mut self) {
        js::hud(&self.hud_json());
        let mut page = Page::default();
        self.each_feature(|f, cx| f.hud(cx, &mut page));
        page.send();
    }

    /// The HUD for the page (`hw.hud` in executor-wasm/main.js) as a JSON object with named
    /// fields; the test `the_page_reads_the_hud_by_names_it_has` keeps the two in step.
    pub(crate) fn hud_json(&self) -> String {
        let s = &self.sim;
        let p = &s.player;
        let car = s.player_car().map(|i| &s.cars[i]);
        let (weapon, ammo) = s.in_hand();
        let mut o = String::with_capacity(512);
        let _ = write!(
            o,
            "{{\"level\":{},\"cool\":{},\"cash\":{},\"weapon\":{},\"ammo\":{},\"hp\":{:.0},\"armor\":{:.0},\"in_car\":{},\"kmh\":{:.0},\"car_hp\":{:.0},\"prompt\":{},\"district\":{},\"x\":{:.1},\"z\":{:.1},\"heading\":{:.3},\"blips\":[",
            s.heat.level,
            s.heat.level > 0 && s.heat.unseen > 1.5,
            p.cash,
            crate::json::string(weapon),
            ammo,
            p.hp,
            p.armor,
            car.is_some(),
            car.map_or(0.0, |c| c.speed() * 3.6),
            car.map_or(0.0, |c| (c.hp / c.kind.spec().hp * 100.0).max(0.0)),
            crate::json::string(&self.story.swap_hud(s.prompt)),
            crate::json::string(&s.district.to_string()),
            p.x,
            p.z,
            p.heading,
        );
        // the map's blips: [kind, x, z]
        let mut blip = |k: &str, x: f32, z: f32| {
            let _ = write!(o, "{}[\"{k}\",{x:.0},{z:.0}]", if o.ends_with('[') { "" } else { "," });
        };
        for c in &s.cars {
            if c.gang == 1 && !c.wreck {
                // GANG HOOK: one of Mallone's motors
                blip("g", c.x, c.z);
            } else if c.kind.is_cop() && !c.wreck && c.driver == Driver::Ai {
                blip("c", c.x, c.z);
            } else if c.driver == Driver::None && !c.wreck && (c.x - p.x).abs() < 110.0 && (c.z - p.z).abs() < 110.0 {
                blip("v", c.x, c.z);
            }
        }
        for h in &s.humans {
            if h.kind != HKind::Ped && !h.dead && s.heat.level > 0 {
                blip("o", h.x, h.z);
            }
        }
        if s.heli.active {
            blip("h", s.heli.x, s.heli.z);
        }
        // BOXING HOOK: the fair-fight rings near him
        for v in crate::fight::venues() {
            if (v.x - p.x).abs() < 400.0 && (v.z - p.z).abs() < 400.0 {
                blip("r", v.x, v.z);
            }
        }
        for k in &s.pickups {
            if k.kind != sim::PickKind::Cash && k.tag == 0 {
                blip("p", k.x, k.z);
            }
        }
        // the street he is on or beside, for the line under the district; MOVES: breath for
        // sprinting (shown when it is not full), and whether he is blown
        let _ = write!(
            o,
            "],\"street\":{},\"stamina\":{:.3},\"blown\":{}}}",
            crate::json::string(world::street_at(p.x, p.z).unwrap_or("")),
            if p.car.is_some() { 1.0 } else { p.moves.stamina },
            p.moves.blown
        );
        o
    }

    fn audio(&mut self) {
        let s = &self.sim;
        let p = &s.player;
        let car = s.player_car().map(|i| &s.cars[i]);
        let mut siren = 0.0f32;
        if s.heat.level > 0 {
            for c in &s.cars {
                if c.kind.is_cop() && c.driver == Driver::Ai && !c.wreck {
                    let d = (c.x - p.x).hypot(c.z - p.z);
                    siren = siren.max((1.0 - d / 160.0).max(0.0));
                }
            }
        }
        let heli = if s.heli.active { (1.0 - (s.heli.x - p.x).hypot(s.heli.z - p.z) / 200.0).max(0.0) } else { 0.0 };
        let motor = car.filter(|c| !c.is_trap());
        js::audio(motor.is_some() as u8 as f32, motor.map_or(0.0, |c| c.fwd()), siren, heli, s.skid, s.heat.level as f32);
        // hooves and iron tyres: the trap being driven, or else the nearest one going by
        let trap = match car.filter(|c| c.is_trap()) {
            Some(c) => Some((c.fwd().abs(), 1.0)),
            None => s.cars.iter().filter(|c| c.is_trap()).map(|c| (c.fwd().abs(), (1.0 - (c.x - p.x).hypot(c.z - p.z) / 55.0).max(0.0).powi(2) * 0.8)).max_by(|a, b| (a.1 * a.0.min(1.0)).total_cmp(&(b.1 * b.0.min(1.0)))),
        };
        let (v, vol) = trap.unwrap_or((0.0, 0.0));
        js::hooves(v, vol);
    }
}


impl App {
    /// Builds the world round the player's start, for a client that draws what `caps` says
    /// (`gfx::Caps`). On the web, reads saved progress and the `?tp=` start override from the page.
    pub fn new(caps: Caps) -> Self {
        let mut scene = Scene::new();
        let render = render::Render::new(&mut scene, caps);
        let mut sim = Sim::new(SEED);
        let saved = js::load();
        sim.load_progress(&saved);
        sim.extra_load(&saved);
        // STORY HOOK: the story's own part of the save; a fresh game opens on the first scene
        // when the page allows it (not under the harness), a reload starts the scene it was in again
        let mut story = crate::story::Director::new(&saved);
        story.autostart = saved.is_empty() && js::dbg(6) > 0.5;
        if let Some(id) = story.st.scene.clone() {
            story.start(&mut sim, &id, true);
        }
        if js::dbg(0) > 0.5 {
            sim.player.x = js::dbg(1);
            sim.player.z = js::dbg(2);
            sim.player.y = world::ground_y(sim.player.x, sim.player.z);
            sim.cam.yaw = js::dbg(3);
            sim.player.heading = js::dbg(3) + std::f32::consts::PI;
            // every cell round the new start is made now, as `Sim::new` does for the usual one,
            // so the first frame drawn is complete and nothing arrives a few cells a frame after it
            sim.world.ensure(sim.player.x, sim.player.z, 10_000);
            sim.absorb_fresh_cells();
            if js::dbg(4) > 0.5 {
                lineup(&mut sim);
            }
        }
        js::places(&crate::town::map_json());
        let (mut features, mut hour) = (crate::feature::all(), DEFAULT_HOUR);
        debug_assert!(
            features.iter().enumerate().all(|(i, f)| features[..i].iter().all(|g| g.name() != f.name()) && f.commands().iter().all(|c| !COMMANDS.contains(c)) && f.snapshot_keys().iter().all(|k| !SNAPSHOT_KEYS.contains(k))),
            "two features of one name, or a feature's command or snapshot field the shell's too"
        );
        for f in &mut features {
            f.start(&mut Cx { sim: &mut sim, story: &mut story, hour: &mut hour, camera: None });
        }
        js::key_table(&js::keys_json());
        App { sim, render, scene, keys: 0, pressed: 0, mdx: 0.0, mdy: 0.0, wheel: 0, hud_t: 0.0, time_scale: 1.0, hour, gfx: vec![], photo: Photo::Off, snap_t: 0.0, wall_t: 0.0, frames: 0, fps: 0.0, fixed_step: js::fixed_step(), clock: 0.0, story, puppets: Default::default(), features }
    }

    /// Runs `f` on every feature with what they may reach.
    fn each_feature(&mut self, mut f: impl FnMut(&mut dyn Feature, &mut Cx)) {
        let mut cx = Cx { sim: &mut self.sim, story: &mut self.story, hour: &mut self.hour, camera: None };
        for feat in &mut self.features {
            f(feat.as_mut(), &mut cx);
        }
    }

    /// One displayed frame: harness commands, input, the simulation (sub-stepped), camera
    /// overrides, posing the scene, and everything the page is told (sounds, HUD, snapshot).
    pub fn frame(&mut self, real_dt: f32) {
        loop {
            let c = js::cmd();
            if c.is_empty() {
                break;
            }
            self.command(&c);
        }
        let wall_dt = real_dt;
        // fixed-step mode: one frame is one step of game time, however long it really took
        let real_dt = if self.fixed_step { FIXED_DT } else { real_dt };
        let dt = real_dt * self.time_scale;
        if js::active() {
            self.clock += real_dt as f64;
        }
        js::clock(self.clock);
        self.frames += 1;
        self.snap_t += real_dt;
        self.wall_t += wall_dt;
        if self.snap_t >= 0.25 {
            self.fps = self.frames as f32 / self.wall_t.max(1e-6);
            self.frames = 0;
            self.snap_t = 0.0;
            self.wall_t = 0.0;
            self.snapshot();
        } else if self.fixed_step {
            // under the harness every frame, so that `until` sees a change the frame it happens
            self.snapshot();
        }
        let keys = self.keys | js::keys();
        let pressed = std::mem::take(&mut self.pressed) | js::pressed();
        let has = |b: u32| keys & b != 0;
        let mut inp = Input {
            fwd: has(js::K_W) as i32 as f32 - has(js::K_S) as i32 as f32,
            strafe: has(js::K_D) as i32 as f32 - has(js::K_A) as i32 as f32,
            sprint: has(js::K_SHIFT),
            jump: has(js::K_SPACE),
            fire: has(js::K_FIRE),
            use_pressed: pressed & js::K_USE != 0,
            cancel: pressed & js::K_CANCEL != 0,
            // BOXING HOOK: the rear hand (right mouse button), square up (Q), slip (C), shove (V), holster (G)
            alt: has(js::K_ALT),
            lock: pressed & js::K_LOCK != 0,
            slip: pressed & js::K_SLIP != 0,
            shove: pressed & js::K_SHOVE != 0,
            holster: pressed & js::K_HOLSTER != 0,
            weapon: None,
            wheel: std::mem::take(&mut self.wheel) + js::wheel(),
            mdx: std::mem::take(&mut self.mdx) + js::mdx(),
            mdy: std::mem::take(&mut self.mdy) + js::mdy(),
            // MOVES: Z rolls (with A / D: left / right); the harness can ask for left or right outright (sim/moves.rs)
            roll: (pressed & js::K_ROLL_L != 0) as u8 | ((pressed & js::K_ROLL_R != 0) as u8) << 1 | ((pressed & js::K_ROLL_F != 0) as u8) << 2,
            // STEALTH: T throws (C, `slip`, is a crouch when his hands are down)
            throw: pressed & js::K_THROW != 0,
        };
        for (i, k) in [js::K_1, js::K_2, js::K_3, js::K_4].into_iter().enumerate() {
            if pressed & k != 0 {
                inp.weapon = Some(i);
            }
        }
        // STORY HOOK: a cut scene or a conversation takes the controls
        self.story.input(&mut inp, pressed);
        if self.story.control {
            inp.roll = 0;
        }
        if js::active() && dt > 0.0 {
            // sub-step so fast objects cannot tunnel through thin obstacles on slow frames
            let n = ((dt * 75.0).ceil() as usize).clamp(1, 4);
            let mut sub = inp;
            for _ in 0..n {
                self.sim.step(&sub, dt / n as f32);
                sub.use_pressed = false;
                sub.cancel = false;
                sub.lock = false;
                sub.slip = false;
                sub.shove = false;
                sub.holster = false;
                sub.weapon = None;
                sub.wheel = 0;
                sub.mdx = 0.0;
                sub.mdy = 0.0;
                sub.roll = 0;
                sub.throw = false;
            }
        }
        match self.photo {
            Photo::Off => {}
            Photo::Orbit(ang, dist, h, th) => {
                // angle 0 looks at the player's face; 90 at their left side; 180 from behind
                let p = &self.sim.player;
                // (on a bridge's deck in a vehicle: the deck, not the ground under it)
                let y = if p.car.is_some() { p.y } else { world::surface_y(p.x, p.z) };
                let (base, a) = (Vector3::new(p.x, y, p.z), p.heading + ang);
                self.sim.cam.target = base + Vector3::new(0.0, th, 0.0);
                self.sim.cam.pos = base + Vector3::new(a.sin() * dist, h, a.cos() * dist);
            }
            Photo::Trap(ang, dist, h) => {
                let (px, pz) = (self.sim.player.x, self.sim.player.z);
                let near = self.sim.cars.iter().filter(|c| c.is_trap() && c.driver == Driver::Ai).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)));
                if let Some(c) = near {
                    let (a, gy) = (c.h + ang, world::ground_y(c.x, c.z));
                    self.sim.cam.target = Vector3::new(c.x, gy + 1.1, c.z);
                    self.sim.cam.pos = Vector3::new(c.x + a.sin() * dist, gy + h, c.z + a.cos() * dist);
                }
            }
            Photo::Bus(ang, dist, h) => {
                if let Some((cx, cz, ch)) = self.sim.bus().map(|c| (c.x, c.z, c.h)) {
                    let c = Pos { x: cx, z: cz };
                    let (a, gy) = (ch + ang, world::ground_y(c.x, c.z));
                    self.sim.cam.target = Vector3::new(c.x, gy + 1.4, c.z);
                    self.sim.cam.pos = Vector3::new(c.x + a.sin() * dist, gy + h, c.z + a.cos() * dist);
                }
            }
            Photo::Course(side, height) => {
                if let Some(i) = self.sim.nearest_course() {
                    let c = &self.sim.courses[i];
                    let (dog, hare) = (&c.dog, if c.hare_out { &c.hare } else { &c.dog });
                    // beside the line of the run, a little behind the dog, looking at the pair
                    let (ux, uz) = (c.spot.yaw.sin(), c.spot.yaw.cos());
                    let (mx, mz) = ((dog.x * 0.6 + hare.x * 0.4), (dog.z * 0.6 + hare.z * 0.4));
                    let (cx, cz) = (dog.x - uz * side - ux * 1.5, dog.z + ux * side - uz * 1.5);
                    self.sim.cam.pos = Vector3::new(cx, world::ground_y(cx, cz) + height, cz);
                    self.sim.cam.target = Vector3::new(mx, world::ground_y(mx, mz) + 0.45, mz);
                }
            }
            Photo::Aerial(h, back, bearing) => {
                let p = &self.sim.player;
                let gy = world::ground_y(p.x, p.z);
                // bearing 0 looks north (-z), 90 east
                let b = bearing.to_radians();
                self.sim.cam.target = Vector3::new(p.x, gy, p.z);
                self.sim.cam.pos = Vector3::new(p.x - b.sin() * back, gy + h, p.z + b.cos() * back);
            }
            Photo::Fixed(p, t) => {
                // heights are above the ground at each point, so shots keep working on hills
                self.sim.cam.pos = Vector3::new(p[0], p[1] + world::ground_y(p[0], p[2]), p[2]);
                self.sim.cam.target = Vector3::new(t[0], t[1] + world::ground_y(t[0], t[2]), t[2]);
            }
        }
        self.puppets.update(&mut self.sim, dt);
        // STORY HOOK: the story runs after the simulation: its people, its stages, its camera
        if js::active() {
            self.story.voice_level = js::voice_level();
            self.story.update(&mut self.sim, dt);
        }
        self.each_feature(|f, cx| f.after_story(cx));
        // MOVES HOOK: the view widens a little in a sprint (sim/moves.rs)
        self.sim.cam.fov = crate::story::director::GAME_FOV * if self.photo_off() { sim::moves::fov_scale(&self.sim.player) } else { 1.0 };
        if let (Some((p, t, fov)), Photo::Off) = (self.story.camera, self.photo) {
            self.sim.cam.pos = Vector3::new(p[0], p[1], p[2]);
            self.sim.cam.target = Vector3::new(t[0], t[1], t[2]);
            self.sim.cam.fov = fov;
        }
        self.render.story_unarmed = self.story.control;
        self.render.hour = self.hour;
        self.sim.hour = self.hour;
        self.render.sync(&mut self.scene, &mut self.sim, dt);
        for f in std::mem::take(&mut self.sim.fx) {
            match f {
                Fx::Sound { name, vol } => js::sfx(name, vol),
                Fx::Toast(s) => js::toast(&self.story.swap_hud(&s)),
                Fx::Big(a, b) => js::big(&a, &b),
                Fx::ClearBig => js::big("", ""),
                Fx::Hurt => js::hurt(),
                Fx::Explosion { .. } => {}
                _ => {}
            }
        }
        if self.sim.jobs.dirty {
            self.sim.jobs.dirty = false;
            // (BOXING HOOK, GANG HOOK: the ground he knows, his fair-fight record)
            js::save(&format!("{};{};{}", self.sim.save_string(), self.story.st.save(), self.sim.extra_save()));
        }
        self.hud_t -= real_dt;
        if self.hud_t <= 0.0 {
            self.hud_t = 0.05;
            self.hud();
        }
        self.audio();
        self.each_feature(|f, cx| f.frame(cx));
    }
}

pub(crate) mod commands;
#[cfg(test)]
mod tests;
