//! The shell's own harness commands (`App::command`, `COMMANDS`; harness/docs/game.md and the
//! others): placing the player and the camera, time, vehicles and people, fire. A feature's
//! commands go to the feature (`feature::Feature::commands`).
use crate::footing::{self, Asker, Hint};
use super::*;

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
            for b in crate::sim::bus::stops() {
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

/// Parks one of every vehicle and a row of characters next to the player, for looking at models.
pub(super) fn lineup(sim: &mut Sim) {
    let (x, z) = (sim.him().x, sim.him().z);
    use sim::CarKind::*;
    for (k, kind) in [Hatch, Mini, Sedan, Sports, Jeep, Van, Police, Swat].into_iter().enumerate() {
        sim.spawn_car(kind, x - 14.0 + k as f32 * 4.2, z - 9.0, 0.5, sim::CAR_COLORS[(k * 5 + 3) % 12]);
    }
    // the ten townspeople, the two bobbies and the armed officer
    for k in 0..13 {
        let kind = if k < 10 { HKind::Ped } else if k < 12 { HKind::Cop } else { HKind::Swat };
        let i = sim.spawn_human(kind, x - 6.6 + k as f32 * 1.1, z - 4.0);
        sim.rig().people[i].look = kind.wear(k as u32);
    }
}

/// Cobs stood in a row beside the player, side on: `cobs` one of every coat with the markings
/// each has always had, `cobs marks [coat]` one coat (a bay unless given) in eight markings.
pub(super) fn cobs(sim: &mut Sim, word: &str, coat: u8) {
    use crate::coats::{self, Marks};
    let (x, z, h) = (sim.him().x, sim.him().z, sim.him().heading);
    // along the player's right, three metres off, each facing his way
    let (fx, fz) = (h.sin(), h.cos());
    let (rx, rz) = (-fz, fx);
    let row: Vec<(u8, Marks)> = if word == "marks" {
        let coat = coats::clamp(coat as u32);
        [(0, [0, 0, 0, 0]), (1, [1, 1, 1, 1]), (2, [0, 0, 2, 2]), (3, [3, 3, 3, 3]), (4, [5, 5, 5, 5]), (1, [5, 0, 0, 0]), (3, [0, 2, 4, 4]), (4, [1, 3, 5, 2])]
            .into_iter()
            .map(|(f, l)| (coat, Marks::new(f, l)))
            .collect()
    } else {
        (0..coats::COATS as u8).map(|c| (c, Marks::NONE)).collect()
    };
    let n = row.len() as f32;
    for (k, (coat, marks)) in row.into_iter().enumerate() {
        let along = (k as f32 - (n - 1.0) / 2.0) * 3.2;
        let (hx, hz) = (x + fx * along + rx * 6.0, z + fz * along + rz * 6.0);
        crate::animals::with(sim, |a, s| a.spawn_horse(s, hx, hz, h, coat, marks));
    }
}

/// Every harness command `App::command` knows, by its first word. With the features' these are
/// handed to the page at start-up (`App::commands`, `js::commands`), and the harness's runners pass
/// any step named by one to the game; harness/docs/*.md document each, and the test
/// `the_command_list_agrees_with_its_readme` keeps the list and the docs the same.
pub(crate) const COMMANDS: &[&str] = &[
    // (sorted: the order means nothing, every use looks a command up by name)
    "act",
    "aerial",
    "animq",
    "blend",
    "bolt",
    "burn",
    "camhead",
    "cap",
    "carhp",
    "cartp",
    "cash",
    "clock",
    "cobs",
    "course",
    "deserted",
    "face",
    "gfx",
    "goto",
    "heat",
    "hp",
    "ignite",
    "knock",
    "lineup",
    "look",
    "mount",
    "orbit",
    "ped",
    "perf",
    "photo",
    "place",
    "placecam",
    "ride",
    "rule",
    "seed",
    "sheep",
    "show",
    "snap",
    "spawn",
    "speed",
    "street",
    "time",
    "tp",
    "traffic",
    "watch",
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
            let mut cx = Cx::new(&mut self.sim, &mut self.story, &mut self.hour);
            f.command(&mut cx, line, &args);
            if let Some((p, t)) = cx.camera {
                self.photo = Photo::Fixed(p, t);
            }
            return;
        }
        let a: Vec<f32> = it.clone().filter_map(|v| v.parse().ok()).collect();
        let word = it.next().unwrap_or("");
        let g = |i: usize, d: f32| arg(&a, i, d);
        let s = &mut self.sim;
        match name {
            "tp" if a.len() >= 2 => tp(s, &a),
            "face" => s.rig().him.heading = g(0, 0.0),
            "look" => {
                s.look_along(g(0, s.looks().yaw));
                s.tilt(g(1, s.looks().pitch));
            }
            "speed" => self.time_scale = g(0, 1.0).clamp(0.0, 8.0),
            // `perf 1|0`: the page's frame-time overlay is up or not (`app/perf.rs`)
            "perf" => perf::set(g(0, 0.0) > 0.5),
            // `animq 1|0`: the movement-quality probe on or off (harness/docs/animq.md)
            "animq" => crate::render::animq::set(g(0, 0.0) > 0.5),
            // `blend 0|1`: the pose blending off or on (harness/docs/blend.md; the page's `?blend=0`)
            "blend" => render::blend::set_on(g(0, 1.0) > 0.5),
            // `rule <name> 0|1`: a change to how something moves off (as it moved before) or on
            // (harness/docs/blend.md; the page's `?<name>=0`)
            "rule" => {
                if !crate::compare::set_named(word, g(0, 1.0) > 0.5) {
                    js::error(&format!("rule: no rule \"{word}\""));
                }
            }
            // `snap reset`: the snap measure starts again (harness/docs/blend.md)
            "snap" => {
                self.render.snap.reset();
                self.render.snap_npc.reset();
                self.render.drift.reset();
            }
            // `seed <n>`: every random choice from here on (traffic, dispatch, people, crowds,
            // fights, the gang, the animals, the effects) comes from this seed. The game opens on
            // `SEED` whatever happens, so a scenario only needs this to try other draws.
            "seed" => {
                let n = g(0, SEED as f32) as u32;
                s.reseed(n);
                self.render.fx.reseed(n);
            }
            "time" => self.hour = g(0, DEFAULT_HOUR).rem_euclid(24.0),
            // `clock run|stop`, `clock <speed>` (x1, x10, x60 ...), `clock rate <real minutes to
            // the game hour>`: the time of day moving on by itself (`daytime.rs`)
            "clock" => {
                let args: Vec<&str> = line.split_whitespace().skip(1).collect();
                if !self.day.command(&args) {
                    js::error(&format!("clock: run, stop, <speed> or rate <minutes>, not \"{line}\""));
                }
            }
            // `cap on|rain|off`: the cloud on The Quarry's top, and the rain in town after it
            // (`weather::Cap`)
            "cap" => self.cap.command(word),
            // renderer tuning, for the client to pick up (`gfx <name> <value>`; see webgpu/src/sky.rs)
            // (`fx_<name>` settings are the core's own: fire and smoke, `fx.rs`)
            "gfx" if !word.is_empty() => {
                if !self.render.fx.tune.set(word, g(0, 0.0)) {
                    self.gfx.push((word.to_string(), g(0, 0.0)));
                }
            }
            "orbit" => self.photo = if word == "off" { Photo::Off } else { Photo::Orbit(g(0, 0.0).to_radians(), g(1, 3.0), g(2, 1.5), g(3, 1.1)) },
            "photo" => self.photo = if a.len() >= 6 { Photo::Fixed([a[0], a[1], a[2]], [a[3], a[4], a[5]]) } else { Photo::Off },
            "placecam" if a.len() >= 4 => self.placecam(line, &a),
            // `aerial <height> [back] [bearing]`: a high camera over the player; `aerial off`
            "aerial" => self.photo = if word == "off" || a.is_empty() { Photo::Off } else { Photo::Aerial(a[0], g(1, a[0] * 0.6), g(2, 0.0)) },
            // `place <name>`: stand in front of a named place (any part of its name), facing it;
            // `street <name>`: on the pavement half way along a named road, looking along it
            "place" | "street" => {
                let want = line[name.len()..].trim().to_lowercase();
                let found = if name == "place" { place_stand(&want) } else { street_stand(&want) };
                if let Some((x, z, h)) = found {
                    s.stand(x, z, h);
                }
            }
            "lineup" => lineup(s),
            "cobs" => cobs(s, word, g(0, 1.0) as u8),
            "spawn" => spawn(s, word, line, &a),
            // horses, traps and coursing (see harness/docs/animals.md)
            "mount" => s.mount_nearest(),
            // `ride meet`: by the nearside step of the nearest trap with a driver (`ride.rs`)
            "ride" => {
                if word == "meet" {
                    crate::ride::meet(s);
                } else {
                    js::error(&format!("ride: \"{line}\" (ride meet)"));
                }
            }
            // `deserted [off]`: nobody else on the roads near him: the traffic and the people
            // walking about within 400 m taken away, and none come while it lasts (a scenario
            // that drives blind down a street runs nobody down); `deserted off` lets them come again
            "deserted" => {
                if word == "off" {
                    s.spawn_t = 0.0;
                } else {
                    let (px, pz) = (s.him().x, s.him().z);
                    let mine = s.him().car;
                    s.spawn_t = 1.0e9;
                    s.rig().vehicles.retain(|c| Some(c.id) == mine || c.driver != Driver::Ai || c.own > 0 || c.job || (c.x - px).hypot(c.z - pz) > 400.0);
                    let stays: Vec<u32> = s.people().iter().filter(|h| s.crowd.stay(h.id).is_some()).map(|h| h.id).collect();
                    s.rig().people.retain(|h| h.kind != HKind::Ped || h.actor || stays.contains(&h.id) || (h.x - px).hypot(h.z - pz) > 400.0);
                }
            }
            "traffic" => {
                if word == "trap" {
                    for _ in 0..(g(0, 1.0) as usize).clamp(1, 6) {
                        s.spawn_npc_trap();
                    }
                }
            }
            "bolt" => {
                if let Some(i) = s.player_car() {
                    s.rig().vehicles[i].bolt = g(0, 3.0);
                }
            }
            // `goto pickup <health|armour|ammo> [dist]`: the kind is a word, not one of `a`
            "goto" if word == "pickup" => goto_pickup(s, it.next().unwrap_or(""), &a),
            "goto" => goto(s, word, &a),
            "watch" => self.photo = self.watch(word, &a),
            // `sheep walk`: the sheep being watched (else the nearest) walks off a few metres
            "sheep" => {
                let id = match self.photo {
                    Photo::Sheep(id, ..) => Some(id),
                    _ => crate::animals::of(s).nearest_sheep(s.him().x, s.him().z).map(|i| crate::animals::of(s).sheep[i].id),
                };
                if let Some(q) = crate::animals::mine(s).sheep.iter_mut().find(|q| Some(q.id) == id) {
                    if word == "walk" {
                        q.amble();
                    }
                }
            }
            "course" => {
                if let Some(i) = crate::animals::of(s).nearest_course(s) {
                    match word {
                        "cam" => self.photo = Photo::Course(g(0, 7.0), g(1, 1.3)),
                        _ => crate::animals::mine(s).courses[i].start(),
                    }
                }
            }
            "ped" => self.ped(word, line, &a),
            "heat" => {
                s.crime(0.0, g(0, 1.0) as u8);
                // `heat <level> <secs>`: the police know where he is for that long (a reported
                // crime), so a scenario that waits for them does not hang on whether a car
                // happened to see him before the heat cooled (unseen, it is lost after 7 s and
                // 3 s a level)
                if let Some(t) = a.get(1) {
                    s.heat.told = *t;
                }
            }
            "knock" => {
                s.rig().him.kx = g(0, 4.0);
                s.rig().him.kz = g(1, 0.0);
                s.rig().him.vy = g(2, 3.0);
                s.knock_player(1.5);
            }
            "hp" => s.rig().him.hp = g(0, 100.0),
            "camhead" => self.cam_head.1 = -1.0,
            "cash" => s.rig().him.cash = g(0, 0.0) as i64,
            "cartp" if a.len() >= 2 => cartp(s, word, &a),
            // hold parked cars' doors open and their wheels on lock, to look at them: `show 1 0.8`, `show off`
            "show" => self.render.show = if word == "off" { None } else { Some((g(0, 1.0), g(1, 0.0))) },
            "burn" => burn(s, word == "bricks"),
            "ignite" => ignite(s, &a),
            "carhp" => {
                if let Some(i) = s.player_car() {
                    s.rig().vehicles[i].hp = g(0, 100.0);
                }
            }
            // STORY HOOK: `story start <scene>`, `story skip` ... (core/src/story.rs, harness/docs/story.md)
            // the face, gestures and hands of a figure, for close-ups (`puppets::Puppets`)
            "act" => self.puppets.command(s, line),
            // a name the game does not know, or one of the above without the numbers it needs:
            // the harness fails the run (it fails any run that logs an error)
            _ if self.commands().contains(&name) => js::error(&format!("harness command without the arguments it needs: \"{line}\"")),
            _ => js::error(&format!("unknown harness command: \"{line}\"")),
        }
    }

    /// `placecam <deg> <dist> <cam height> <target height> <name>`: a fixed camera on a named
    /// place: `deg` round from straight out of its front (anticlockwise on the map, so 90 is on
    /// your right as you face it), `dist` from its middle, looking at its middle; the player is
    /// stood in front of it so that it is loaded.
    fn placecam(&mut self, line: &str, a: &[f32]) {
        let want = line.split_whitespace().skip(5).collect::<Vec<_>>().join(" ").to_lowercase();
        let n = crate::roads::net();
        if let (Some(k), Some((x, z, h))) = (n.place_index(&want), place_stand(&want)) {
            self.sim.stand(x, z, h);
            let pl = &n.layout.places[k];
            let (f, t) = (a[0].to_radians(), pl.face);
            let d = [t[0] * f.cos() + t[1] * f.sin(), t[1] * f.cos() - t[0] * f.sin()];
            self.photo = Photo::Fixed([pl.x + d[0] * a[1], a[2], pl.z + d[1] * a[1]], [pl.x, a[3], pl.z]);
        }
    }

    /// `watch trap|bus|busker|ped|sheep|stray [deg dist height ...]`: the camera that follows one
    /// thing round.
    fn watch(&self, word: &str, a: &[f32]) -> Photo {
        let g = |i: usize, d: f32| arg(a, i, d);
        let s = &self.sim;
        match word {
            "trap" => Photo::Trap(g(0, 70.0).to_radians(), g(1, 8.0), g(2, 2.0)),
            "bus" => Photo::Bus(g(0, 150.0).to_radians(), g(1, 12.0), g(2, 4.0)),
            // `watch busker [deg dist height]`: round the busker nearest the player
            "busker" => {
                let (px, pz) = (s.him().x, s.him().z);
                let b = s.people().iter().filter(|h| h.look.folk() == Some(crate::look::FolkId::Busker)).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)));
                match b {
                    Some(h) => Photo::Ped(h.id, g(0, 20.0).to_radians(), g(1, 3.0), g(2, 1.6)),
                    None => Photo::Off,
                }
            }
            // `watch pickup [deg dist height]`: a fixed camera on the town pickup nearest the
            // player, `dist` m (1.6) from it, `deg` round from the side he is on (0), `height`
            // m (1.2) up, looking at where it floats
            "pickup" => {
                let (px, pz) = (s.him().x, s.him().z);
                let near = s.pickups.iter().filter(|k| k.tag == 0 && k.kind != sim::PickKind::Cash).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)));
                match near {
                    Some(k) => {
                        let a = (px - k.x).atan2(pz - k.z) + g(0, 0.0).to_radians();
                        let d = g(1, 1.6);
                        Photo::Fixed([k.x + a.sin() * d, g(2, 1.2), k.z + a.cos() * d], [k.x, 1.0, k.z])
                    }
                    None => Photo::Off,
                }
            }
            // `watch ped [deg dist height]`: round the last person put down with `ped`
            // (or else the nearest on foot), from their front, followed as they walk
            "ped" => {
                let (px, pz) = (s.him().x, s.him().z);
                let last = self.last_ped.filter(|id| s.people().iter().any(|h| h.id == *id));
                let near = s.people().iter().filter(|h| h.kind == HKind::Ped).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz))).map(|h| h.id);
                match last.or(near) {
                    Some(id) => Photo::Ped(id, g(0, 25.0).to_radians(), g(1, 3.2), g(2, 1.5)),
                    None => Photo::Off,
                }
            }
            // `watch sheep [deg dist height k]`: round the `k`th nearest sheep to the
            // player (0 the nearest), followed as she moves
            "sheep" => {
                let (px, pz) = (s.him().x, s.him().z);
                let mut by: Vec<(f32, u32)> = crate::animals::of(s).sheep.iter().map(|q| ((q.x - px).hypot(q.z - pz), q.id)).collect();
                by.sort_by(|a, b| a.0.total_cmp(&b.0));
                match by.get(g(3, 0.0) as usize) {
                    Some(&(_, id)) => Photo::Sheep(id, g(0, 60.0).to_radians(), g(1, 3.5), g(2, 1.2)),
                    None => Photo::Off,
                }
            }
            // `watch moto [deg dist height k]`: round the `k`th nearest bike with a lad on it
            "moto" => {
                let (px, pz) = (s.him().x, s.him().z);
                let mut by: Vec<(f32, u32)> = s.cars().iter().filter(|c| c.is_moto() && c.rider.is_some()).map(|c| ((c.x - px).hypot(c.z - pz), c.id)).collect();
                by.sort_by(|a, b| a.0.total_cmp(&b.0));
                match by.get(g(3, 0.0) as usize) {
                    Some(&(_, id)) => Photo::Car(id, g(0, 60.0).to_radians(), g(1, 4.0), g(2, 1.4)),
                    None => Photo::Off,
                }
            }
            // `watch stray [deg dist height k]`: round the `k`th nearest stray dog
            "stray" => {
                let (px, pz) = (s.him().x, s.him().z);
                let mut by: Vec<(f32, u32)> = crate::strays::of(s).dogs().map(|q| ((q.x - px).hypot(q.z - pz), q.id)).collect();
                by.sort_by(|a, b| a.0.total_cmp(&b.0));
                match by.get(g(3, 0.0) as usize) {
                    Some(&(_, id)) => Photo::Stray(id, g(0, 60.0).to_radians(), g(1, 3.0), g(2, 1.0)),
                    None => Photo::Off,
                }
            }
            _ => Photo::Off,
        }
    }

    /// `ped [cop|swat|cast <name>|folk <name|index> [height]] [look]`: a person put down in front
    /// of the player.
    fn ped(&mut self, word: &str, line: &str, a: &[f32]) {
        let g = |i: usize, d: f32| arg(a, i, d);
        let s = &mut self.sim;
        let kind = match word {
            "cop" => HKind::Cop,
            "swat" => HKind::Swat,
            _ => HKind::Ped,
        };
        let (h, x, z) = (s.him().heading, s.him().x, s.him().z);
        // side by side, so that several can be put down and looked at together; `ped ahead
        // <metres>`: one passer-by straight in front of him that far (in the way of what he drives)
        let ahead = word == "ahead";
        let across = if ahead { 0.0 } else { ((s.people().len() % 7) as f32 - 3.0) * 0.85 };
        let d = if ahead { g(0, 4.0) } else { 3.0 };
        let i = s.spawn_human(kind, x + h.sin() * d + h.cos() * across, z + h.cos() * d - h.sin() * across);
        s.rig().people[i].look = kind.wear(if ahead { 0 } else { g(0, 0.0) as u32 });
        self.last_ped = Some(s.rig().people[i].id);
        // `ped cast <name>`: one of the story's people with a model of their own
        if word == "cast" {
            let name = line.split_whitespace().nth(2).unwrap_or("");
            s.rig().people[i].look = crate::look::Look::Cast(crate::look::CastId::by_name(name).unwrap_or(crate::look::CastId::Abraham));
        }
        // `ped folk <name|index> [height 0-7]`: one of the townsfolk (`look::FolkId`; the
        // busker among them, who walks about like anyone when he is not at his place)
        if word == "folk" {
            let what = line.split_whitespace().nth(2).unwrap_or("0");
            let k = crate::look::FolkId::by_name(what).unwrap_or(crate::look::FolkId::Pensioner);
            let tall = if what.parse::<usize>().is_ok() { g(1, 3.0) } else { g(0, 3.0) };
            s.rig().people[i].look = crate::look::Look::Folk(k, tall as u8);
        }
    }
}

