//! The scramblers: lads off the estates on two-stroke motocross bikes (`CarKind::Moto`,
//! `sim/moto.rs`) on the estates' recs (`RECS`: Carr Lane Rec, Langrigg Rec, Howe Bank Rec),
//! two to four to a rec, doing laps, power slides and wheelies on the grass and making a racket
//! while it is light. They heckle Ladjo as he comes by (and ask for a go when he has a bike: lines
//! said in passing, the `barks` scene `story/scenes/scramblers.txt`). One knocked off (shot,
//! rammed, or pulled off by Ladjo with F) gets up and comes for him, and the bike is there for the
//! taking; his mates ride at Ladjo shouting. They are on the building site too, on the stripped
//! ground beside the end of its road and over the heaps of topsoil there, once the works have
//! shut for the day (`town::site_spots::rec`, `site::works_open`). Otherwise a bike is rare: a handful are left about
//! the town (`DUMPS`: behind the lock-ups, on waste ground, in a back lane), none in the traffic.
//!
//! A ridden bike is a vehicle as any other (it is stolen, it raises heat, the police chase it);
//! the lads' are driven here, not by the traffic's AI (`Car::ai` is none). A knock harder than
//! `moto::THROW` throws whoever is on a bike off it, the player included (into a ragdoll).
//! They come on only out of sight (or well off) and go when he is far away (`pops`).
//! Posed by `render/motos.rs`.
//!
//! What is kept of them (`Scram`: the lads out, the bikes left about, who is angry, the
//! counts) is this file's own, and its code is methods of `Scram` that are handed the
//! simulation, not methods of the simulation: `with` takes it out of the simulation's keeping
//! (`sim::Parts`) for as long as they run. The simulation does not call in here: it says when
//! a bike's rider comes off it (`sim::Event::RiderOff`: hit by him, or pulled off with F), which
//! `hear` is listed to be told (`app::systems::HEARS`); the bike itself, and how he gets
//! on and off one, are the simulation's (`sim/moto.rs`, `sim/moto/mount.rs`).
use crate::footing::{self, Asker, Hint};
use crate::boxing::Style;
use crate::look::{CastId, Look};
use crate::math::{hash, wrap_angle};
use crate::sim::{moto, CarKind, Driver, Event, Fx, HKind, Phase, Sim, Step};
use std::sync::OnceLock;

/// The scramblers' system: after the cars have moved and the people have been stepped.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| with(s, |st, s| st.update(s, dt)))];

/// The scramblers' state (`Scram`) is this file's own: the simulation keeps it for it
/// (`sim::Parts`) and has no field or method for it. Here it is taken out for as long as `f`
/// works on it beside the simulation, and put back.
fn with<R>(s: &mut Sim, f: impl FnOnce(&mut Scram, &mut Sim) -> R) -> R {
    let mut st = s.parts.lend::<Scram>();
    let r = f(&mut st, s);
    s.parts.back(st);
    r
}

/// What the simulation says in the middle of its step that is the lads'
/// (`app::systems::HEARS`): one of them comes off bike `car` (his bike hit by him, `hurt_car`;
/// pulled off it, `bail_out`). `thrown`: knocked off it; `by_player`: his doing.
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    if let Event::RiderOff { car, thrown, by_player } = *ev {
        with(s, |st, s| st.rider_off(s, car, thrown, by_player));
    }
}

/// The recs the lads ride on (`map/data/network.txt` areas, by name) and how many of them.
pub const RECS: [(&str, u8); 3] = [("Carr Lane Rec", 3), ("Langrigg Rec", 2), ("Howe Bank Rec", 4)];
/// The lads are out from this hour until that one.
const OUT_FROM: f32 = 9.0;
const OUT_TILL: f32 = 21.5;
/// They come on when he is this near a rec, and go when he is that far.
const COME_ON: f32 = 210.0;
const LET_GO: f32 = 250.0;
/// A parked bike comes on this near its spot.
const DUMP_ON: f32 = 160.0;

/// The colours of a bike's plastics: loud.
pub const MOTO_COLORS: [u32; 6] = [0xf2c200, 0xd81e1e, 0x1e5ad8, 0x2fb84a, 0xff7a10, 0xe8e8e2];

/// Where a bike has been left: on waste ground, behind the lock-ups, in a back lane. Each is
/// there until somebody takes it (and is not there again that day).
pub struct Dump {
    pub what: &'static str,
    pub x: f32,
    pub z: f32,
    pub h: f32,
}

pub const DUMPS: [Dump; 5] = [
    Dump { what: "behind the lock-ups off Beck Drive, Whinney Garth", x: -150.6, z: -133.2, h: 2.2 },
    Dump { what: "beside the lock-ups on Larch Walk, Langrigg Estate", x: -942.0, z: 22.0, h: -0.6 },
    Dump { what: "waste ground by Hartwell's Yard", x: -246.0, z: -1010.0, h: 1.0 },
    Dump { what: "a back lane on Staithe Bank", x: -233.0, z: -688.0, h: 0.4 },
    Dump { what: "the grass behind Howe Bank Parade", x: -788.0, z: -1292.0, h: -1.6 },
];

/// One of the lads: who says his lines (`story/cast.txt`, the dialogue of the `barks` scene named
/// after him) and how he looks: the three who talk in models of their own (`look::CastId`), with
/// the estate's late-nineties gold on them (assets/people.py `dazza`, `kev`, `shaun`).
pub struct Lad {
    pub who: &'static str,
    pub look: Look,
}

/// The lads, in the order they are put on the recs (each rec starts at its own place in this).
pub const LADS: [Lad; 4] = [
    Lad { who: "dazza", look: Look::Cast(CastId::Dazza) },
    Lad { who: "kev", look: Look::Cast(CastId::Kev) },
    Lad { who: "shaun", look: Look::Cast(CastId::Shaun) },
    // (a fourth, who leaves the talking to the others)
    Lad { who: "", look: Look::Town(73) },
];

