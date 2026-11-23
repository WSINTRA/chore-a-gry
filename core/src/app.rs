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

/// Where to stand to look at a named place: on the pavement (or verge) of the road in front of
/// it, and the heading that looks at it. (`place <name>`)
pub(crate) fn place_stand(want: &str) -> Option<(f32, f32, f32)> {
    let n = crate::roads::net();
    let k = n.place_index(want)?;
    let pl = &n.layout.places[k];
    let (front, face) = n.place_front(k);
    let p = match n.place_spot(k) {
        Some(sp) if crate::roads::dist(n.out(sp, 0.0), front) < 60.0 => n.pave(sp),
        _ => crate::roads::add(front, crate::roads::mul(face, 2.0)),
    };
    let look = if pl.half > 0.0 { [pl.x, pl.z] } else { front };
    Some((p[0], p[1], (look[0] - p[0]).atan2(look[1] - p[1])))
}

/// Where to stand on a named road: the pavement (or verge) half way along its longest
/// stretch, looking along it. (`street <name>`)
pub(crate) fn street_stand(want: &str) -> Option<(f32, f32, f32)> {
    let n = crate::roads::net();
    let e = *n.named_edges(want).first()?;
    let ed = &n.edges[e as usize];
    let sp = crate::roads::spots::Spot { e, s: (ed.ta + ed.len - ed.tb) * 0.5, side: 1.0 };
    let p = n.pave(sp);
    let d = n.lane_dir(sp);
    Some((p[0], p[1], d[0].atan2(d[1])))
}

/// Where to stand to look at the nearest thing of a kind the town puts up beside its roads,
/// within 2 km: `fingerpost`, `plate` (a street name plate), `stop` (the 12 Circular's flag),
/// `townsign`, `board` (a work board). (x, z, heading.)
pub(crate) fn sign_stand(x: f32, z: f32, what: &str) -> Option<(f32, f32, f32)> {
    use crate::roads::{add, dist, mul, sub, unit, P};
    let n = crate::roads::net();
    let mut cands: Vec<(P, P)> = vec![];
    match what {
        "fingerpost" | "plate" => {
            let mut nodes = vec![];
            n.nodes_near(x, z, 2000.0, |k| nodes.push(k));
            nodes.sort_by(|a, b| dist([n.nodes[*a as usize].x, n.nodes[*a as usize].z], [x, z]).total_cmp(&dist([n.nodes[*b as usize].x, n.nodes[*b as usize].z], [x, z])));
            for k in nodes {
                let c = [n.nodes[k as usize].x, n.nodes[k as usize].z];
                if cands.iter().any(|q| dist(c, [x, z]) > dist(q.0, [x, z]) + 40.0) {
                    break;
                }
                if what == "plate" {
                    for (p, f, _) in crate::town::plates_at(k) {
                        cands.push((p, f));
                    }
                } else if let Some((p, _)) = crate::town::fingerpost_at(k) {
                    cands.push((p, unit(sub(c, p))));
                }
            }
        }
        "stop" => {
            for b in crate::bus::stops() {
                let c = n.edges[b.spot.e as usize].class;
                let p = n.out(crate::roads::spots::Spot { s: b.spot.s + 3.6 * b.spot.side, ..b.spot }, c.half() + c.verge() + 0.5);
                cands.push((p, sub(n.out(b.spot, 0.0), n.out(b.spot, 1.0))));
            }
        }
        "townsign" => {
            for (p, f) in crate::town::town_signs() {
                cands.push((*p, *f));
            }
        }
        "board" => {
            for b in jobs::boards() {
                cands.push(([b.x, b.z], [-b.face.0, -b.face.1]));
            }
        }
        _ => {}
    }
    let (p, f) = cands.into_iter().filter(|q| dist(q.0, [x, z]) < 2000.0).min_by(|a, b| dist(a.0, [x, z]).total_cmp(&dist(b.0, [x, z])))?;
    let s = add(p, mul(unit(f), 2.6));
    Some((s[0], s[1], (p[0] - s[0]).atan2(p[1] - s[1])))
}

struct Pos {
    x: f32,
    z: f32,
}

/// Stands the player at a point facing a heading, out of any vehicle, with the cells round him
/// made at once (`place`, `street`, `goto`, `job board`).
fn stand(s: &mut Sim, x: f32, z: f32, h: f32) {
    if let Some(i) = s.player_car() {
        s.cars[i].driver = Driver::None;
        s.cars[i].hb = true;
    }
    s.player.car = None;
    s.player.rag = None;
    s.player.board = None;
    s.player.x = x;
    s.player.z = z;
    s.player.y = world::ground_y(x, z);
    s.player.heading = h;
    s.cam.yaw = h + std::f32::consts::PI;
    s.world.ensure(x, z, 10_000);
    s.absorb_fresh_cells();
}

/// Parks one of every vehicle and a row of characters next to the player, for looking at models.
fn lineup(sim: &mut Sim) {
    let (x, z) = (sim.player.x, sim.player.z);
    use sim::CarKind::*;
    for (k, kind) in [Hatch, Mini, Sedan, Sports, Jeep, Van, Police, Swat].into_iter().enumerate() {
        sim.spawn_car(kind, x - 14.0 + k as f32 * 4.2, z - 9.0, 0.5, sim::CAR_COLORS[(k * 5 + 3) % 12]);
    }
    // the ten townspeople, the two bobbies and the armed officer
    for k in 0..13 {
        let kind = if k < 10 { HKind::Ped } else if k < 12 { HKind::Cop } else { HKind::Swat };
        let i = sim.spawn_human(kind, x - 6.6 + k as f32 * 1.1, z - 4.0);
        sim.humans[i].look = k as u32;
    }
}