/// A command's `i`th number, or `d`.
fn arg(a: &[f32], i: usize, d: f32) -> f32 {
    a.get(i).copied().unwrap_or(d)
}

/// `tp <x> <z> [heading]`: the player out of any car and stood there.
fn tp(s: &mut Sim, a: &[f32]) {
    if let Some(i) = s.player_car() {
        s.rig().vehicles[i].driver = Driver::None;
        s.rig().vehicles[i].hb = true;
        s.rig().vehicles[i].throttle = 0.0;
    }
    s.rig().him.x = a[0];
    s.rig().him.z = a[1];
    // (on what is there to stand on at ground level, the pier's deck; given a height, on the
    // highest level under it there: a tread of the spire's stair, its look-out)
    s.rig().him.y = footing::at(a[0], a[1], Asker::Walker, a.get(3).map_or(Hint::NONE, |y| Hint::reach(*y))).y;
    s.rig().him.vy = 0.0;
    s.rig().him.car = None;
    s.rig().him.rag = None;
    s.rig().him.board = None;
    if a.len() >= 3 {
        s.rig().him.heading = a[2];
        s.look_along(a[2] + std::f32::consts::PI);
    }
}

/// `spawn <kind> [coat]`: a vehicle in front of the player; `spawn bus`: the bus, coming up to
/// the stop before him.
fn spawn(s: &mut Sim, word: &str, line: &str, a: &[f32]) {
    if word == "bus" {
        let (x, z) = (s.him().x, s.him().z);
        s.bus_before_stop(x, z);
        return;
    }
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
        "moto" => Moto,
        "tractor" => Tractor,
        "quad" => Quad,
        "pickup" => Pickup,
        "dumper" => Dumper,
        "horsebox" => Horsebox,
        "scooter" => Scooter,
        _ => return js::error(&format!("unknown vehicle: \"{line}\"")),
    };
    let (h, x, z) = (s.him().heading, s.him().x, s.him().z);
    // a trap takes a coat (`coats`: 0 piebald, 1 bay, 2 skewbald, 3 grey, ...) and
    // stands square across
    let (col, yaw) = if kind == Trap {
        (arg(a, 0, 0.0) as u32, h + std::f32::consts::FRAC_PI_2)
    } else if kind == Scooter {
        (sim::scooter::COLORS[arg(a, 0, 0.0) as usize % sim::scooter::COLORS.len()], h + 1.2)
    } else if kind == Moto {
        (crate::scramblers::MOTO_COLORS[arg(a, 0, 0.0) as usize % crate::scramblers::MOTO_COLORS.len()], h + 1.2)
    } else {
        (sim::CAR_COLORS[(s.cars().len() * 5 + 3) % 12], h + 1.2)
    };
    s.spawn_car(kind, x + h.sin() * 5.0, z + h.cos() * 5.0, yaw, col);
}