/// What a lad says: at Ladjo going by, asking for a go when he has a bike, knocked off, seeing
/// a mate's bike ridden off.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Say {
    Heckle,
    Gizza,
    Angry,
    Nicked,
}

impl Say {
    /// The line's key in the `barks` scene.
    pub fn key(self, who: &str) -> &'static str {
        let k = match self {
            Say::Heckle => 0,
            Say::Gizza => 1,
            Say::Angry => 2,
            Say::Nicked => 3,
        };
        const KEYS: [[&str; 4]; 3] = [
            ["heckle-dazza", "gizza-dazza", "angry-dazza", "nicked-dazza"],
            ["heckle-kev", "gizza-kev", "angry-kev", "nicked-kev"],
            ["heckle-shaun", "gizza-shaun", "angry-shaun", "nicked-shaun"],
        ];
        let w = match who {
            "kev" => 1,
            "shaun" => 2,
            _ => 0,
        };
        KEYS[w][k]
    }
}

/// A rec as the lads ride it: its middle and the half-sizes of the loop they go round.
#[derive(Clone, Debug)]
pub struct Rec {
    pub name: &'static str,
    pub x: f32,
    pub z: f32,
    pub rx: f32,
    pub rz: f32,
    pub riders: u8,
    /// The building site's stripped ground: ridden only while the works are shut.
    pub site: bool,
}

/// How many of the lads ride the building site's stripped ground.
const SITE_RIDERS: u8 = 2;

/// The recs, found on the map by name; and, last, the building site's stripped ground (where
/// the map says: `town::site_spots::rec`), under its field's name.
pub fn recs() -> &'static [Rec] {
    static R: OnceLock<Vec<Rec>> = OnceLock::new();
    R.get_or_init(|| {
        let lay = &crate::roads::net().layout;
        let mut v: Vec<Rec> = RECS
            .iter()
            .filter_map(|(name, n)| {
                let a = lay.areas.iter().find(|a| a.name == *name)?;
                let k = a.poly.len().max(1) as f32;
                let (x, z) = (a.poly.iter().map(|p| p[0]).sum::<f32>() / k, a.poly.iter().map(|p| p[1]).sum::<f32>() / k);
                // the loop well inside the rec's edge: about a third of its size each way
                let (rx, rz) = ((a.bb.2 - a.bb.0) * 0.30, (a.bb.3 - a.bb.1) * 0.30);
                Some(Rec { name, x, z, rx, rz, riders: *n, site: false })
            })
            .collect();
        if let (Some((c, half)), Some(a)) = (crate::town::site_spots::rec(), lay.areas.iter().find(|a| a.kind == "newbuild")) {
            v.push(Rec { name: a.name.as_str(), x: c[0], z: c[1], rx: half[0], rz: half[1], riders: SITE_RIDERS, site: true });
        }
        v
    })
}

/// What a lad on his bike is at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Round the rec.
    Lap,
    /// Up on the back wheel down a straight.
    Wheelie,
    /// Back wheel locked and the bike slid round.
    Skid,
    /// Stood astride it, chatting.
    Idle,
    /// Riding at Ladjo, shouting (one of them was knocked off).
    Buzz,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Mode::Lap => "lap",
            Mode::Wheelie => "wheelie",
            Mode::Skid => "skid",
            Mode::Idle => "idle",
            Mode::Buzz => "buzz",
        }
    }
}

/// A lad on his bike.
pub(crate) struct Rider {
    pub(crate) id: u32,
    pub(crate) rec: usize,
    pub(crate) lad: usize,
    /// Which way round: 1 anticlockwise on the map, -1 clockwise (all of a rec's the same way).
    pub(crate) dir: f32,
    /// How far out on the loop he keeps, as a share of it (each his own line).
    pub(crate) lane: f32,
    pub(crate) mode: Mode,
    pub(crate) mode_t: f32,
    /// His pace round the loop, m/s.
    pub(crate) pace: f32,
    pub(crate) stuck: f32,
    pub(crate) rev: f32,
    /// His own key, from his rec and his place among its lads (not the bike's id, which moves
    /// with every car spawned before it): his pace, his tricks.
    pub(crate) n: u32,
}

/// A lad knocked off his bike: who he is, and how long since.
pub(crate) struct Angry {
    pub(crate) id: u32,
    pub(crate) who: &'static str,
    pub(crate) t: f32,
    pub(crate) hostile: bool,
}

#[derive(Default)]
struct Scram {
    pub(crate) riders: Vec<Rider>,
    /// Each rec: the lads are out on it.
    pub(crate) out: Vec<bool>,
    /// Each dump: the bike stood there, whether it has gone for good, and where exactly it
    /// stands (`dump_spot`).
    pub(crate) dumps: Vec<(Option<u32>, bool, Option<(f32, f32)>)>,
    pub(crate) angry: Vec<Angry>,
    /// The bikes of the lads that were ridden off by him (their mates shout about it once).
    nicked: Vec<u32>,
    /// Lads knocked off, and times he was thrown off a bike.
    pub(crate) offs: u32,
    pub(crate) thrown: u32,
    /// Seconds until a lad may shout again, and the last line asked for.
    bark_cd: f32,
    pub(crate) last_bark: &'static str,
    pub(crate) barks: u32,
    /// Lads put on and taken off within 80 m in view (the harness's `scram_pops`: none).
    pub(crate) pops: u32,
    t: f32,
}

