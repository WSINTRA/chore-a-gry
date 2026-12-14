//! The game as both clients run it: the simulation, the renderer that poses the scene
//! description, the bridge to the page (input, HUD, audio, saved progress) and the play-test
//! harness's commands and snapshot. A client makes an `App`, calls `frame` once per displayed
//! frame, then draws `scene` from `camera()`.
use crate::footing::{self, Asker, Hint};
use crate::feature::{Cx, Feature, Page};
use crate::gfx::{Camera, Scene};
use crate::sim::{Driver, Fx, HKind, Input, Known, Sim, self};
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
use photo::Photo;

pub struct App {
    /// (The clients see the game only through `scene`, `camera` and the fields below.)
    pub(crate) sim: Sim,
    pub(crate) render: render::Render,
    pub scene: Scene,
    /// Input gathered by the client itself, should one have its own window events; the page's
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
    /// The time of day moving on by itself (`daytime.rs`; `clock` command).
    pub(crate) day: crate::daytime::DayClock,
    /// `gfx <name> <value>` commands waiting for the client to take them.
    pub gfx: Vec<(String, f32)>,
    /// Camera override: Orbit(angle from the player's facing, distance, camera height, target height)
    /// or Fixed(position, target).
    photo: Photo,
    snap_t: f32,
    /// wall-clock seconds since the last snapshot, for `fps`
    wall_t: f32,
    frames: u32,
    pub(crate) fps: f32,
    /// Fixed-step mode (the harness's `?auto=test`): every `frame` advances exactly `FIXED_DT`
    /// of game time, whatever `real_dt` is, so that a run does not depend on the frame rate.
    /// Only `fps` still follows the wall clock. Off in normal play.
    pub(crate) fixed_step: bool,
    /// The cloud on The Quarry's top and the rain after it (`weather::Cap`; harness `cap`).
    pub(crate) cap: crate::weather::Cap,
    /// The game clock: seconds of frames the game has run while it was active, not slowed or
    /// stopped by `speed`. The harness's `wait`, `until` and the other timed steps count it
    /// (snapshot field `clock`), so that with `fixed_step` a scenario does not depend on the
    /// frame rate.
    pub(crate) clock: f64,
    /// STORY HOOK: the story director (core/src/story/).
    pub(crate) story: crate::story::Director,
    /// Figures the harness is making act (`act ...`).
    pub(crate) puppets: crate::puppets::Puppets,
    /// The last person put down by the harness's `ped` (`watch ped` follows them).
    pub(crate) last_ped: Option<u32>,
    /// How near the picture is taken to his head, metres: this frame, and the least since the
    /// start or the harness's `camhead` (-1 none: in a vehicle, or a harness or story camera).
    pub(crate) cam_head: (f32, f32),
    /// The features wired in through `feature::Feature` (`app::features::all`).
    features: crate::feature::Features,
}


/// The named place the player is at, if any: the nearest within 60 m of its middle (or, for a
/// site larger than the usual 64 m, Beck Lane Ground's, its half side and 28 m: the road in
/// front of it).
pub(crate) fn place_at(x: f32, z: f32) -> Option<&'static str> {
    let lay = &crate::roads::net().layout;
    lay.places.iter().filter(|l| l.kind != crate::town::WAYSIDE).map(|l| (l, (l.x - x).hypot(l.z - z))).filter(|q| q.1 < 60.0f32.max(q.0.half + 28.0)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0.name.as_str())
}

/// Every field the shell's snapshot can carry (`App::snapshot_json` and the `*_snapshot`
/// functions it calls; some only at times, such as the `job_*` fields while a job is on); the
/// features list their own (`Feature::snapshot_keys`). The page adds the `radio_*` fields
/// itself. harness/docs/*.md document each (`gN_*` as `g0_*`); the test
/// `every_snapshot_field_is_listed_and_documented` checks both.
/// Metres a second to miles an hour: what the player is shown (the sim stays metric).
pub const MPH: f32 = 3600.0 / 1609.344;