/// `goto <what> [...]`: the player stood somewhere to look at something.
fn goto(s: &mut Sim, word: &str, a: &[f32]) {
    let g = |i: usize, d: f32| arg(a, i, d);
    match word {
        // MOVES: `goto wall [height] [back]`: stand `back` m (3.4) out from the face of the
        // nearest wall about `height` m (0.95, a garden wall) high, square to it, the follow
        // camera behind him so that W walks at it
        "wall" => {
            let (x, z) = (s.him().x, s.him().z);
            if let Some((x, z, h)) = s.wall_stand(x, z, g(0, 0.95), g(1, 3.4)) {
                s.stand(x, z, h);
                s.look_along(h);
            }
        }
        // `goto alongside [out]`: `out` m (1.2) from the face of the nearest building's wall with
        // a clear run along it, facing along it, the follow camera behind him
        "alongside" => {
            let (x, z) = (s.him().x, s.him().z);
            if let Some((x, z, h)) = s.alongside_stand(x, z, g(0, 1.2)) {
                s.stand(x, z, h);
                s.look_along(h);
            }
        }
        // `goto slope [fall]`: the top of the nearest open slope that falls `fall` m (2.5) over
        // 16 m, facing down it, the follow camera behind him
        "slope" => {
            let (x, z) = (s.him().x, s.him().z);
            if let Some((x, z, h)) = s.slope_stand(x, z, g(0, 2.5)) {
                s.stand(x, z, h);
                s.look_along(h);
            }
        }
        // MOVES: `goto open [r]`: the nearest flat open ground, nothing within `r` m (8)
        "open" => {
            let (x, z, h) = (s.him().x, s.him().z, s.him().heading);
            if let Some((x, z)) = s.open_stand(x, z, g(0, 8.0)) {
                s.stand(x, z, h);
                s.look_along(h);
            }
        }
        // `goto parked` / `goto wreck`: beside the driver's door of the nearest car still at
        // the kerb as it was left (or the nearest burnt-out one), facing it
        "parked" | "wreck" => {
            if let Some(i) = s.nearest_kerb(word == "wreck") {
                let c = &s.rig().vehicles[i];
                let (dx, dz) = crate::sim::door_local(c.kind, 1.0);
                let (x, z) = c.local(dx + 0.4, dz);
                let h = (c.x - x).atan2(c.z - z);
                s.stand(x, z, h);
            }
        }
        // `goto round <k> [clear]`: the `k`th of eight points round the nearest vehicle (0 before
        // its front, 2 off its right side, 4 behind it, 6 off its left, the odd ones its corners),
        // `clear` m (0.8) off its footprint (`sim/doors.rs`) but no further than 4.3 m from its
        // middle, where F reaches it; facing its middle
        "round" => {
            let (x, z) = (s.him().x, s.him().z);
            let near = s.cars().iter().min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z)));
            if let Some(c) = near {
                let fp = crate::sim::doors::footprint(c);
                const AROUND: [(f32, f32); 8] = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (1.0, -1.0), (0.0, -1.0), (-1.0, -1.0), (-1.0, 0.0), (-1.0, 1.0)];
                let (ur, uf) = AROUND[(g(0, 0.0) as i32).rem_euclid(8) as usize];
                let cl = g(1, 0.8) * if ur != 0.0 && uf != 0.0 { std::f32::consts::FRAC_1_SQRT_2 } else { 1.0 };
                let edge = |u: f32, lo: f32, hi: f32| if u > 0.0 { hi + cl } else if u < 0.0 { lo - cl } else { (lo + hi) / 2.0 };
                let (r, f) = (edge(ur, fp[0], fp[1]), edge(uf, fp[2], fp[3]));
                let k = (4.3 / r.hypot(f)).min(1.0);
                let (x, z) = c.local(r * k, f * k);
                let h = (c.x - x).atan2(c.z - z);
                s.stand(x, z, h);
            }
        }
        "fingerpost" | "plate" | "stop" | "townsign" | "board" => {
            if let Some((x, z, h)) = sign_stand(s.him().x, s.him().z, word) {
                s.stand(x, z, h);
            }
        }
        _ => goto_place(s, word),
    }
}