/// What a lad does next when what he was at has run its time: mostly laps, now and then a
/// trick or a stop (`t`: the scramblers' clock). The mode and how long it has left.
fn next_mode(r: &Rider, t: f32, dt: f32) -> (Mode, f32) {
    let mut mode = r.mode;
    let mut mode_t = r.mode_t - dt;
    let n = r.n.wrapping_add((t * 0.37) as u32);
    if mode_t <= 0.0 {
        // what next: mostly laps, now and then a trick or a stop
        let roll = hash(r.n as i32, (t * 3.0) as i32, 0x77a1) % 100;
        (mode, mode_t) = match (mode, roll) {
            (Mode::Lap, 0..=29) => (Mode::Wheelie, 2.2),
            (Mode::Lap, 30..=54) => (Mode::Skid, 1.3),
            (Mode::Lap, 55..=67) => (Mode::Idle, 4.0 + (roll % 5) as f32),
            _ => (Mode::Lap, 4.0 + (n % 60) as f32 * 0.1),
        };
    }
    (mode, mode_t)
}

/// Where a lad at (`cx`, `cz`) is going: a point along the loop ahead of him; at the player
/// (`px`, `pz`), riled.
fn make_for(r: &Rider, mode: Mode, (cx, cz): (f32, f32), (px, pz): (f32, f32), alive: bool) -> (f32, f32) {
    let rec = &recs()[r.rec];
    let dpl = (px - cx).hypot(pz - cz);
    if mode == Mode::Buzz && dpl < 90.0 && alive {
        // past him close, not into him
        let side = if (r.n & 1) == 0 { 3.5 } else { -3.5 };
        let (dx, dz) = ((px - cx) / dpl.max(0.1), (pz - cz) / dpl.max(0.1));
        (px - dz * side, pz + dx * side)
    } else {
        let (lx, lz) = (rec.rx.max(1.0) * r.lane, rec.rz.max(1.0) * r.lane);
        let (ux, uz) = ((cx - rec.x) / lx, (cz - rec.z) / lz);
        let a = uz.atan2(ux) + r.dir * 0.55;
        // drawn back onto the loop when off it
        (rec.x + lx * a.cos(), rec.z + lz * a.sin())
    }
}

/// The lad on bike `i` out of the others' way, round whatever stands on the rec and never
/// into anybody: the speed he wants and his steering changed for what is ahead of him, and
/// whether something is close.
fn keep_clear(sim: &Sim, i: usize, err: f32, tgt: f32, steer: f32) -> (f32, f32, bool) {
    let (px, pz) = (sim.player.x, sim.player.z);
    let on_foot = sim.player.car.is_none() && !sim.player.dead;
    let (cx, cz, ch, v) = (sim.cars[i].x, sim.cars[i].z, sim.cars[i].h, sim.cars[i].fwd());
    let (mut tgt, mut steer) = (tgt, steer);
    let (fx, fz) = (ch.sin(), ch.cos());
    let ahead = |x: f32, z: f32, reach: f32| {
        let (rx, rz) = (x - cx, z - cz);
        let a = rx * fx + rz * fz;
        let l = -rx * fz + rz * fx;
        (a > 0.3 && a < reach && l.abs() < 2.2).then_some(l)
    };
    let reach = 5.0 + v.max(0.0) * 0.8;
    let mut close = false;
    for o in sim.cars.iter().filter(|o| o.id != sim.cars[i].id && (o.x - cx).abs() < 25.0 && (o.z - cz).abs() < 25.0) {
        if let Some(l) = ahead(o.x, o.z, reach) {
            tgt = tgt.min(3.0);
            close = true;
            steer = (steer - l.signum() * 0.7).clamp(-1.0, 1.0);
        }
    }
    // and round whatever stands on the rec (a goal, a lamp, a bench): feel ahead for it
    // (the way out of whatever it touched there, if anything)
    let feel = |a: f32, d: f32| {
        let h = ch + a;
        let (mut x, mut z) = (cx + h.sin() * d, cz + h.cos() * d);
        sim.world.collide_circle(&mut x, &mut z, 0.8)
    };
    // (along the line it is turning on, as well as straight ahead: leaned round a loop at
    // speed, a post on the curve is not dead ahead)
    let turn = sim.cars[i].yaw_rate;
    for d in [2.5, 5.0, 4.0 + v.max(0.0) * 0.5, 4.0 + v.max(0.0) * 0.9] {
        let arc = turn * d / (2.0 * v.max(1.0));
        let on = feel(arc, d).map(|n| (arc, n)).or_else(|| feel(0.0, d).map(|n| (0.0, n)));
        if let Some((a, (nx, nz))) = on {
            close = true;
            tgt = tgt.min(if d < 3.0 { 0.0 } else { 4.0 });
            let (l, r) = (feel(a + 0.5, d).is_some(), feel(a - 0.5, d).is_some());
            // (neither side, or both: away from it, the side the way out of it points)
            let away = -nx * fz + nz * fx;
            steer = if l && !r { -1.0 } else if r && !l { 1.0 } else if away.abs() > 0.2 { -away.signum() } else if err >= 0.0 { 1.0 } else { -1.0 };
            break;
        }
    }
    let people = sim.humans.iter().filter(|h| !h.dead && (h.x - cx).abs() < 15.0 && (h.z - cz).abs() < 15.0).map(|h| (h.x, h.z)).chain(on_foot.then_some((px, pz)));
    for (hx, hz) in people {
        if let Some(l) = ahead(hx, hz, reach) {
            tgt = 0.0;
            close = true;
            steer = (steer - l.signum() * 0.8).clamp(-1.0, 1.0);
        }
    }
    (tgt, steer, close)
}