/// Every harness command `App::command` knows, by its first word. The harness passes these
/// through to the game (`PASS_THROUGH` in harness/hw.mjs) and harness/docs/*.md document each;
/// the test `the_command_list_agrees_with_the_harness_and_its_readme` keeps the three the same.
pub(crate) const COMMANDS: &[&str] = &[
    "tp", "face", "look", "speed", "seed", "time", "gfx", "orbit", "photo", "placecam", "aerial", "place", "street", "lineup", "spawn", "mount", "traffic", "bolt", "goto", "watch", "course", "ped", "heat", "knock", "rush", "hp", "cash", "weapon", "stealth", "gang", "prej", "job", "rep", "own", "progress", "cartp", "show", "burn", "ignite", "carhp", "act", "story",
];

/// Every field the shell's snapshot can carry (`App::snapshot_json` and the `*_snapshot`
/// functions it calls; some only at times, such as the `job_*` fields while a job is on); the
/// features list their own (`Feature::snapshot_keys`). The page adds the `radio_*` fields
/// itself. harness/docs/*.md document each (`gN_*` as `g0_*`); the test
/// `every_snapshot_field_is_listed_and_documented` checks both.
pub const SNAPSHOT_KEYS: &[&str] = &[
    // App::snapshot_json
    "t", "clock", "fps", "x", "y", "z", "heading", "speed", "phase", "hp", "armor", "cash", "weapon", "dead", "ragdoll", "in_car", "car_kmh", "car_hp", "car_upper", "heat", "cars", "humans", "cops", "props", "cells", "district", "prompt", "cam", "cam_yaw", "cam_pitch", "time_scale", "hour", "nodes", "place", "street",
    // Sim::jobs_snapshot
    "rep", "tier", "jobs_done", "owned", "upgrades", "at_board", "offers", "job_last", "job_last_pay", "job", "job_stage", "job_stages", "job_text", "job_tx", "job_tz", "job_dist", "job_left", "job_timer", "job_cond", "job_items", "job_blocked", "job_lent", "job_in_car", "job_place",
    // Sim::animals_snapshot
    "bus_dist", "bus_wait", "bus_stop", "on_trap", "gait", "wind", "bolting", "car_broken", "boarding", "traps", "trap_dist", "horses", "horses_loose", "horse_dist", "course", "course_runs", "course_gap", "hare_out", "dog_kmh",
    // story::Director::snapshot
    "story_scene", "story_stage", "story_stage_id", "story_n", "story_mode", "story_cut", "story_shot", "story_line", "story_text", "story_flags", "story_known", "story_words", "story_done", "story_control", "story_errors",
    // Sim::gang_snapshot
    "gang_threat", "gang_threat_f", "gang_turf", "gang_known", "gang_cars", "gang_car_dist", "gang_lads", "gang_lookouts", "gang_seen", "gang_backing", "gang_calls", "gang_last", "gang_front",
    // Sim::prej_snapshot
    "search", "searches", "search_found", "heat_points", "heat_bias", "shop", "shop_mode", "shop_standing", "shop_served", "shop_refused", "mayhem", "gazette", "has_gun",
    // Sim::stealth_snapshot (the guards' fields for the first four)
    "stealth", "guards", "guard_states", "guard_sus", "detect", "seen_by", "light", "crouch", "swim", "room", "indoor", "door_locked", "door_open", "item", "lighter", "lights_off", "fires", "dogs_free", "dogs_on", "alarm", "caught", "recaught", "escape", "swum", "noise", "heard_by", "alerted", "suspicious",
    "g0_state", "g0_sus", "g0_dist", "g0_lx", "g0_lz", "g0_cause", "g1_state", "g1_sus", "g1_dist", "g1_lx", "g1_lz", "g1_cause",
    "g2_state", "g2_sus", "g2_dist", "g2_lx", "g2_lz", "g2_cause", "g3_state", "g3_sus", "g3_dist", "g3_lx", "g3_lz", "g3_cause",
    // Sim::moves_snapshot
    "move", "stamina", "blown", "air_h", "jump_peak", "land", "on", "dodge", "roll_dist", "roll_side", "fov", "ahead",
];