/// `goto pickup <health|armour|ammo> [dist]`: stand `dist` m (3.5: outside the 2.4 m it is
/// picked up from) from the nearest town pickup of that kind, on the side he was on, facing it.
fn goto_pickup(s: &mut Sim, kind: &str, a: &[f32]) {
    let want = match kind {
        "health" => sim::PickKind::Health,
        "armour" | "armor" => sim::PickKind::Armor,
        "ammo" => sim::PickKind::Ammo,
        _ => return js::error(&format!("goto pickup: no pickup kind \"{kind}\" (health, armour, ammo)")),
    };
    let (px, pz) = (s.him().x, s.him().z);
    let near = s.pickups.iter().filter(|k| k.tag == 0 && k.kind == want).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)));
    if let Some(k) = near {
        let (kx, kz) = (k.x, k.z);
        let d = (px - kx).hypot(pz - kz).max(0.01);
        let r = arg(a, 0, 3.5);
        let (x, z) = (kx + (px - kx) / d * r, kz + (pz - kz) / d * r);
        let h = (kx - x).atan2(kz - z);
        s.stand(x, z, h);
        s.look_along(h);
    }
}

/// `goto <place>` (`animals::Animals::find_place`), `goto strays`, `goto course`: out of any car and there,
/// the town built round him.
fn goto_place(s: &mut Sim, word: &str) {
    let found = if word == "strays" { crate::strays::viewpoint(s) } else { crate::animals::of(s).find_place(s, word) };
    if let Some((x, z, h)) = found {
        if let Some(i) = s.player_car() {
            s.rig().vehicles[i].driver = Driver::None;
            s.rig().vehicles[i].hb = true;
        }
        s.rig().him.car = None;
        s.rig().him.rag = None;
        s.rig().him.board = None;
        s.rig().him.x = x;
        s.rig().him.z = z;
        s.rig().him.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        s.rig().him.heading = h;
        s.look_along(h);
        s.make_town_at(x, z);
        if word == "course" {
            // now the field exists: stand a few steps off the men, facing them
            if let Some(i) = crate::animals::of(s).nearest_course(s) {
                let c = &crate::animals::of(s).courses[i];
                let (x, z) = c.world(-3.2, 4.2);
                let h = (c.spot.x - x).atan2(c.spot.z - z);
                s.rig().him.x = x;
                s.rig().him.z = z;
                s.rig().him.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                s.rig().him.heading = h;
                s.look_along(h);
            }
        }
    }
}