impl Scram {
    /// One step of the scramblers: who was thrown off what, the parked bikes, the lads coming
    /// and going, riding, shouting, and the angry ones.
    fn update(&mut self, s: &mut Sim, dt: f32) {
        self.t += dt;
        self.bark_cd = (self.bark_cd - dt).max(0.0);
        if self.out.len() != recs().len() {
            self.out = vec![false; recs().len()];
        }
        if self.dumps.len() != DUMPS.len() {
            self.dumps = vec![(None, false, None); DUMPS.len()];
        }
        self.throws(s);
        self.dumps_tick(s);
        self.recs_tick(s);
        self.ride_tick(s, dt);
        self.angry_tick(s, dt);
    }

    /// A bike that took a hard knock this step throws whoever is on it off.
    fn throws(&mut self, s: &mut Sim) {
        let (px, pz) = (s.player.x, s.player.z);
        for i in 0..s.cars.len() {
            let k = std::mem::take(&mut s.cars[i].knock);
            if !s.cars[i].is_moto() || k < moto::THROW {
                continue;
            }
            match s.cars[i].driver {
                Driver::Player => self.throw_player(s, i, k),
                Driver::Ai => {
                    // (his doing if he was in what it hit)
                    let mine = s.player.car.is_some() && (s.cars[i].x - px).hypot(s.cars[i].z - pz) < 8.0;
                    self.rider_off(s, i, true, mine);
                }
                Driver::None => {}
            }
        }
    }

    /// He comes off the bike he is riding: over the bars into a heap, the bike down on its side.
    fn throw_player(&mut self, s: &mut Sim, i: usize, knock: f32) {
        if s.asked.shield {
            return;
        }
        let c = &mut s.cars[i];
        let (x, z, h, vx, vz) = (c.x, c.z, c.h, c.vx, c.vz);
        c.driver = Driver::None;
        c.throttle = 0.0;
        c.steer = 0.0;
        c.push = false;
        c.down = c.down.max(0.01);
        let p = &mut s.player;
        p.car = None;
        p.board = None;
        p.x = x + h.sin() * 0.9;
        p.z = z + h.cos() * 0.9;
        s.world.collide_circle(&mut s.player.x, &mut s.player.z, 0.4);
        let p = &mut s.player;
        p.y = footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y;
        p.heading = h;
        p.kx = vx * 0.75;
        p.kz = vz * 0.75;
        p.vy = 2.0 + knock * 0.12;
        p.speed = 0.0;
        self.thrown += 1;
        s.show(Fx::Sound { name: "thud", vol: 1.0 });
        s.cam.shake = s.cam.shake.max(0.3);
        s.knock_player(1.4 + knock * 0.04);
        s.hurt_player(((knock - moto::THROW) * 2.2).min(45.0));
    }

    /// One of the lads off his bike (`thrown`: knocked off it, into a ragdoll; else he got off,
    /// as when Ladjo pulls him off with F): he is on foot as himself, and comes for Ladjo when he
    /// is up. `by_player`: Ladjo did it (a crime, when he was thrown).
    fn rider_off(&mut self, s: &mut Sim, i: usize, thrown: bool, by_player: bool) {
        let c = &mut s.cars[i];
        let Some(look) = c.rider.take() else { return };
        let (x, z, h, vx, vz, id) = (c.x, c.z, c.h, c.vx, c.vz, c.id);
        c.driver = Driver::None;
        c.ai = None;
        c.throttle = 0.0;
        c.steer = 0.0;
        c.push = false;
        c.hb = true;
        if thrown && c.speed() > 2.0 {
            c.down = c.down.max(0.01);
        }
        let who = self.riders.iter().find(|r| r.id == id).map_or("", |r| LADS[r.lad].who);
        let rec = self.riders.iter().find(|r| r.id == id).map(|r| r.rec);
        self.riders.retain(|r| r.id != id);
        // off on the bike's left (the side he would get off), clear of it
        let (sx, sz) = (x + h.cos() * 0.9, z - h.sin() * 0.9);
        let idx = s.spawn_human(HKind::Ped, sx, sz);
        let hm = &mut s.humans[idx];
        hm.look = look;
        hm.node = None;
        hm.heading = h;
        hm.y = footing::at(sx, sz, Asker::Walker, Hint::NONE).y;
        let hid = hm.id;
        if thrown {
            hm.kx = vx * 0.8;
            hm.kz = vz * 0.8;
            hm.vy = 2.0;
            s.knock_human(idx, 1.6);
            if by_player {
                s.crime(8.0, 1);
            }
        }
        self.angry.push(Angry { id: hid, who, t: 0.0, hostile: false });
        self.offs += 1;
        // his mates are after Ladjo now
        if let Some(rec) = rec {
            for r in self.riders.iter_mut().filter(|r| r.rec == rec) {
                r.mode = Mode::Buzz;
                r.mode_t = 14.0;
            }
        }
    }

    /// A lad asks to say a line (one at a time, not too often: `story/director/days.rs` says it).
    fn bark(&mut self, s: &mut Sim, who: &'static str, say: Say) {
        if who.is_empty() || self.bark_cd > 0.0 || s.asked.stand_down {
            return;
        }
        let key = say.key(who);
        s.cued().cue(crate::sim::Cue::Bark(who, key));
        self.last_bark = key;
        self.barks += 1;
        self.bark_cd = 9.0;
    }