impl App {
    /// Every harness command there is, by its first word: the shell's own (`COMMANDS`) and the
    /// features' (`Feature::commands`).
    pub(crate) fn commands(&self) -> Vec<&'static str> {
        COMMANDS.iter().copied().chain(self.features.iter().flat_map(|f| f.commands().iter().copied())).collect()
    }

    /// Runs one harness command (`commands`): a feature's goes to the feature. An unknown one
    /// logs an error, which fails a harness run.
    pub fn command(&mut self, line: &str) {
        let mut it = line.split_whitespace();
        let Some(name) = it.next() else { return };
        if let Some(f) = self.features.iter_mut().find(|f| f.commands().contains(&name)) {
            let args: Vec<&str> = line.split_whitespace().skip(1).collect();
            return f.command(&mut Cx { sim: &mut self.sim, hour: self.hour }, line, &args);
        }
        let a: Vec<f32> = it.clone().filter_map(|v| v.parse().ok()).collect();
        let word = it.next().unwrap_or("");
        let g = |i: usize, d: f32| a.get(i).copied().unwrap_or(d);
        let s = &mut self.sim;
        match name {
            "tp" if a.len() >= 2 => {
                if let Some(i) = s.player_car() {
                    s.cars[i].driver = Driver::None;
                    s.cars[i].hb = true;
                    s.cars[i].throttle = 0.0;
                }
                s.player.x = a[0];
                s.player.z = a[1];
                s.player.y = world::ground_y(a[0], a[1]);
                s.player.car = None;
                s.player.rag = None;
                s.player.board = None;
                if a.len() >= 3 {
                    s.player.heading = a[2];
                    s.cam.yaw = a[2] + std::f32::consts::PI;
                }
            }
            "face" => s.player.heading = g(0, 0.0),
            "look" => {
                s.cam.yaw = g(0, s.cam.yaw);
                s.cam.pitch = g(1, s.cam.pitch);
            }
            "speed" => self.time_scale = g(0, 1.0).clamp(0.0, 8.0),
            // `seed <n>`: every random choice from here on (traffic, dispatch, people, crowds,
            // fights, the gang, the animals, the effects) comes from this seed. The game opens on
            // `SEED` whatever happens, so a scenario only needs this to try other draws.
            "seed" => {
                let n = g(0, SEED as f32) as u32;
                s.rng = crate::math::Rng(n | 1);
                self.render.fx.reseed(n);
            }
            "time" => self.hour = g(0, DEFAULT_HOUR).rem_euclid(24.0),
            // renderer tuning, for the client to pick up (`gfx <name> <value>`; see webgpu/src/sky.rs)
            // (`fx_<name>` settings are the core's own: fire and smoke, `fx.rs`)
            "gfx" if !word.is_empty() => {
                if !self.render.fx.tune.set(word, g(0, 0.0)) {
                    self.gfx.push((word.to_string(), g(0, 0.0)));
                }
            }
            "orbit" => self.photo = if word == "off" { Photo::Off } else { Photo::Orbit(g(0, 0.0).to_radians(), g(1, 3.0), g(2, 1.5), g(3, 1.1)) },
            "photo" => self.photo = if a.len() >= 6 { Photo::Fixed([a[0], a[1], a[2]], [a[3], a[4], a[5]]) } else { Photo::Off },
            // `placecam <deg> <dist> <cam height> <target height> <name>`: a fixed camera on a named
            // place: `deg` round from straight out of its front (anticlockwise on the map, so 90
            // is on your right as you face it), `dist` from its middle, looking at its middle;
            // the player is stood in front of it so that it is loaded
            "placecam" if a.len() >= 4 => {
                let want = line.split_whitespace().skip(5).collect::<Vec<_>>().join(" ").to_lowercase();
                let n = crate::roads::net();
                if let (Some(k), Some((x, z, h))) = (n.place_index(&want), place_stand(&want)) {
                    stand(s, x, z, h);
                    let pl = &n.layout.places[k];
                    let (f, t) = (a[0].to_radians(), pl.face);
                    let d = [t[0] * f.cos() + t[1] * f.sin(), t[1] * f.cos() - t[0] * f.sin()];
                    self.photo = Photo::Fixed([pl.x + d[0] * a[1], a[2], pl.z + d[1] * a[1]], [pl.x, a[3], pl.z]);
                }
            }
            // `aerial <height> [back] [bearing]`: a high camera over the player; `aerial off`
            "aerial" => self.photo = if word == "off" || a.is_empty() { Photo::Off } else { Photo::Aerial(a[0], g(1, a[0] * 0.6), g(2, 0.0)) },
            // `place <name>`: stand in front of a named place (any part of its name), facing it;
            // `street <name>`: on the pavement half way along a named road, looking along it
            "place" | "street" => {
                let want = line[name.len()..].trim().to_lowercase();
                let found = if name == "place" { place_stand(&want) } else { street_stand(&want) };
                if let Some((x, z, h)) = found {
                    stand(s, x, z, h);
                }
            }
            "lineup" => lineup(s),
            "spawn" if word == "bus" => {
                let (x, z) = (s.player.x, s.player.z);
                s.bus_before_stop(x, z);
            }
            "spawn" => {
                use sim::CarKind::*;
                let kind = match word {
                    "hatch" => Hatch,
                    "mini" => Mini,
                    "sedan" => Sedan,
                    "sports" => Sports,
                    "jeep" => Jeep,
                    "van" => Van,
                    "police" => Police,
                    "swat" => Swat,
                    "trap" => Trap,
                    _ => return js::error(&format!("unknown vehicle: \"{line}\"")),
                };
                let (h, x, z) = (s.player.heading, s.player.x, s.player.z);
                // a trap takes a coat (0 piebald, 1 bay, 2 skewbald, 3 grey) and stands square across
                let (col, yaw) = if kind == Trap { (g(0, 0.0) as u32, h + std::f32::consts::FRAC_PI_2) } else { (sim::CAR_COLORS[(s.cars.len() * 5 + 3) % 12], h + 1.2) };
                s.spawn_car(kind, x + h.sin() * 5.0, z + h.cos() * 5.0, yaw, col);
            }
            // horses, traps and coursing (see harness/docs/animals.md)
            "mount" => s.mount_nearest(),
            "traffic" => {
                if word == "trap" {
                    for _ in 0..(g(0, 1.0) as usize).clamp(1, 6) {
                        s.spawn_npc_trap();
                    }
                }
            }
            "bolt" => {
                if let Some(i) = s.player_car() {
                    s.cars[i].bolt = g(0, 3.0);
                }
            }
            // MOVES: `goto wall [height] [back]`: stand `back` m (3.4) out from the face of the
            // nearest wall about `height` m (0.95, a garden wall) high, square to it, the follow
            // camera behind him so that W walks at it
            "goto" if word == "wall" => {
                let (x, z) = (s.player.x, s.player.z);
                if let Some((x, z, h)) = s.wall_stand(x, z, g(0, 0.95), g(1, 3.4)) {
                    stand(s, x, z, h);
                    s.cam.yaw = h;
                }
            }
            // MOVES: `goto open [r]`: the nearest flat open ground, nothing within `r` m (8)
            "goto" if word == "open" => {
                let (x, z, h) = (s.player.x, s.player.z, s.player.heading);
                if let Some((x, z)) = s.open_stand(x, z, g(0, 8.0)) {
                    stand(s, x, z, h);
                    s.cam.yaw = h;
                }
            }
            "goto" if matches!(word, "fingerpost" | "plate" | "stop" | "townsign" | "board") => {
                if let Some((x, z, h)) = sign_stand(s.player.x, s.player.z, word) {
                    stand(s, x, z, h);
                }
            }
            "goto" => {
                if let Some((x, z, h)) = s.find_place(word) {
                    if let Some(i) = s.player_car() {
                        s.cars[i].driver = Driver::None;
                        s.cars[i].hb = true;
                    }
                    s.player.car = None;
                    s.player.rag = None;
                    s.player.board = None;
                    s.player.x = x;
                    s.player.z = z;
                    s.player.y = world::ground_y(x, z);
                    s.player.heading = h;
                    s.cam.yaw = h;
                    s.world.ensure(x, z, 10_000);
                    s.absorb_fresh_cells();
                    if word == "course" {
                        // now the field exists: stand a few steps off the men, facing them
                        if let Some(i) = s.nearest_course() {
                            let c = &s.courses[i];
                            let (x, z) = c.world(-3.2, 4.2);
                            let h = (c.spot.x - x).atan2(c.spot.z - z);
                            s.player.x = x;
                            s.player.z = z;
                            s.player.y = world::ground_y(x, z);
                            s.player.heading = h;
                            s.cam.yaw = h;
                        }
                    }
                }
            }
            "watch" => {
                self.photo = match word {
                    "trap" => Photo::Trap(g(0, 70.0).to_radians(), g(1, 8.0), g(2, 2.0)),
                    "bus" => Photo::Bus(g(0, 150.0).to_radians(), g(1, 12.0), g(2, 4.0)),
                    _ => Photo::Off,
                }
            }

            "course" => {
                if let Some(i) = s.nearest_course() {
                    match word {
                        "cam" => self.photo = Photo::Course(g(0, 7.0), g(1, 1.3)),
                        _ => s.courses[i].start(),
                    }
                }
            }
            "ped" => {
                let kind = match word {
                    "cop" => HKind::Cop,
                    "swat" => HKind::Swat,
                    _ => HKind::Ped,
                };
                let (h, x, z) = (s.player.heading, s.player.x, s.player.z);
                // side by side, so that several can be put down and looked at together
                let across = ((s.humans.len() % 7) as f32 - 3.0) * 0.85;
                let i = s.spawn_human(kind, x + h.sin() * 3.0 + h.cos() * across, z + h.cos() * 3.0 - h.sin() * across);
                s.humans[i].look = g(0, 0.0) as u32;
                // `ped cast <name>`: one of the story's people with a model of their own
                if word == "cast" {
                    let name = line.split_whitespace().nth(2).unwrap_or("");
                    s.humans[i].look = crate::sim::NAMED_LOOK | crate::meshgen::CAST_MODELS.iter().position(|n| *n == name).unwrap_or(0) as u32;
                }
            }
            "heat" => s.crime(0.0, g(0, 1.0) as u8),
            "knock" => {
                s.player.kx = g(0, 4.0);
                s.player.kz = g(1, 0.0);
                s.player.vy = g(2, 3.0);
                s.knock_player(1.5);
            }
            // MOVES: `rush <dist> <speed> [kind]`: a driverless car `dist` m in front of the player,
            // coming straight at him at `speed` m/s (for dodging it)
            "rush" => {
                let (h, x, z, d, v) = (s.player.heading, s.player.x, s.player.z, g(0, 18.0), g(1, 12.0));
                let id = s.spawn_car(sim::CarKind::Hatch, x + h.sin() * d, z + h.cos() * d, h + std::f32::consts::PI, 0x1f6a6a);
                if let Some(i) = s.car_index(id) {
                    let c = &mut s.cars[i];
                    c.hb = false;
                    // a touch of throttle keeps it coming (nobody is at the wheel to lift off)
                    c.throttle = 0.25;
                    c.vx = -h.sin() * v;
                    c.vz = -h.cos() * v;
                }
            }
            "hp" => s.player.hp = g(0, 100.0),
            "cash" => s.player.cash = g(0, 0.0) as i64,
            "weapon" => s.hand_gun(g(0, 0.0) as usize),
            // BOXING HOOK, GANG HOOK, PREJUDICE HOOK: `box ...`, `gang ...`, `prej ...` (harness/docs/)
            // STEALTH HOOK: `stealth cam <lx> <ly> <lz> <tx> <ty> <tz>`: a fixed camera in the
            // warehouse's frame (heights above the ground); the rest is `Sim::stealth_command`
            "stealth" if word == "cam" && a.len() >= 6 => {
                let (px, pz) = crate::docks::world(a[0], a[2]);
                let (tx, tz) = crate::docks::world(a[3], a[5]);
                self.photo = Photo::Fixed([px, a[1], pz], [tx, a[4], tz]);
            }
            "stealth" => {
                let args: Vec<&str> = line.split_whitespace().skip(1).collect();
                s.stealth_command(&args);
            }
            "gang" | "prej" => {
                let args: Vec<&str> = line.split_whitespace().skip(1).collect();
                match name {
                    "gang" => s.gang_command(&args),
                    _ => s.prej_command(&args),
                }
            }
            // jobs and progression (see jobs.rs)
            "job" => {
                let arg = it.next().unwrap_or("");
                match word {
                    "start" => {
                        if let Some(kind) = jobs::JobKind::from_key(arg) {
                            s.job_start(kind, g(0, 1.0) as u32, None);
                        }
                    }
                    "goto" => s.job_goto(),
                    "approach" => s.job_approach(g(0, 130.0)),
                    "cancel" => s.job_cancel(),
                    // `job board`: the nearest board; `job board camp`: the wagon's; `job board
                    // <name>`: the board of the named place (any part of its name)
                    "board" => {
                        let rest = line.splitn(3, ' ').nth(2).unwrap_or("").trim().to_lowercase();
                        let named = (!rest.is_empty() && rest != "camp").then(|| jobs::boards().iter().find(|b| !b.camp && b.name.to_lowercase().contains(&rest))).flatten();
                        let (x, z, f) = match named {
                            Some(b) => (b.stand().0, b.stand().1, b.face),
                            None if arg == "camp" => (jobs::CAMP_BOARD.0, jobs::CAMP_BOARD.1 - 1.5, (0.0, 1.0)),
                            None => {
                                let (x, z) = s.nearest_board();
                                let b = jobs::boards().iter().find(|b| (b.stand().0 - x).abs() < 0.01 && (b.stand().1 - z).abs() < 0.01);
                                (x, z, b.map_or((0.0, 1.0), |b| b.face))
                            }
                        };
                        if let Some(i) = s.player_car() {
                            s.cars[i].driver = Driver::None;
                            s.cars[i].hb = true;
                        }
                        stand(s, x, z, f.0.atan2(f.1));
                    }
                    "timer" => {
                        if let Some(j) = s.jobs.active.as_mut() {
                            j.timer = Some(g(0, 5.0));
                        }
                    }
                    _ => {}
                }
            }
            "rep" => s.jobs.rep = g(0, 0.0) as i32,
            "own" => s.grant(word),
            "progress" => match word {
                "reset" => s.reset_progress(),
                "save" => s.jobs.dirty = true,
                _ => {}
            },
            // `cartp <x> <z> [heading]`; `cartp lane <x> <z> <heading>`: onto the middle of the
            // lane nearest the point that goes the way of the heading
            "cartp" if a.len() >= 2 => {
                let (mut x, mut z, mut h) = (a[0], a[1], a.get(2).copied());
                if word == "lane" {
                    let n = crate::roads::net();
                    let want = g(2, 0.0);
                    // the nearest stretch of road running the heading's way (or against it)
                    let (wx, wz) = (want.sin(), want.cos());
                    let mut best: Option<(f32, u32, f32)> = None;
                    n.segs_near(x, z, 80.0, |e, k| {
                        let ed = &n.edges[e as usize];
                        let (pa, pb) = (ed.pts[k as usize], ed.pts[k as usize + 1]);
                        let d = crate::roads::unit(crate::roads::sub(pb, pa));
                        if !ed.class.traffic() || (d[0] * wx + d[1] * wz).abs() < 0.6 {
                            return;
                        }
                        let (dist, t) = crate::roads::seg_dist([x, z], pa, pb);
                        if dist < 80.0 && best.map_or(true, |b| dist < b.0) {
                            best = Some((dist, e, ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * t));
                        }
                    });
                    if let Some((_, e, s0)) = best {
                        let ed = &n.edges[e as usize];
                        let d = ed.at(s0).1;
                        let fwd = ed.oneway || d[0] * wx + d[1] * wz >= 0.0;
                        let (p, hd) = n.lane(e, s0, fwd);
                        (x, z, h) = (p[0], p[1], Some(hd));
                    }
                }
                if let Some(i) = s.player_car() {
                    let c = &mut s.cars[i];
                    c.x = x;
                    c.z = z;
                    c.h = h.unwrap_or(c.h);
                    c.vx = 0.0;
                    c.vz = 0.0;
                    c.upper = false;
                    s.cam.yaw = c.h;
                }
            }
            // hold parked cars' doors open and their wheels on lock, to look at them: `show 1 0.8`, `show off`
            "show" => self.render.show = if word == "off" { None } else { Some((g(0, 1.0), g(1, 0.0))) },
            // burn out the nearest vehicle that nobody is in
            "burn" => {
                let (x, z) = (s.player.x, s.player.z);
                if let Some(c) = s.cars.iter_mut().filter(|c| c.driver == Driver::None && !c.is_trap()).min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z))) {
                    c.wreck = true;
                    c.hp = 0.0;
                    // burnt out a good while ago: a last thread of smoke
                    c.wreck_t = crate::fx::COLD_WRECK;
                }
            }
            // FIRE: set the nearest vehicle that nobody is in alight (it burns, goes up, burns out
            // and smoulders: fx.rs); `ignite <x> <z>` the one nearest that point
            "ignite" => {
                let (x, z) = if a.len() >= 2 { (a[0], a[1]) } else { (s.player.x, s.player.z) };
                if let Some(c) = s.cars.iter_mut().filter(|c| c.driver == Driver::None && !c.is_trap() && !c.wreck && c.burn < 0.0).min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z))) {
                    c.hp = 0.0;
                    c.burn = crate::fx::FUSE;
                }
            }
            "carhp" => {
                if let Some(i) = s.player_car() {
                    s.cars[i].hp = g(0, 100.0);
                }
            }
            // STORY HOOK: `story start <scene>`, `story skip` ... (core/src/story.rs, harness/docs/story.md)
            // the face, gestures and hands of a figure, for close-ups (`gesture::Puppets`)
            "act" => self.puppets.command(s, line),
            "story" => {
                let args: Vec<&str> = line.split_whitespace().skip(1).collect();
                crate::story::command(&mut self.story, s, &args);
            }
            // a name the game does not know, or one of the above without the numbers it needs:
            // the harness fails the run (it fails any run that logs an error)
            _ if self.commands().contains(&name) => js::error(&format!("harness command without the arguments it needs: \"{line}\"")),
            _ => js::error(&format!("unknown harness command: \"{line}\"")),
        }
    }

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
            "{{\"t\":{:.2},\"clock\":{:.3},\"fps\":{:.0},\"x\":{:.2},\"y\":{:.2},\"z\":{:.2},\"heading\":{:.3},\"speed\":{:.2},\"phase\":{:.2},\"hp\":{:.0},\"armor\":{:.0},\"cash\":{},\"weapon\":{},\"dead\":{},\"ragdoll\":{},\"in_car\":{},\"car_kmh\":{:.0},\"car_hp\":{:.0},\"car_upper\":{},\"heat\":{},\"cars\":{},\"humans\":{},\"cops\":{},\"props\":{},\"cells\":{},\"district\":\"{}\",\"prompt\":\"{}\",\"cam\":[{:.2},{:.2},{:.2}],\"cam_yaw\":{:.3},\"cam_pitch\":{:.3},\"time_scale\":{},\"hour\":{:.2},\"nodes\":{},\"place\":\"{}\",\"street\":\"{}\"{}{}{}{}}}",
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
            s.jobs_snapshot(),
            s.animals_snapshot(),
            // GANG HOOK, PREJUDICE HOOK: their snapshot fields ride on the story's; then the
            // features'
            format!("{}{}{}{}{}", self.story.snapshot(), self.features.iter().map(|f| f.snapshot(s, &self.story)).collect::<String>(), s.gang_snapshot(), s.prej_snapshot(), s.stealth_snapshot()),
            s.moves_snapshot(),
        );
        o
    }

    /// What the page is told every 20th of a second: the HUD, the job panel, the fight panel.
    fn hud(&mut self) {
        js::hud(&self.hud_json());
        let s = &self.sim;
        // STORY HOOK: the Romanes words the player knows take the place of the English ones
        js::job(&self.story.swap_hud(&s.jobs_json()));
        // BOXING HOOK, GANG HOOK, PREJUDICE HOOK: the fight panel, Mallone's threat and ground,
        // the search, the Gazette (`hw.fight` in executor-wasm/main.js)
        let mut page = Page::default();
        self.each_feature(|f, cx| f.hud(cx, &mut page));
        let s = &mut self.sim;
        let fight = page.panel("fight");
        fight.fields(&s.gang_json()).fields(&s.prej_json()).str("gazette", crate::prejudice::HEADLINES[s.prej.headline()]).raw("stealth", &s.stealth_json());
        js::fight(&fight.done());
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
        let mut features = crate::feature::all();
        debug_assert!(
            features.iter().enumerate().all(|(i, f)| features[..i].iter().all(|g| g.name() != f.name()) && f.commands().iter().all(|c| !COMMANDS.contains(c)) && f.snapshot_keys().iter().all(|k| !SNAPSHOT_KEYS.contains(k))),
            "two features of one name, or a feature's command or snapshot field the shell's too"
        );
        for f in &mut features {
            f.start(&mut Cx { sim: &mut sim, hour: DEFAULT_HOUR });
        }
        js::key_table(&js::keys_json());
        App { sim, render, scene, keys: 0, pressed: 0, mdx: 0.0, mdy: 0.0, wheel: 0, hud_t: 0.0, time_scale: 1.0, hour: DEFAULT_HOUR, gfx: vec![], photo: Photo::Off, snap_t: 0.0, wall_t: 0.0, frames: 0, fps: 0.0, fixed_step: js::fixed_step(), clock: 0.0, story, puppets: Default::default(), features }
    }

    /// Runs `f` on every feature with what they may reach.
    fn each_feature(&mut self, mut f: impl FnMut(&mut dyn Feature, &mut Cx)) {
        let mut cx = Cx { sim: &mut self.sim, hour: self.hour };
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
        // PREJUDICE HOOK: what the story says has happened, for the Gazette and the shopkeepers;
        // a scene that has the player is left alone by the constable
        {
            let (st, p) = (&self.story.st, &mut self.sim.prej);
            p.released = st.done.contains("01-out");
            p.fought = st.flags.contains("crossing.fought");
            p.fair_won = st.flags.contains("fair.won");
            p.estate = st.standing.get("estate").copied().unwrap_or(0);
            p.hold = self.story.active();
            if p.clock > 0.0 {
                self.hour = (self.hour + p.clock).rem_euclid(24.0);
                p.clock = 0.0;
            }
        }
        for o in std::mem::take(&mut self.story.out) {
            use crate::story::director::Out;
            match o {
                Out::Hour(h) => self.hour = h.rem_euclid(24.0),
                Out::Clock(h) => self.hour = (self.hour + h).rem_euclid(24.0),
                Out::Voice(id) => js::voice(&id),
                Out::Music(f) => js::music(&f),
                Out::Sound(n) => js::sfx(n, 0.8),
            }
        }
        // MOVES HOOK: the view widens a little in a sprint (sim/moves.rs)
        self.sim.cam.fov = crate::story::director::GAME_FOV * if self.photo_off() { sim::moves::fov_scale(&self.sim.player) } else { 1.0 };
        if let (Some((p, t, fov)), Photo::Off) = (self.story.camera, self.photo) {
            self.sim.cam.pos = Vector3::new(p[0], p[1], p[2]);
            self.sim.cam.target = Vector3::new(t[0], t[1], t[2]);
            self.sim.cam.fov = fov;
        }
        if let Some(u) = self.story.ui(&self.sim) {
            js::story(&u);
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

#[cfg(test)]
mod tests {
    use crate::sun::sun_at;
    use super::*;

    #[test]
    fn default_hour_puts_the_sun_where_the_painted_sky_has_it() {
        let (a, b) = (sun_at(DEFAULT_HOUR), crate::tex::sun_dir());
        let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        assert!(dot.acos().to_degrees() < 2.0, "sun {a:?} is {} degrees from {b:?}", dot.acos().to_degrees());
        // up at noon, down at midnight, setting in the evening
        assert!(sun_at(12.0)[1] > 0.8 && sun_at(0.0)[1] < -0.1);
        assert!(sun_at(20.0)[1] > 0.0 && sun_at(21.5)[1] < 0.0);
    }

    /// The snapshot without `fps`, the one field that follows the wall clock.
    fn without_fps(s: &str) -> String {
        let a = s.find("\"fps\":").expect("fps in the snapshot");
        let b = a + s[a..].find(',').unwrap();
        format!("{}{}", &s[..a], &s[b + 1..])
    }

    /// Fixed-step mode: the same frames give the same game, whatever the frames really took.
    #[test]
    fn fixed_step_runs_the_same_whatever_the_frame_rate() {
        let run = |dts: &[f32]| {
            let mut a = App::new(Caps::FULL);
            a.fixed_step = true;
            for k in 0..240 {
                // he walks for two seconds, then sprints
                a.keys = js::K_W | if k >= 120 { js::K_SHIFT } else { 0 };
                a.frame(dts[k % dts.len()]);
            }
            without_fps(&a.snapshot_json())
        };
        let steady = run(&[1.0 / 60.0]);
        let ragged = run(&[0.004, 0.05, 0.033, 0.1, 0.011]);
        assert_eq!(steady, ragged);
        assert!(steady.starts_with("{\"t\":4.00,"), "four seconds of game time in 240 frames: {steady}");
    }

    const HW_MJS: &str = include_str!("../../harness/hw.mjs");

    /// The harness's reference, one file per subsystem (`harness/docs/*.md`): (file, text).
    fn harness_docs() -> Vec<(String, String)> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../harness/docs");
        let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
            .expect("harness/docs")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "md"))
            .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).unwrap()))
            .collect();
        out.sort();
        assert!(out.len() >= 5, "harness/docs has only {} files", out.len());
        out
    }

    /// The sections headed `head` (`## Commands`, `## Snapshot fields`) of every file of
    /// harness/docs, each to the next `## `.
    fn docs_sections(head: &str) -> String {
        let mut all = String::new();
        for (name, text) in harness_docs() {
            let a = text.find(&format!("\n{head}\n")).unwrap_or_else(|| panic!("no \"{head}\" in harness/docs/{name}"));
            let s = &text[a + 1..];
            all.push_str(&s[..s[1..].find("\n## ").map_or(s.len(), |e| e + 1)]);
            all.push('\n');
        }
        all
    }

    /// The command list, hw.mjs's `PASS_THROUGH` and the tables of game commands in
    /// harness/docs name the same commands, and every one of them has an arm in `App::command`.
    #[test]
    fn the_command_list_agrees_with_the_harness_and_its_readme() {
        use std::collections::BTreeSet;
        let all = App::new(Caps::FULL).commands();
        let ours: BTreeSet<&str> = all.iter().copied().collect();
        assert_eq!(ours.len(), all.len(), "a command is in COMMANDS, or a feature's, twice");
        let pt = HW_MJS.split("PASS_THROUGH = new Set([").nth(1).expect("PASS_THROUGH in hw.mjs");
        let pt: BTreeSet<&str> = pt[..pt.find("])").unwrap()].split(',').map(|w| w.trim().trim_matches('\'')).filter(|w| !w.is_empty()).collect();
        assert_eq!(ours, pt, "the commands (COMMANDS in core/src/app.rs and the features') and PASS_THROUGH (harness/hw.mjs) differ");
        let table = docs_sections("## Commands");
        let doc: BTreeSet<&str> = table
            .lines()
            .filter_map(|l| l.strip_prefix("| `"))
            .map(|l| &l[..l.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(l.len())])
            .collect();
        assert_eq!(ours, doc, "the commands (COMMANDS in core/src/app.rs and the features') and the game commands in harness/docs/*.md differ");
        let src = include_str!("app.rs");
        for c in COMMANDS {
            let q = format!("\"{c}\"");
            assert!([" =>", " if ", " |"].iter().any(|t| src.contains(&format!("{q}{t}"))) || src.contains(&format!("| {q}")), "no arm for `{c}` in App::command");
        }
    }

    /// The top-level field names of a snapshot.
    fn snapshot_fields(json: &str) -> Vec<String> {
        let (mut out, mut depth, mut in_str, mut esc, mut start, mut key) = (vec![], 0, false, false, 0, false);
        for (i, c) in json.char_indices() {
            if in_str {
                if esc {
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    in_str = false;
                    if key {
                        out.push(json[start..i].to_string());
                    }
                }
                continue;
            }
            match c {
                '"' => {
                    in_str = true;
                    start = i + 1;
                    // a key is a string right after `{` or `,` at the top level
                    let before = json[..i].trim_end().chars().last();
                    key = depth == 1 && matches!(before, Some('{') | Some(','));
                }
                '{' | '[' => depth += 1,
                '}' | ']' => depth -= 1,
                _ => {}
            }
        }
        out
    }

    /// Every field a snapshot carries is in `SNAPSHOT_KEYS`, every one of those turns up in
    /// some snapshot, and harness/docs/*.md document each.
    #[test]
    fn every_snapshot_field_is_listed_and_documented() {
        use std::collections::BTreeSet;
        let mut a = App::new(Caps::FULL);
        let all: Vec<&str> = SNAPSHOT_KEYS.iter().copied().chain(a.features.iter().flat_map(|f| f.snapshot_keys().iter().copied())).collect();
        let listed: BTreeSet<&str> = all.iter().copied().collect();
        assert_eq!(listed.len(), all.len(), "a field is in SNAPSHOT_KEYS, or a feature's, twice");
        a.fixed_step = true;
        let mut seen = BTreeSet::new();
        let look = |a: &App, seen: &mut BTreeSet<String>| {
            for k in snapshot_fields(&a.snapshot_json()) {
                assert!(listed.contains(k.as_str()), "the snapshot field `{k}` is not in SNAPSHOT_KEYS");
                seen.insert(k);
            }
        };
        look(&a, &mut seen);
        // a job on, men squared up to him, held in the warehouse with its guards about
        for c in ["job start tarmac 2", "box spar brawler 1", "box lock", "stealth captive"] {
            a.command(c);
            for _ in 0..30 {
                a.frame(FIXED_DT);
            }
            look(&a, &mut seen);
        }
        let never: Vec<&str> = all.iter().copied().filter(|k| !seen.contains(*k)).collect();
        assert!(never.is_empty(), "in SNAPSHOT_KEYS but in no snapshot: {never:?}");
        // documented: a snapshot section of harness/docs names each (the guards' fields as `g0_*`)
        let text = docs_sections("## Snapshot fields");
        let doc: BTreeSet<&str> = text
            .split('`')
            .skip(1)
            .step_by(2)
            .flat_map(|t| t.split_whitespace())
            .map(|w| w.trim_end_matches("[3]"))
            .collect();
        for k in &all {
            let k0 = match k.as_bytes() {
                [b'g', b'0'..=b'3', b'_', ..] => format!("g0{}", &k[2..]),
                _ => k.to_string(),
            };
            assert!(doc.contains(k0.as_str()), "the snapshot field `{k}` is not documented in harness/docs/*.md");
        }
    }

    /// Every HUD field executor-wasm/main.js reads (`h.<name>` in `hw.hud`) is one the game
    /// writes, in a car and on foot, and no field is read by position.
    #[test]
    fn the_page_reads_the_hud_by_names_it_has() {
        let js = include_str!("../../executor-wasm/main.js");
        let body = js.split("  hud: (s) => {").nth(1).expect("hw.hud in main.js");
        let body = &body[..body.find("\n  },").unwrap()];
        assert!(!body.contains("f["), "main.js reads the HUD by position");
        // `h.name`, not `Math.max`
        let read: std::collections::BTreeSet<&str> = body
            .match_indices("h.")
            .filter(|(i, _)| *i == 0 || !body[..*i].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.'))
            .map(|(i, _)| &body[i + 2..])
            .map(|t| &t[..t.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(t.len())])
            .collect();
        assert!(read.len() > 10, "found only {read:?}");
        let mut a = App::new(Caps::FULL);
        for k in 0..2 {
            let json = a.hud_json();
            let fields = snapshot_fields(&json);
            assert!(json.starts_with('{') && json.ends_with('}'), "{json}");
            for f in &read {
                assert!(fields.iter().any(|x| x == f), "main.js reads the HUD's `{f}`, which the game does not write: {json}");
            }
            if k == 0 {
                a.command("mount");
            }
        }
    }

    /// A hash of the snapshot (without `fps`) and of where every vehicle and person is.
    fn state_hash(a: &App) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut eat = |b: &[u8]| {
            for x in b {
                h = (h ^ *x as u64).wrapping_mul(0x0100_0000_01b3);
            }
        };
        eat(without_fps(&a.snapshot_json()).as_bytes());
        for c in &a.sim.cars {
            for v in [c.x, c.z, c.h] {
                eat(&v.to_bits().to_le_bytes());
            }
        }
        for p in &a.sim.humans {
            for v in [p.x, p.z] {
                eat(&v.to_bits().to_le_bytes());
            }
        }
        h
    }

    /// A call to the page with the top-level fields of its JSON object, if it is one, in order
    /// of their text.
    fn sorted_fields(line: &str) -> String {
        let Some(at) = line.find(" {").filter(|_| line.ends_with('}')) else { return line.to_string() };
        let body = &line[at + 2..line.len() - 1];
        let (mut parts, mut depth, mut in_str, mut esc, mut from) = (vec![], 0, false, false, 0);
        for (i, c) in body.char_indices() {
            match c {
                _ if esc => esc = false,
                '\\' if in_str => esc = true,
                '"' => in_str = !in_str,
                '{' | '[' if !in_str => depth += 1,
                '}' | ']' if !in_str => depth -= 1,
                ',' if !in_str && depth == 0 => {
                    parts.push(&body[from..i]);
                    from = i + 1;
                }
                _ => {}
            }
        }
        parts.push(&body[from..]);
        parts.sort();
        format!("{} {{{}}}", &line[..at], parts.join(","))
    }

    /// Everything the game tells the page and the harness (the snapshot without `fps`, the HUD,
    /// the panels, the radio, sounds, toasts, saves, the story's page), over a run that wakes
    /// every feature, as one hash. It pins what the app shell sends while its features move
    /// onto `feature::Feature` (AGILE.md, epic 9); App::new's calls count as the first frame's.
    /// Set `TOLD_GOLDEN` to print the hash, and
    /// `TOLD_DUMP=<file>` to write what was told, a call a line, to compare two versions.
    #[test]
    fn what_the_page_is_told_is_as_it_was() {
        const GOLDEN: u64 = 0x1fefd4169a147bd3;
        js::record(true);
        let mut a = App::new(Caps::FULL);
        a.fixed_step = true;
        // (frame, command): a pub door at night for the radio, a job, a fight squared up, the
        // gang and the constable, a motor, the warehouse, the moves, a scene of the story
        let script: &[(usize, &str)] = &[
            (0, "time 21"),
            (0, "place drovers"),
            (40, "job start tarmac 2"),
            (90, "box spar brawler 1"),
            (100, "box lock"),
            (160, "gang threat 3"),
            (165, "gang lookout"),
            (200, "prej search"),
            (260, "job cancel"),
            (262, "mount"),
            (330, "tp -40 -44 0"),
            (340, "stealth captive"),
            (420, "stealth noise run"),
            (460, "stealth off"),
            (470, "goto open"),
            (530, "story start 01-out"),
            (580, "story skip"),
        ];
        let mut lines = vec![];
        for f in 0..640 {
            for (_, c) in script.iter().filter(|s| s.0 == f) {
                a.command(c);
            }
            a.keys = match f {
                262..=320 => js::K_W,
                470..=500 => js::K_W | js::K_SHIFT,
                501..=505 => js::K_SPACE,
                _ => 0,
            };
            a.pressed = if f == 510 { js::K_ROLL_L } else { 0 };
            a.frame(FIXED_DT);
            // (in which order the page hears of things within a frame does not matter to it)
            // nor in which order an object's fields come
            let mut frame: Vec<String> = js::told().into_iter().map(|l| if l.starts_with("snapshot ") { without_fps(&l) } else { l }).map(|l| sorted_fields(&l)).collect();
            frame.sort();
            lines.extend(frame);
        }
        js::record(false);
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for b in lines.iter().flat_map(|l| l.bytes().chain([b'\n'])) {
            h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
        if let Ok(f) = std::env::var("TOLD_DUMP") {
            std::fs::write(f, lines.join("\n")).unwrap();
        }
        if std::env::var("TOLD_GOLDEN").is_ok() {
            println!("const GOLDEN: u64 = 0x{h:016x}; ({} calls)", lines.len());
        }
        for want in ["radioList ", "radio 0 0.", "job {", "fight {", "story {", "keyTable "] {
            assert!(lines.iter().any(|l| l.starts_with(want)), "nothing told as `{want}`");
        }
        assert_eq!(h, GOLDEN, "the page and the harness are told something else (TOLD_DUMP writes it out)");
    }

    /// Seeded randomness: 600 frames from the same seed come out the same, traffic, the
    /// police sent after him and the people about included; another seed does not.
    #[test]
    fn the_same_seed_gives_the_same_game() {
        let run = |seed: u32| {
            let mut a = App::new(Caps::FULL);
            a.fixed_step = true;
            a.command(&format!("seed {seed}"));
            a.command("heat 2");
            for k in 0..600 {
                a.keys = if k < 300 { js::K_W } else { js::K_D | js::K_SHIFT };
                a.frame(0.02);
            }
            state_hash(&a)
        };
        let first = run(7);
        assert_eq!(first, run(7), "the same seed, a different game");
        assert_ne!(first, run(8), "the seed changes nothing");
    }
}