/// `cartp <x> <z> [heading]`; `cartp lane <x> <z> <heading>`: the player's car onto the middle of
/// the lane nearest the point that goes the way of the heading.
fn cartp(s: &mut Sim, word: &str, a: &[f32]) {
    let (mut x, mut z, mut h) = (a[0], a[1], a.get(2).copied());
    if word == "lane" {
        let n = crate::roads::net();
        let want = arg(a, 2, 0.0);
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
        let c = &mut s.rig().vehicles[i];
        c.x = x;
        c.z = z;
        c.h = h.unwrap_or(c.h);
        c.vx = 0.0;
        c.vz = 0.0;
        c.upper = false;
        let h = c.h;
        s.look_along(h);
    }
}

/// `burn [bricks]`: burn out the nearest vehicle that nobody is in (`bricks`: and take its
/// wheels, leaving it on bricks as a kerb wreck can be, `Car::bricks`; one still standing as it
/// was left at the kerb shows the bricks).
fn burn(s: &mut Sim, bricks: bool) {
    let (x, z) = (s.him().x, s.him().z);
    if let Some(c) = s.rig().vehicles.iter_mut().filter(|c| c.driver == Driver::None && !c.is_trap()).min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z))) {
        c.wreck = true;
        c.bricks = bricks;
        c.hp = 0.0;
        // burnt out a good while ago: a last thread of smoke (on bricks, as cold as a
        // kerb wreck, so that one asleep at the kerb stays as it was left)
        c.wreck_t = if bricks { crate::fx::WRECK_SMOULDER } else { crate::fx::COLD_WRECK };
    }
}

/// FIRE: `ignite [x z]`: set the nearest vehicle that nobody is in alight (it burns, goes up,
/// burns out and smoulders: fx.rs), or the one nearest that point.
fn ignite(s: &mut Sim, a: &[f32]) {
    let (x, z) = if a.len() >= 2 { (a[0], a[1]) } else { (s.him().x, s.him().z) };
    if let Some(c) = s.rig().vehicles.iter_mut().filter(|c| c.driver == Driver::None && !c.is_trap() && !c.wreck && c.burn < 0.0).min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z))) {
        c.hp = 0.0;
        c.burn = crate::fx::FUSE;
    }
}