    /// Where bike `k` is left: the nearest open, level ground to its spot (`DUMPS`), nothing
    /// solid within a bike's length; found once its ground is made.
    fn dump_spot(&mut self, s: &mut Sim, k: usize) -> Option<(f32, f32)> {
        if let Some(p) = self.dumps.get(k).and_then(|d| d.2) {
            return Some(p);
        }
        let d = &DUMPS[k];
        if !s.world.cells.contains_key(&crate::grid::cell_of(d.x, d.z)) {
            return None;
        }
        let gy = |x: f32, z: f32| crate::world::ground_y(x, z);
        let open = |s: &Sim, x: f32, z: f32| {
            let (mut qx, mut qz) = (x, z);
            let y = gy(x, z);
            s.world.collide_circle(&mut qx, &mut qz, 1.2).is_none() && !s.world.inside_solid(x, z, 1.1) && [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().all(|(dx, dz)| (gy(x + dx, z + dz) - y).abs() < 0.2)
        };
        let mut found = None;
        'rings: for ring in 0..20 {
            let n = (ring * 6).max(1);
            for j in 0..n {
                let a = j as f32 / n as f32 * std::f32::consts::TAU;
                let (x, z) = (d.x + a.sin() * ring as f32 * 1.5, d.z + a.cos() * ring as f32 * 1.5);
                if open(s, x, z) {
                    found = Some((x, z));
                    break 'rings;
                }
            }
        }
        if let Some(e) = self.dumps.get_mut(k) {
            e.2 = found;
        }
        found
    }

    /// Puts bike `k` on its spot now (`now`: even in sight: the harness's jump to it).
    fn dump_put(&mut self, s: &mut Sim, k: usize, now: bool) {
        let (px, pz) = (s.player.x, s.player.z);
        let Some((x, z)) = self.dump_spot(s, k) else { return };
        let dist = (x - px).hypot(z - pz);
        if !now && (dist > DUMP_ON || (dist < 110.0 && s.in_sight(x, z, 1.5))) {
            return;
        }
        let id = s.spawn_car(CarKind::Moto, x, z, DUMPS[k].h, MOTO_COLORS[(k * 2 + 1) % MOTO_COLORS.len()]);
        if let Some(c) = s.car_mut(id) {
            // (scuffed, but left as it is a while: not tidied away)
            c.pristine = true;
        }
        self.dumps[k].0 = Some(id);
    }

    /// The bikes left about: put there when he comes near (out of sight), gone for good once
    /// somebody has ridden one off or it is wrecked.
    fn dumps_tick(&mut self, s: &mut Sim) {
        let (px, pz) = (s.player.x, s.player.z);
        for (k, d) in DUMPS.iter().enumerate() {
            let (car, gone, _) = self.dumps[k];
            if gone {
                continue;
            }
            if let Some(id) = car {
                match s.car_index(id) {
                    Some(i) => {
                        let c = &s.cars[i];
                        let at = self.dumps[k].2.unwrap_or((d.x, d.z));
                        if c.driver != Driver::None || c.wreck || (c.x - at.0).hypot(c.z - at.1) > 6.0 {
                            self.dumps[k] = (None, true, None);
                        }
                    }
                    // (let go with its cell: put back when he comes again)
                    None => self.dumps[k].0 = None,
                }
                continue;
            }
            if (d.x - px).hypot(d.z - pz) < DUMP_ON {
                self.dump_put(s, k, false);
            }
        }
    }

    /// The lads come out onto a rec when he comes near it (by day), and go when he is well away.
    fn recs_tick(&mut self, s: &mut Sim) {
        let (px, pz) = (s.player.x, s.player.z);
        let day = (OUT_FROM..OUT_TILL).contains(&s.hour);
        for (k, r) in recs().iter().enumerate() {
            let d = (r.x - px).hypot(r.z - pz);
            if self.out[k] {
                if d > LET_GO {
                    let gone: Vec<u32> = self.riders.iter().filter(|q| q.rec == k).map(|q| q.id).collect();
                    for id in gone {
                        if let Some(i) = s.car_index(id) {
                            if s.in_sight(s.cars[i].x, s.cars[i].z, 1.5) && (s.cars[i].x - px).hypot(s.cars[i].z - pz) < 80.0 {
                                self.pops += 1;
                            }
                            s.cars[i].dead = true;
                        }
                    }
                    self.riders.retain(|q| q.rec != k);
                    self.out[k] = false;
                }
                continue;
            }
            // (the building site's ground only once its works have shut)
            if d > COME_ON || !day || s.asked.stand_down || (r.site && crate::site::works_open(s.hour)) {
                continue;
            }
            // each on the loop, spread round it, and (near to) out of his sight
            let mut put = 0;
            for j in 0..r.riders as u32 {
                let a = j as f32 / r.riders as f32 * std::f32::consts::TAU + (hash(k as i32, j as i32, 0x5c4a) % 100) as f32 * 0.01;
                let lane = 0.78 + 0.14 * (j % 3) as f32;
                let (x, z) = (r.x + r.rx * lane * a.cos(), r.z + r.rz * lane * a.sin());
                if (x - px).hypot(z - pz) < 110.0 && s.in_sight(x, z, 1.5) {
                    continue;
                }
                // (all one way round: head on, two of them met at 20 m/s)
                let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
                // heading along the loop (the way round it goes)
                let (tx, tz) = (-r.rx * a.sin() * dir, r.rz * a.cos() * dir);
                let h = tx.atan2(tz);
                let lad = (k + j as usize) % LADS.len();
                let id = s.spawn_car(CarKind::Moto, x, z, h, MOTO_COLORS[(k + j as usize * 2) % MOTO_COLORS.len()]);
                let n = hash(j as i32, k as i32, 0x3b1d);
                if let Some(c) = s.car_mut(id) {
                    c.driver = Driver::Ai;
                    c.hb = false;
                    c.pristine = false;
                    c.rider = Some(LADS[lad].look);
                }
                self.riders.push(Rider { id, rec: k, lad, dir, lane, mode: Mode::Lap, mode_t: 3.0 + (n % 50) as f32 * 0.1, pace: 9.0 + (n % 40) as f32 * 0.1, stuck: 0.0, rev: 0.0, n });
                put += 1;
            }
            if put > 0 {
                self.out[k] = true;
            }
        }
    }