pub const SNAPSHOT_KEYS: &[&str] = &[
    // App::snapshot_json
    "t", "clock", "fps", "x", "y", "z", "heading", "speed", "phase", "hp", "armor", "cash", "weapon", "dead",
    "ragdoll", "in_car", "car_kmh", "car_mph", "car_hp", "car_upper", "car_y", "car_tilt", "car_wet", "heat",
    "cars", "humans", "humans_in_walls", "in_wall", "cops", "props", "cells", "district", "prompt", "cam",
    "cam_yaw", "cam_pitch", "time_scale", "hour", "nodes", "place", "street",
    // the time of day moving on (`daytime.rs`): running, held this frame, how fast, the watch's
    // reading and the days' hint under it
    "clock_run", "clock_held", "clock_speed", "clock_min", "clock_text", "day_hint", "lamps_on",
    // the cars left at the kerb (`sim/parking.rs`)
    "parked", "parked_wrecks", "car_parked", "parked_seen", "cars_gone_in_sight",
    // anything that came, went or jumped near the camera in view (`sim/pops.rs`)
    "pops", "pop_last", "people_pops",
    // faces (`face.rs`, read through `Render::mouths`): the player's jaw, and the widest other;
    // the gap between the middles of his lips, and of whoever else is speaking (mm, -1 nobody)
    "mouth", "mouth_other", "lips", "lips_other",
    // App::ground_snapshot: the ground everything stands on is the ground drawn
    "ground_rescues", "ground_rescue", "far_gap", "cam_ground", "hoof_sink",
    // App::cam_head_snapshot: how near the picture is taken to his head, now and at the least
    "cam_head", "cam_head_min",
    // App::horsebox_snapshot: the nearest horsebox's ramp, the horses in a box, their hooves on a ramp
    "ramp", "boxed", "ramp_frames", "ramp_sink", "ramp_float",
    // App::board_snapshot: how far into vehicles he went getting in and out the last time (`sim/doors.rs`)
    "board_in", "board_out", "board_by",
    // App::police_snapshot: the police cars after him, how long they still know where he is, cash
    // lying about to be picked up
    "chasers", "heat_told", "cash_drops",
    // App::blend_snapshot: the snap measure of the posing (`render/blend.rs`, harness/docs/blend.md)
    // App::animq_snapshot: the movement-quality probe (`render/animq.rs`, harness/docs/animq.md)
    "aq",
    "snap_max", "snap_joint", "snap_over", "snap_frames", "snap_now", "snap_npc", "snap_npc_joint", "snap_npc_over", "blends", "blend_cause", "blend_held", "blend_on", "drawn_off", "drawn_turn", "screen_edge", "rules_off",
    // animals::Animals::snapshot
    "bus_dist", "bus_wait", "bus_stop", "on_trap", "gait", "wind", "bolting", "car_broken", "boarding", "traps",
    "trap_dist", "horses", "horses_loose", "horse_dist", "horses_near", "trap_pops", "course", "course_runs",
    "course_gap", "hare_out", "dog_kmh", "riding", "ride_ai", "ride_m", "ride_hold", "ride_last", "ride_bark",
    "rides", "sheep", "sheep_dist", "sheep_walking", "sheep_alert", "sheep_off",
    // Render::pickglow_snapshot: the pickups' glow after dark, how dark it is for it, how many glow
    "pickup_glow", "pickups_lit",
];

impl App {
    /// Where the client puts its camera for this frame's `scene`: the follow camera, a harness
    /// camera or a story shot, whichever `frame` chose.
    pub fn camera(&self) -> Camera {
        let c = self.sim.shot();
        Camera { pos: c.pos, target: c.target, fov: c.fov }
    }

    /// How far the far map reaches, 80 m cells each way from its middle: 24 (1.9 km) unless a
    /// client asks for less for its quality preset (between 14 and 24; built again if it changes).
    pub fn set_far_reach(&mut self, cells: i32) {
        self.render.set_far_reach(cells)
    }

    /// No harness camera is set (`orbit`, `photo` ...): the follow camera is in use.
    fn photo_off(&self) -> bool {
        matches!(self.photo, Photo::Off)
    }

    fn snapshot(&self) {
        js::snapshot(&self.snapshot_json());
    }

    /// The ground (harness/docs/game.md): how often the safety net under it caught something and
    /// the last it did (`sim/rescue.rs`); how far the far map's ground under the player or his
    /// vehicle stands above the ground drawn close to (under 0: it lies beneath it; `render::far`,
    /// `ground::far_drop`); how far the follow camera is above the ground where it is; the
    /// deepest a hoof in the shafts has been under it.
    fn ground_snapshot(&self) -> String {
        let s = &self.sim;
        let (x, z) = (s.posing().him.x, s.posing().him.z);
        format!(
            ",\"ground_rescues\":{},\"ground_rescue\":\"{}\",\"far_gap\":{:.2},\"cam_ground\":{:.2},\"hoof_sink\":{:.2}",
            s.rescues.count,
            s.rescues.last,
            crate::roads::ground::far_y(x, z, crate::render::FAR_SINK) - crate::roads::ground::land(x, z),
            s.shot().pos.y - world::ground_y(s.shot().pos.x, s.shot().pos.z),
            self.render.hoof_sink,
        )
    }