    /// The lads ride: round the loop at their pace, now and then a wheelie, a slide or a stop;
    /// at him when they are riled; out of each other's way and off people; shouting at him.
    fn ride_tick(&mut self, s: &mut Sim, dt: f32) {
        let (px, pz) = (s.player.x, s.player.z);
        let on_bike = s.player_car().is_some_and(|i| s.cars[i].is_moto());
        let on_foot = s.player.car.is_none() && !s.player.dead;
        let mut said: Option<(&'static str, Say)> = None;
        // (the lads whose mate's bike he rode off on shout about it, once)
        if let Some(i) = s.player_car() {
            let id = s.cars[i].id;
            if s.cars[i].is_moto() && !self.nicked.contains(&id) && self.angry.iter().any(|a| a.t < 30.0) && s.cars[i].speed() > 3.0 {
                self.nicked.push(id);
                if let Some(r) = self.riders.iter().min_by(|a, b| self.dist_to(s, a.id, px, pz).total_cmp(&self.dist_to(s, b.id, px, pz))) {
                    said = Some((LADS[r.lad].who, Say::Nicked));
                }
            }
        }
        for q in 0..self.riders.len() {
            let r = &self.riders[q];
            let Some(i) = s.car_index(r.id) else { continue };
            if s.cars[i].driver != Driver::Ai {
                continue;
            }
            let (cx, cz, ch, v) = (s.cars[i].x, s.cars[i].z, s.cars[i].h, s.cars[i].fwd());
            let (mode, mode_t) = next_mode(r, self.t, dt);
            // where it is going: a point along the loop ahead of it; at him, riled
            let dpl = (px - cx).hypot(pz - cz);
            let (tx, tz) = make_for(r, mode, (cx, cz), (px, pz), !s.player.dead);
            let err = wrap_angle((tx - cx).atan2(tz - cz) - ch);
            let mut steer = (err * 2.0).clamp(-1.0, 1.0);
            let mut tgt = match mode {
                Mode::Lap => r.pace,
                Mode::Wheelie => r.pace + 2.0,
                Mode::Skid => r.pace,
                Mode::Idle => 0.0,
                Mode::Buzz => 12.0,
            };
            if err.abs() > 0.7 {
                tgt = tgt.min(6.0);
            }
            // out of each other's way, and never into anybody
            let close;
            (tgt, steer, close) = keep_clear(s, i, err, tgt, steer);
            let (mut throttle, mut hb, mut push) = (if v < tgt { 1.0 } else if close && v > tgt { -1.0 } else if v > tgt + 2.0 { -0.6 } else { 0.25 }, false, false);
            match mode {
                Mode::Wheelie => push = err.abs() < 0.4,
                Mode::Skid if v > 5.0 => {
                    hb = true;
                    steer = r.dir;
                    throttle = 0.6;
                }
                Mode::Idle => {
                    throttle = if v > 0.5 { -1.0 } else { 0.0 };
                    hb = v < 1.0;
                }
                _ => {}
            }
            // stuck on something: back off it a little, turned the other way
            let mut stuck = r.stuck;
            let mut rev = r.rev - dt;
            if rev > 0.0 {
                throttle = -1.0;
                steer = -steer.signum();
                hb = false;
            } else if throttle > 0.5 && v.abs() < 0.6 && mode != Mode::Idle {
                stuck += dt;
                if stuck > 1.5 {
                    stuck = 0.0;
                    rev = 1.4;
                }
            } else {
                stuck = 0.0;
            }
            // shouting: at him going by on foot, asking for a go when he has a bike, at him riled
            if said.is_none() && dpl < 18.0 && self.bark_cd <= 0.0 {
                let who = LADS[r.lad].who;
                said = if mode == Mode::Buzz {
                    Some((who, Say::Angry))
                } else if on_bike {
                    Some((who, Say::Gizza))
                } else if on_foot {
                    Some((who, Say::Heckle))
                } else {
                    None
                };
            }
            let c = &mut s.cars[i];
            c.throttle = throttle;
            c.steer = steer;
            c.hb = hb;
            c.push = push;
            let r = &mut self.riders[q];
            r.mode = mode;
            r.mode_t = mode_t;
            r.stuck = stuck;
            r.rev = rev;
            if mode == Mode::Buzz && mode_t <= 0.0 {
                r.mode = Mode::Lap;
            }
        }
        self.riders.retain(|r| s.cars.iter().any(|c| c.id == r.id));
        if let Some((who, say)) = said {
            self.bark(s, who, say);
        }
    }

    fn dist_to(&self, s: &Sim, id: u32, x: f32, z: f32) -> f32 {
        s.cars.iter().find(|c| c.id == id).map_or(f32::MAX, |c| (c.x - x).hypot(c.z - z))
    }

    /// The lads knocked off: up again, they come for him (once), shouting.
    fn angry_tick(&mut self, s: &mut Sim, dt: f32) {
        let mut hostile = vec![];
        for a in self.angry.iter_mut() {
            a.t += dt;
        }
        self.angry.retain(|a| s.humans.iter().any(|h| h.id == a.id && !h.dead));
        for a in self.angry.iter_mut().filter(|a| !a.hostile && a.t > 0.6) {
            if s.humans.iter().any(|h| h.id == a.id && h.rag.is_none()) {
                a.hostile = true;
                hostile.push((a.id, a.who));
            }
        }
        for (id, who) in hostile {
            if !s.asked.stand_down {
                crate::fight::with(s, |b, s| b.make_hostile(s, id, Style::Brawler, "a lad off his bike"));
            }
            self.bark_cd = 0.0;
            self.bark(s, who, Say::Angry);
        }
    }

    /// The harness's `moto` commands (harness/docs/moto.md).
    fn command(&mut self, s: &mut Sim, args: &[&str]) {
        let n = |k: usize, d: f32| args.get(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
        match args.first().copied().unwrap_or("") {
            // `moto rec <k> [dist]`: stood `dist` m (45) south of rec `k`'s middle, facing it
            "rec" => {
                let Some(r) = recs().get(n(1, 0.0) as usize) else { return crate::js::error("moto rec: no such rec") };
                let d = n(2, 45.0);
                let (x, z) = (r.x, r.z + d);
                s.stand(x, z, std::f32::consts::PI);
                s.cam.yaw = std::f32::consts::PI;
            }
            // `moto dump <k> [dist]`: stood `dist` m (5) west of parked bike `k`, facing it (it is
            // put there at once if it is not there yet: a jump is a new picture)
            "dump" => {
                let k = n(1, 0.0) as usize;
                let Some(d) = DUMPS.get(k) else { return crate::js::error("moto dump: no such spot") };
                s.stand(d.x, d.z, 0.0);
                if self.dumps.len() != DUMPS.len() {
                    self.dumps = vec![(None, false, None); DUMPS.len()];
                }
                let Some((x, z)) = self.dump_spot(s, k) else { return crate::js::error("moto dump: no open ground there") };
                let back = n(2, 5.0);
                s.stand(x - back, z, std::f32::consts::FRAC_PI_2);
                s.cam.yaw = std::f32::consts::FRAC_PI_2;
                let (car, gone, _) = self.dumps[k];
                if !gone && car.and_then(|id| s.car_index(id)).is_none() {
                    self.dump_put(s, k, true);
                }
            }
            // `moto here [colour]`: a bike 3 m in front of him, side on
            "here" => {
                let (h, x, z) = (s.player.heading, s.player.x, s.player.z);
                let col = MOTO_COLORS[n(1, 0.0) as usize % MOTO_COLORS.len()];
                s.spawn_car(CarKind::Moto, x + h.sin() * 3.0, z + h.cos() * 3.0, h + 1.4, col);
            }
            // `moto put <x> <z> <heading> [colour]`: a bike stood at a point, on its stand
            "put" if args.len() >= 4 => {
                let col = MOTO_COLORS[n(4, 0.0) as usize % MOTO_COLORS.len()];
                s.spawn_car(CarKind::Moto, n(1, 0.0), n(2, 0.0), n(3, 0.0), col);
            }
            // `moto at <right> <ahead>`: him stood that far from the nearest bike nobody is on
            // (metres to its right and ahead of its middle), facing it
            "at" if args.len() >= 3 => {
                let (px, pz) = (s.player.x, s.player.z);
                let Some(c) = s.cars.iter().filter(|c| c.is_moto() && c.driver == Driver::None).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz))) else { return crate::js::error("moto at: no bike") };
                let (cx, cz) = (c.x, c.z);
                let (x, z) = c.local(n(1, 0.0), n(2, 0.0));
                let h = (cx - x).atan2(cz - z);
                s.stand(x, z, h);
                s.cam.yaw = h;
            }
            // `moto ride [colour]`: a bike under him, facing his way, and him on it at once
            "ride" => {
                let (h, x, z) = (s.player.heading, s.player.x, s.player.z);
                s.stand(x, z, h);
                let id = s.spawn_car(CarKind::Moto, x, z, h, MOTO_COLORS[n(1, 0.0) as usize % MOTO_COLORS.len()]);
                if let Some(i) = s.car_index(id) {
                    s.cars[i].pristine = false;
                    s.seat_player(i);
                    s.cam.yaw = h;
                }
            }
            // `moto aim`: him and the camera turned to the nearest lad on a bike (to shoot at)
            "aim" => {
                let (px, pz) = (s.player.x, s.player.z);
                if let Some(c) = s.cars.iter().filter(|c| c.is_moto() && c.rider.is_some()).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz))) {
                    let (tx, tz) = (c.x + c.vx * 0.15, c.z + c.vz * 0.15);
                    let h = (tx - px).atan2(tz - pz);
                    s.player.heading = h;
                    s.cam.yaw = h;
                    // (the camera looks down at him from a little above his head: down just
                    // enough that the line of fire meets the rider rather than the grass)
                    s.cam.pitch = (0.8 / (tx - px).hypot(tz - pz).max(4.0)).atan();
                }
            }
            // `moto off`: the nearest lad on a bike is knocked off it (as if hit)
            "off" => {
                let (px, pz) = (s.player.x, s.player.z);
                if let Some(i) = (0..s.cars.len()).filter(|i| s.cars[*i].is_moto() && s.cars[*i].rider.is_some()).min_by(|a, b| (s.cars[*a].x - px).hypot(s.cars[*a].z - pz).total_cmp(&(s.cars[*b].x - px).hypot(s.cars[*b].z - pz))) {
                    self.rider_off(s, i, true, true);
                }
            }
            // `moto throw [knock]`: him thrown off the bike he is on, as by a knock of `knock` m/s
            "throw" => {
                if let Some(i) = s.player_car().filter(|i| s.cars[*i].is_moto()) {
                    s.cars[i].knock = n(1, 9.0);
                }
            }
            w => crate::js::error(&format!("moto: unknown \"{w}\" (or too few numbers)")),
        }
    }

    /// The snapshot fields (harness/docs/moto.md).
    fn snapshot(&self, s: &Sim) -> String {
        let (px, pz) = (s.player.x, s.player.z);
        let mine = s.player_car().map(|i| &s.cars[i]).filter(|c| c.is_moto());
        let near_rec = recs().iter().enumerate().map(|(k, r)| (k, (r.x - px).hypot(r.z - pz))).min_by(|a, b| a.1.total_cmp(&b.1));
        let bikes = s.cars.iter().filter(|c| c.is_moto());
        let near = bikes.clone().filter(|c| Some(c.id) != s.player.car).map(|c| (c.x - px).hypot(c.z - pz)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m });
        // (the bike he last got on or off, and where it stood then)
        let mounted = crate::sim::moto::last_mount(s).and_then(|(id, x, z, _)| s.car_index(id).map(|i| (&s.cars[i], x, z)));
        let nearest_rider = self.riders.iter().min_by(|a, b| self.dist_to(s, a.id, px, pz).total_cmp(&self.dist_to(s, b.id, px, pz)));
        format!(
            ",\"moto_on\":{},\"moto_kmh\":{:.0},\"moto_lean\":{:.1},\"moto_wheelie\":{:.1},\"moto_soft\":{},\
                \"moto_thrown\":{},\"moto_near\":{:.1},\"motos\":{},\"moto_parked\":{},\"moto_down\":{},\
                \"car_soft\":{},\"scram_rec\":\"{}\",\"scram_rec_dist\":{:.0},\"scram_riders\":{},\
                \"scram_mode\":\"{}\",\"scram_moving\":{},\"scram_off\":{},\"scram_angry\":{},\"scram_bark\":\"{}\",\
                \"scram_barks\":{},\"scram_pops\":{},\"dumps_gone\":{},\"moto_lock\":{:.1},\"moto_mount\":\"{}\",\
                \"moto_shift\":{:.2},\"moto_mount_lean\":{:.1}",
            mine.is_some(),
            mine.map_or(0.0, |c| c.speed() * 3.6),
            mine.map_or(0.0, |c| c.lean.to_degrees()),
            mine.map_or(0.0, |c| c.pitch.to_degrees()),
            mine.is_some_and(|c| c.soft),
            self.thrown,
            near,
            bikes.clone().filter(|c| (c.x - px).hypot(c.z - pz) < 250.0).count(),
            bikes.clone().filter(|c| c.driver == Driver::None && c.down <= 0.0 && (c.x - px).hypot(c.z - pz) < 250.0).count(),
            bikes.clone().filter(|c| c.down > 0.5 && (c.x - px).hypot(c.z - pz) < 250.0).count(),
            s.player_car().is_some_and(|i| s.cars[i].soft),
            near_rec.filter(|r| r.1 < LET_GO).map_or("", |r| recs()[r.0].name),
            near_rec.map_or(-1.0, |r| r.1),
            self.riders.len(),
            nearest_rider.map_or("", |r| r.mode.key()),
            self.riders.iter().filter(|r| s.car_index(r.id).is_some_and(|i| s.cars[i].speed() > 2.0)).count(),
            self.offs,
            self.angry.iter().filter(|a| a.hostile).count(),
            self.last_bark,
            self.barks,
            self.pops,
            self.dumps.iter().filter(|d| d.1).count(),
            mine.map_or(0.0, |c| c.lock.to_degrees()),
            crate::sim::moto::last_mount(s).map_or("", |m| m.3),
            mounted.map_or(-1.0, |(c, x, z)| (c.x - x).hypot(c.z - z)),
            mounted.map_or(0.0, |(c, _, _)| c.lean.to_degrees()),
        )
    }
}

/// The snapshot fields the scramblers add.
pub(crate) const SNAPSHOT_KEYS: &[&str] = &[
    "moto_on", "moto_kmh", "moto_lean", "moto_wheelie", "moto_soft", "moto_thrown", "moto_near", "motos",
    "moto_parked", "moto_down", "car_soft", "scram_rec", "scram_rec_dist", "scram_riders", "scram_mode",
    "scram_moving", "scram_off", "scram_angry", "scram_bark", "scram_barks", "scram_pops", "dumps_gone",
    "moto_lock", "moto_mount", "moto_shift", "moto_mount_lean",
];

/// The shell's handle on the bikes and the lads (`feature::Feature`).
pub(crate) struct Scramblers;

impl crate::feature::Feature for Scramblers {
    fn name(&self) -> &'static str {
        "scramblers"
    }
    fn commands(&self) -> &'static [&'static str] {
        &["moto"]
    }
    fn command(&mut self, cx: &mut crate::feature::Cx, _line: &str, args: &[&str]) {
        with(cx.sim, |st, s| st.command(s, args));
    }
    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }
    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        match sim.parts.get::<Scram>() {
            Some(st) => st.snapshot(sim),
            None => Scram::default().snapshot(sim),
        }
    }
    /// The two-strokes: the one he is on, and the loudest of the others about.
    fn frame(&mut self, cx: &mut crate::feature::Cx) {
        let s = &*cx.sim;
        let (px, pz) = (s.player.x, s.player.z);
        let mine = s.player_car().map(|i| &s.cars[i]).filter(|c| c.is_moto() && c.down <= 0.0);
        let theirs = s
            .cars
            .iter()
            .filter(|c| c.is_moto() && c.driver == Driver::Ai && Some(c.id) != s.player.car)
            .map(|c| (c.fwd(), c.throttle.max(0.0), (1.0 - (c.x - px).hypot(c.z - pz) / 140.0).max(0.0).powf(1.6)))
            .max_by(|a, b| a.2.total_cmp(&b.2));
        let (tv, tt, tvol) = theirs.unwrap_or((0.0, 0.0, 0.0));
        crate::js::motos(mine.map_or(0.0, |c| c.fwd()), mine.map_or(0.0, |c| c.throttle.max(0.0)), mine.is_some() as u8 as f32, tv, tt, tvol);
    }
}

/// For the tests: the scramblers' state, to set up and to read.
#[cfg(test)]
fn lads(s: &mut Sim) -> &mut Scram {
    s.parts.own()
}

#[cfg(test)]
fn kept(s: &Sim) -> &Scram {
    s.parts.get().expect("the scramblers have not been stepped")
}

#[cfg(test)]
mod tests;