    /// How near the picture is taken to the middle of his head (`Sim::head`), metres: this
    /// frame, and the least since the start or `camhead` (-1 none yet: in a vehicle, or a
    /// harness or story camera has the picture).
    fn cam_head_snapshot(&self) -> String {
        format!(",\"cam_head\":{:.2},\"cam_head_min\":{:.2}", self.cam_head.0, self.cam_head.1)
    }

    /// The horseboxes (`sim/horsebox.rs`, harness/docs/game.md): how far the ramp of the nearest
    /// to the player is let down (0 up, 1 on the ground; -1 none about), the horses stood in a
    /// box's stall, and the hooves of horses on a ramp let down since the start: the frames there
    /// were any, the deepest one has been into the ramp, and the most the lowest of a horse's
    /// hooves on it stood off it (metres).
    fn horsebox_snapshot(&self) -> String {
        let s = &self.sim;
        let (x, z) = (s.posing().him.x, s.posing().him.z);
        let ramp = s.cars().iter().filter(|c| c.kind == crate::sim::CarKind::Horsebox).min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z))).map_or(-1.0, |c| c.tip);
        let r = self.render.ramp_hooves;
        format!(
            ",\"ramp\":{:.2},\"boxed\":{},\"ramp_frames\":{},\"ramp_sink\":{:.3},\"ramp_float\":{:.3}",
            ramp,
            crate::animals::of(s).horses.iter().filter(|h| h.boxed.is_some()).count(),
            r.0,
            r.1,
            r.2,
        )
    }

    /// The police's answer to him (harness/docs/game.md): their cars after him now, the seconds
    /// they still know where he is without seeing him (a reported crime), and the cash lying
    /// about to be picked up.
    fn police_snapshot(&self) -> String {
        let s = &self.sim;
        let chasers = s.cars().iter().filter(|c| c.kind.is_cop() && !c.wreck && c.ai.as_ref().is_some_and(|a| a.chase)).count();
        let drops = s.pickups.iter().filter(|p| p.kind == crate::sim::PickKind::Cash && p.tag == 0).count();
        format!(",\"chasers\":{},\"heat_told\":{:.1},\"cash_drops\":{}", chasers, s.heat.told, drops)
    }

    /// Getting in and out (`sim/doors.rs`, harness/docs/game.md): how far his body went into the
    /// vehicle the last time he got in, on his way to its door; into it where he was put the
    /// last time he got out; into any other vehicle on his way to the door (metres, past how far
    /// he is at the door or step itself).
    fn board_snapshot(&self) -> String {
        let t = self.sim.posing().him.through;
        format!(",\"board_in\":{:.3},\"board_out\":{:.3},\"board_by\":{:.3}", t.walk, t.out, t.by)
    }

    /// The snap measure of the posing since `snap reset` (harness/docs/blend.md): the worst turn
    /// of one of the player's major joints in a frame (degrees, at 60 frames a second, punches
    /// and rolls left out), which joint, the frames over the threshold and those measured, this
    /// frame's worst; the same for the people near the camera; the player's inertial blends.
    fn blend_snapshot(&self) -> String {
        let (p, n) = (&self.render.snap, &self.render.snap_npc);
        format!(
            ",\"snap_max\":{:.1},\"snap_joint\":\"{}\",\"snap_over\":{},\"snap_frames\":{},\"snap_now\":{:.1},\
                \"snap_npc\":{:.1},\"snap_npc_joint\":\"{}\",\"snap_npc_over\":{},\"blends\":{},\
                \"blend_cause\":\"{}\",\"blend_held\":{},\"blend_on\":{},\"drawn_off\":{:.3},\"drawn_turn\":{:.1},\
                \"screen_edge\":{:.2},\"rules_off\":\"{}\"",
            p.worst, p.joint, p.over, p.frames, p.now, n.worst, n.joint, n.over, self.render.player_blends().0, self.render.player_blends().1, self.render.player_blends().2, render::blend::on(), self.render.drift.off, self.render.drift.turn, self.render.drift.edge, crate::compare::off_names()
        )
    }

    /// The movement-quality probe's field (harness/docs/animq.md): 0 while it is off (`animq
    /// 0`, the default); on, this frame's figures as drawn (`Render::animq`), the keys held and
    /// what the numbers of a figure are (`animq::LAYOUT`).
    fn animq_snapshot(&self) -> String {
        if !crate::render::animq::on() {
            return ",\"aq\":0".to_string();
        }
        let a = self.render.animq(&self.scene, &self.sim);
        format!(",\"aq\":{{\"keys\":{},\"dt\":{:.6},\"layout\":\"{}\",{}", self.keys | js::keys(), FIXED_DT * self.time_scale, crate::render::animq::LAYOUT, &a[1..])
    }

    /// The snapshot the harness asserts on, as JSON (harness/docs/*.md, "Snapshot fields").
    pub(crate) fn snapshot_json(&self) -> String {
        let s = &self.sim;
        let p = s.posing().him;
        let car = s.his_car();
        let mut o = String::with_capacity(512);
        let _ = write!(
            o,
            "{{\"t\":{:.2},\"clock\":{:.3},\"fps\":{:.0},\"x\":{:.2},\"y\":{:.2},\"z\":{:.2},\"heading\":{:.3},\
                \"speed\":{:.2},\"phase\":{:.2},\"hp\":{:.0},\"armor\":{:.0},\"cash\":{},\"weapon\":{},\"dead\":{},\
                \"ragdoll\":{},\"in_car\":{},\"car_kmh\":{:.0},\"car_mph\":{:.0},\"car_hp\":{:.0},\"car_upper\":{},\
                \"car_y\":{:.2},\"car_tilt\":{:.1},\"car_wet\":{:.2},\"heat\":{},\"cars\":{},\"humans\":{},\
                \"humans_in_walls\":{},\"in_wall\":\"{}\",\"cops\":{},\"props\":{},\"cells\":{},\"district\":\"{}\",\
                \"prompt\":\"{}\",\"cam\":[{:.2},{:.2},{:.2}],\"cam_yaw\":{:.3},\"cam_pitch\":{:.3},\
                \"time_scale\":{},\"hour\":{:.2},\"nodes\":{},\"place\":\"{}\",\"street\":\"{}\",\"parked\":{},\
                \"parked_wrecks\":{},\"car_parked\":{},\"parked_seen\":{},\"cars_gone_in_sight\":{},\"pops\":{},\
                \"pop_last\":\"{}\",\"people_pops\":{},\"mouth\":{:.2},\"mouth_other\":{:.2},\"lips\":{:.2},\
                \"lips_other\":{:.2},\"clock_run\":{},\"clock_held\":{},\"clock_speed\":{},\"clock_min\":{},\
                \"clock_text\":\"{}\",\"day_hint\":\"{}\",\"lamps_on\":{}{}{}{}{}}}",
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
            car.map_or(0.0, |c| c.speed() * MPH),
            car.map_or(0.0, |c| c.hp),
            car.is_some_and(|c| c.upper),
            car.map_or(0.0, |c| c.y()),
            car.map_or(0.0, |c| c.footing().normal().y.clamp(-1.0, 1.0).acos().to_degrees()),
            car.map_or(0.0, |c| crate::roads::ground::water_y(c.x, c.z).map_or(0.0, |w| (w - c.y()).max(0.0))),
            s.heat.level,
            s.posing().vehicles.len(),
            s.posing().people.len(),
            s.in_walls().count(),
            s.in_walls().next().map_or(String::new(), |h| format!("{} {:.1},{:.1}", s.who(h), h.x, h.z)),
            s.posing().people.iter().filter(|h| h.kind != HKind::Ped).count(),
            s.props.len(),
            s.world().cells.len(),
            s.district,
            s.prompt,
            s.shot().pos.x,
            s.shot().pos.y,
            s.shot().pos.z,
            s.looks().yaw,
            s.looks().pitch,
            self.time_scale,
            self.hour,
            self.scene.len(),
            place_at(p.x, p.z).unwrap_or("").replace('"', "'"),
            world::street_at(p.x, p.z).unwrap_or("").replace('"', "'"),
            s.parking.counts(s.posing().vehicles).0,
            s.parking.counts(s.posing().vehicles).1,
            car.is_some_and(|c| c.kerb),
            s.posing().vehicles.iter().filter(|c| c.kerb && c.asleep && s.in_sight(c.x, c.z, c.kind.spec().len * 0.5)).count(),
            s.parking.gone_in_sight,
            s.pops.n,
            s.pops.last,
            s.pops.people,
            self.render.mouths().0,
            self.render.mouths().1,
            self.render.mouths().2,
            self.render.mouths().3,
            self.day.running,
            self.day.held,
            self.day.speed,
            self.day.minutes,
            crate::daytime::clock_text(self.hour),
            self.story.day_hint().unwrap_or(""),
            crate::daytime::lamps_on(self.hour),
            self.ground_snapshot() + &self.cam_head_snapshot() + &self.horsebox_snapshot() + &self.board_snapshot() + &self.police_snapshot() + &self.animq_snapshot() + &self.render.pickglow_snapshot(),
            self.blend_snapshot(),
            crate::animals::of(s).snapshot(s) + &crate::ride::snapshot(s),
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
        let p = s.posing().him;
        let car = s.his_car();
        // (what he has in his hands: its name and the rounds left, -1 for his fists)
        let (weapon, ammo) = if crate::fight::of(s).fists { ("Fists", -1) } else { (crate::sim::WEAPONS[p.weapon].name, p.ammo[p.weapon]) };
        let mut o = String::with_capacity(512);
        let _ = write!(
            o,
            "{{\"level\":{},\"cool\":{},\"cash\":{},\"weapon\":{},\"ammo\":{},\"hp\":{:.0},\"armor\":{:.0},\"in_car\":{},\"mph\":{:.0},\"car_hp\":{:.0},\"prompt\":{},\"district\":{},\"x\":{:.1},\"z\":{:.1},\"heading\":{:.3},\"blips\":[",
            s.heat.level,
            s.heat.level > 0 && s.heat.unseen > 1.5,
            p.cash,
            crate::json::string(weapon),
            ammo,
            p.hp,
            p.armor,
            car.is_some(),
            // the speedo, in mph as a 1998 British car's was (the sim runs in m/s)
            car.map_or(0.0, |c| c.speed() * MPH),
            car.map_or(0.0, |c| (c.hp / c.kind.spec().hp * 100.0).max(0.0)),
            // (no F prompt while a cut scene or a conversation has him: F moves the talk on; nor
            // "Enter vehicle" once it is learnt: `firsts::shown`)
            crate::json::string(&if self.story.control { String::new() } else { self.story.swap_hud(crate::firsts::shown(s, s.prompt)) }),
            crate::json::string(&s.district.to_string()),
            p.x,
            p.z,
            p.heading,
        );
        // the map's blips: [kind, x, z]
        let mut blip = |k: &str, x: f32, z: f32| {
            let _ = write!(o, "{}[\"{k}\",{x:.0},{z:.0}]", if o.ends_with('[') { "" } else { "," });
        };
        for c in s.posing().vehicles {
            if crate::gang::of(s).motor(c.id) == 1 && !c.wreck {
                // GANG HOOK: one of Mallone's motors
                blip("g", c.x, c.z);
            } else if c.kind.is_cop() && !c.wreck && c.driver == Driver::Ai {
                blip("c", c.x, c.z);
            } else if c.driver == Driver::None && !c.wreck && !c.asleep && (c.x - p.x).abs() < 110.0 && (c.z - p.z).abs() < 110.0 {
                // (not the cars still at the kerb: the terraces would be solid with them)
                blip("v", c.x, c.z);
            }
        }
        for h in s.posing().people {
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
            "],\"street\":{},\"stamina\":{:.3},\"blown\":{},\"clock\":{},\"dayhint\":{}}}",
            crate::json::string(world::street_at(p.x, p.z).unwrap_or("")),
            // (with the reins of a trap, the cob's wind: `compare::Rule::Wind`)
            match (s.his_car(), p.car.is_some()) {
                (Some(c), _) if c.kind == sim::CarKind::Trap && c.driver == Driver::Player && crate::compare::on(crate::compare::Rule::Wind) => c.wind,
                (_, true) => 1.0,
                _ => p.moves.stamina,
            },
            match s.his_car() {
                Some(c) if c.kind == sim::CarKind::Trap && c.driver == Driver::Player && crate::compare::on(crate::compare::Rule::Wind) => c.blown,
                _ => p.moves.blown,
            },
            // the time of day, as his watch has it, and what the evening or the small hours want
            // of him (`daytime.rs`, `days.rs`); neither in a conversation (its choices want the room)
            crate::json::string(&if self.story.control { String::new() } else { crate::daytime::clock_text(self.hour) }),
            crate::json::string(&if self.story.control { String::new() } else { self.story.swap_hud(self.story.day_hint().unwrap_or("")) }),
        );
        o
    }

    fn audio(&mut self) {
        let s = &self.sim;
        let p = s.posing().him;
        let car = s.his_car();
        let mut siren = 0.0f32;
        if s.heat.level > 0 {
            for c in s.posing().vehicles {
                if c.kind.is_cop() && c.driver == Driver::Ai && !c.wreck {
                    let d = (c.x - p.x).hypot(c.z - p.z);
                    siren = siren.max((1.0 - d / 160.0).max(0.0));
                }
            }
        }
        let heli = if s.heli.active { (1.0 - (s.heli.x - p.x).hypot(s.heli.z - p.z) / 200.0).max(0.0) } else { 0.0 };
        // (a bike has a two-stroke of its own: `scramblers.rs`)
        // (FARM HOOK: so have the tractor and the quad: `farmyard.rs`)
        let motor = car.filter(|c| c.kind.motor_car());
        js::audio(motor.is_some() as u8 as f32, motor.map_or(0.0, |c| c.fwd()), siren, heli, s.skid, s.heat.level as f32);
        // hooves and iron tyres: the trap being driven, or else the nearest one going by
        let trap = match car.filter(|c| c.is_trap()) {
            Some(c) => Some((c.fwd().abs(), 1.0)),
            None => s.posing().vehicles.iter().filter(|c| c.is_trap()).map(|c| (c.fwd().abs(), (1.0 - (c.x - p.x).hypot(c.z - p.z) / 55.0).max(0.0).powi(2) * 0.8)).max_by(|a, b| (a.1 * a.0.min(1.0)).total_cmp(&(b.1 * b.0.min(1.0)))),
        };
        let (v, vol) = trap.unwrap_or((0.0, 0.0));
        js::hooves(v, vol);
    }
}


impl App {
    /// Builds the world round the player's start. On the web, reads saved progress and the
    /// `?tp=` start override from the page.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut scene = Scene::new();
        let render = render::Render::new(&mut scene);
        let mut sim = Sim::with(SEED, &systems::ALL);
        // (the frame builds the tiles, one at a time: `frame`)
        sim.tiles_each_step = 0;
        let saved = js::load();
        sim.load_progress(&saved);
        sim.extra_load(&saved);
        // STORY HOOK: the story's own part of the save; a fresh game opens on the first scene
        // when the page allows it (not under the harness), a reload begins the scene it was in
        // again at the stage it was on (`director/resume.rs`; from its beginning if it cannot)
        let mut story = crate::story::Director::new(&saved);
        story.autostart = saved.is_empty() && js::dbg(6) > 0.5;
        if let Some(id) = story.st.scene.clone() {
            story.resume(&mut sim.cued(), &id);
        }
        if js::dbg(0) > 0.5 {
            sim.rig().him.x = js::dbg(1);
            sim.rig().him.z = js::dbg(2);
            sim.rig().him.y = footing::at(sim.him().x, sim.him().z, Asker::Walker, Hint::NONE).y;
            sim.look_along(js::dbg(3));
            sim.rig().him.heading = js::dbg(3) + std::f32::consts::PI;
            // every cell round the new start is made now, as `Sim::new` does for the usual one,
            // so the first frame drawn is complete and nothing arrives a cell a frame after it
            sim.make_town_at(sim.him().x, sim.him().z);
            if js::dbg(4) > 0.5 {
                lineup(&mut sim);
            }
        }
        js::places(&crate::town::map_json());
        let (mut features, mut hour) = (features::all(), DEFAULT_HOUR);
        // the dev menu's switches (`?dev=1`, executor-wasm/dev.js): last, so that its
        // invulnerability tops him up after everything else this frame
        features.push(Box::new(crate::dev::Dev::default()));
        debug_assert!(
            features.iter().enumerate().all(|(i, f)| features[..i].iter().all(|g| g.name() != f.name()) && f.commands().iter().all(|c| !COMMANDS.contains(c)) && f.snapshot_keys().iter().all(|k| !SNAPSHOT_KEYS.contains(k))),
            "two features of one name, or a feature's command or snapshot field the shell's too"
        );
        for f in &mut features {
            f.start(&mut Cx::new(&mut sim, &mut story, &mut hour));
        }
        js::key_table(&js::keys_json());
        // the hour the game was saved at (a scene it was in sets its own when it starts again)
        if let Some(h) = crate::daytime::saved_hour(&saved) {
            hour = h;
        }
        // (under the harness the clock starts stopped: `clock run` sets it going)
        let fixed_step = js::fixed_step();
        let day = crate::daytime::DayClock { running: !fixed_step, ..Default::default() };
        let app = App {
            sim, render, scene, keys: 0, pressed: 0, mdx: 0.0, mdy: 0.0, wheel: 0, hud_t: 0.0, time_scale: 1.0,
            hour, day, gfx: vec![], photo: Photo::Off, snap_t: 0.0, wall_t: 0.0, frames: 0, fps: 0.0, fixed_step,
            cap: Default::default(), clock: 0.0, story, puppets: Default::default(), last_ped: None, cam_head: (-1.0, -1.0), features
        };
        let names: Vec<String> = app.commands().iter().map(|c| format!("\"{c}\"")).collect();
        js::commands(&format!("[{}]", names.join(",")));
        app
    }

    /// Runs `f` on every feature with what they may reach.
    fn each_feature(&mut self, mut f: impl FnMut(&mut dyn Feature, &mut Cx)) {
        let mut cx = Cx::new(&mut self.sim, &mut self.story, &mut self.hour);
        for feat in &mut self.features {
            f(feat.as_mut(), &mut cx);
        }
    }

    /// One displayed frame: harness commands, input, the simulation (sub-stepped), camera
    /// overrides, posing the scene, and everything the page is told (sounds, HUD, snapshot).
    pub fn frame(&mut self, real_dt: f32) {
        // the frame-time overlay's timings (`?perf=1`; nothing when it is off)
        let mut probe = perf::Probe::start(&self.render);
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
        let (mut inp, pressed) = self.read_input();
        // STORY HOOK: a cut scene or a conversation takes the controls
        self.story.input(&mut inp, pressed);
        // (a feature whose state is its own takes its key here: `Feature::input`)
        self.each_feature(|f, cx| f.input(cx, &mut inp));
        if self.story.control {
            inp.roll = 0;
        }
        // BOXING HOOK: the hit-pause. A blow that landed clean holds the picture for a frame or
        // two (`Boxing::hitstop`, seconds of game time: in fixed-step mode exactly that many
        // frames, and under `speed` as much longer as everything else): the world is not
        // stepped and nothing in it moves, while the page, the story and the sound go on
        let frozen = crate::fight::of(&self.sim).hitstop > 0.0 && dt > 0.0;
        if frozen {
            // (what is left of it under a frame's worth is not held another frame)
            let left = crate::fight::of(&self.sim).hitstop - dt;
            crate::fight::mine(&mut self.sim).hitstop = if left < dt * 0.25 { 0.0 } else { left };
        }
        let dt_world = if frozen { 0.0 } else { dt };
        if js::active() && dt > 0.0 && !frozen {
            self.step_world(inp, dt);
        }
        self.harness_camera();
        self.puppets.update(&mut self.sim, dt_world);
        // STORY HOOK: the story runs after the simulation: its people, its stages, its camera
        if js::active() {
            // (where the page is in the take of the line being spoken: the mouth follows it; with
            // no line being spoken, the last take still, so that a dip waits for it to finish)
            let take = self.story.speaking_take().unwrap_or_else(|| std::mem::take(&mut self.story.voice.0));
            let pos = if take.is_empty() { -1.0 } else { js::voice_pos(&take) };
            self.story.voice = (take, pos);
            self.story.update(&mut self.sim.cued(), dt);
        }
        // the time of day moves on, unless the page is not in play (paused, a menu, loading),
        // the world is held, or the story holds it (`Director::holds_clock`); a scene's hour set
        // this frame (`after_story`) comes after it
        self.day.held = !js::active() || dt_world <= 0.0 || self.story.holds_clock();
        let was = self.hour;
        self.hour = self.day.advance(self.hour, dt_world);
        if self.hour.floor() != was.floor() {
            // (saved on the hour)
            self.sim.progress.stale();
        }
        self.each_feature(|f, cx| f.after_story(cx));
        // MOVES HOOK: the view widens a little in a sprint (sim/moves.rs)
        let lens = crate::story::director::GAME_FOV * if self.photo_off() { sim::moves::fov_scale(self.sim.posing().him) } else { 1.0 };
        // (the picture as the step and the harness's camera left it, through play's lens; a
        // scene's shot, if one is held and no photo mode is, has it instead)
        let mut shot = sim::Shot { fov: lens, ..self.sim.shot() };
        if let (Some((p, t, fov)), Photo::Off) = (self.story.camera, self.photo) {
            shot = sim::Shot { pos: Vector3::new(p[0], p[1], p[2]), target: Vector3::new(t[0], t[1], t[2]), fov };
        }
        self.sim.frame(shot);
        // (what this frame shows is what "in sight" means until the next: `Sim::in_sight`)
        self.sim.view = Some((self.sim.shot().pos, self.sim.shot().target, self.sim.shot().fov));
        // (how near the picture is to his head, when it is play's own)
        self.cam_head.0 = match self.sim.head() {
            Some(h) if self.photo_off() && self.story.camera.is_none() => (self.sim.shot().pos - h).norm(),
            _ => -1.0,
        };
        if self.cam_head.0 >= 0.0 && (self.cam_head.1 < 0.0 || self.cam_head.0 < self.cam_head.1) {
            self.cam_head.1 = self.cam_head.0;
        }
        self.render.story_unarmed = self.story.control;
        self.render.varder_show = self.story.varder_shown();
        self.render.hand_back();
        for f in &mut self.features {
            f.pose(&mut self.render.handed);
        }
        self.render.hour = self.hour;
        self.sim.hour = self.hour;
        if let Some(p) = &mut probe {
            p.posing(&self.sim);
        }
        self.render.sync(&mut self.scene, &mut self.sim, dt_world);
        if let Some(p) = probe {
            p.end(&self.render);
        }
        // the cap on The Quarry, and the rain that follows it
        if let Some(rain) = self.cap.step(dt_world, self.hour, self.clock, !self.fixed_step) {
            self.gfx.push(("rain".to_string(), rain));
        }
        for h in &crate::roads::net().layout.hills {
            let top = [h.c[0], crate::world::ground_y(h.c[0], h.c[1]), h.c[1]];
            self.cap.sprites(top, self.clock as f32, &mut self.scene.sprites);
        }
        self.tell_page(real_dt);
        self.each_feature(|f, cx| f.frame(cx));
    }

    /// The frame's input, and the keys pressed since the last frame: what the page and the
    /// harness have of keys, a controller's sticks, the mouse and the wheel.
    fn read_input(&mut self) -> (Input, u32) {
        let keys = self.keys | js::keys();
        let pressed = std::mem::take(&mut self.pressed) | js::pressed();
        let has = |b: u32| keys & b != 0;
        let mut inp = Input {
            // the keys' -1/0/1 and a controller's analogue stick or triggers (js::axis), together
            fwd: (has(js::K_W) as i32 as f32 - has(js::K_S) as i32 as f32 + js::axis(js::AXIS_FWD)).clamp(-1.0, 1.0),
            strafe: (has(js::K_D) as i32 as f32 - has(js::K_A) as i32 as f32 + js::axis(js::AXIS_STRAFE)).clamp(-1.0, 1.0),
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
        (inp, pressed)
    }

    /// The simulation stepped through a frame of `dt` seconds, with the frame's input.
    fn step_world(&mut self, inp: Input, dt: f32) {
        // one new tile a frame however many steps the frame takes (and however long it
        // took: counted in tiles, never in time, so that what the page is told is the same
        // on every machine), those ahead of him first (`Sim::stream_tiles`)
        self.sim.stream_tiles(1);
        // sub-step so fast objects cannot tunnel through thin obstacles on slow frames
        let n =((dt * 75.0).ceil() as usize).clamp(1, 4);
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

    /// What the page is told at the end of a frame: the sounds and toasts of the simulation's
    /// effects, the game to save, the HUD (every 0.05 s) and the audio.
    fn tell_page(&mut self, real_dt: f32) {
        for f in self.sim.take_shown() {
            match f {
                Fx::Sound { name, vol } => js::sfx(name, vol),
                Fx::SoundAt { name, vol, pan } => js::sfx_at(name, vol, pan),
                // (a new word's toast gives its meaning in English: not swapped for the word itself)
                Fx::Toast(s) if s.starts_with(crate::story::director::NEW_WORD) => js::toast(&s),
                Fx::Toast(s) => js::toast(&self.story.swap_hud(&s)),
                Fx::Big(a, b) => js::big(&a, &b),
                Fx::ClearBig => js::big("", ""),
                Fx::Hurt => js::hurt(),
                Fx::Explosion { .. } => {}
                _ => {}
            }
        }
        if self.sim.progress.due() {
            // (BOXING HOOK, GANG HOOK: the ground he knows, his fair-fight record)
            // (and where he is in the story, in words, for the title screen: FT4)
            js::save(&format!("{};{};{};hr={:.3}{}", self.sim.save_string(), self.story.st.save(), self.sim.extra_save(), self.hour, self.story.save_note()));
        }
        self.hud_t -= real_dt;
        if self.hud_t <= 0.0 {
            self.hud_t = 0.05;
            self.hud();
        }
        self.audio();
    }
}

pub(crate) mod commands;
mod features;
pub(crate) mod perf;
mod photo;
pub(crate) mod systems;
#[cfg(test)]
mod tests;
