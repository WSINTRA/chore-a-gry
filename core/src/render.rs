//! Maps simulation state onto the nodes of a `gfx::Scene`, which each client mirrors into its
//! engine. Everything that moves is posed here, so both clients animate identically.
use crate::footing::{self, Asker, Hint};
use crate::beasts::{animate_dog, animate_hare, animate_horse, animate_sheep, build_horse, build_rig, build_sheep, harness_surfs, rig_surf, DogMood, HorseAnim, HorseGfx, HorsePoints, Rig, RigSurf, SheepAnim, SheepGfx, SheepWhole};
use crate::animals::CoursePhase;
use crate::gfx::{Light, LightKind, Mat, Mats};
use crate::jobs::{LoadView, RiderState};
use crate::meshgen::{self, Bone, Geo, Model, Parts, PropModel};
use crate::math::{V3, v3};
use crate::models::{weapon_fore_hand, weapon_geo, windbreak_parts, ELBOW, FOOT, HAND, HIP_X, HIP_Y, KNEE, NECK, SHOULDER_X, SHOULDER_Y, WEAPON_SHAPES};
use crate::ragdoll::{self, Ragdoll};
use crate::sim::*;
use crate::tex::{tile_m, T_WATER};
use crate::world::{ground_y, PropKind};
use crate::gfx::{Mesh, Scene};
use crate::gesture::Perform;
pub(crate) use crate::gfx::{Surf, Surfs, H};
use nalgebra::{Matrix3, Matrix4, Rotation3, UnitQuaternion, Vector3};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::f32::consts::PI;

// The renderer's parts, a file each, in alphabetical order (the order of `mod` lines means
// nothing: a new one goes in its place in the alphabet, not at the end).
/// The movement-quality probe: reads the figures as drawn (harness/docs/animq.md).
pub(crate) mod animq;
/// The animation audit's pose layer (`node harness/anim.mjs`, harness/docs/anim.md): test builds
/// only, run by hand, never by `cargo test`'s default run.
#[cfg(test)]
mod animqa;
/// Pose blending: easing, tweens, springs, masks, crossfades, inertialization, the snap measure.
pub(crate) mod blend;
mod cars;
use cars::*;
pub(crate) use cars::{car_frame, model_set};
/// The soft clocks' hands and ants (`clocks.rs`).
mod clocks;
/// The derby's arena, and its bangers' numbers and dents (`derby.rs`).
mod derby;
/// The automatic sliding doors (the supermarkets'), opened as people come up to them.
mod doors;
/// A trap's driver by his pace and effort (the rule `drive`).
pub(crate) mod drive;
/// The player at the wheel sits to what his car does (the rule `drivelife`).
mod drivelife;
// the three eggs' things (`eggs.rs`): clock trees, the mushrooms, the bag, the Genie's funnel
mod eggs;
mod far;
use far::*;
pub(crate) use far::FAR_SINK;
/// FARM: the farm vehicles' own parts, and whoever is on the tractor or the quad (`farmyard.rs`).
mod farmgfx;
// BOXING HOOK, GANG HOOK, PREJUDICE HOOK: the ring, Mallone's boards, the Gazette's billboards
pub mod fightgfx;
/// The townsfolk's things: the pram, the trolley, the busker's guitar and case.
mod folk;
/// The notes and the cap in the hands of a trotting match's gestures.
mod held;
/// A car up and down a kerb on its springs (the rule `kerbspring`).
mod kerbspring;
mod lights;
use lights::*;
/// MANTLE: getting up onto a wall or a car's roof drawn as a climb (`render/mantle.rs`).
mod mantle;
/// SCRAMBLERS: the bikes and the lads riding them (`scramblers.rs`).
mod motolife;
mod motos;
/// MOVES: the player's body for the sprint, jumps and rolls (`render/moves.rs`).
mod moves;
mod people;
pub(crate) use people::*;
/// The pickups' glow after dark.
mod pickglow;
/// SCOOTERS: the old lads' mobility scooters under them on the pavements.
mod scooters;
/// The traffic signals' and the level crossings' lamps, and the crossings' booms.
mod signals;
/// The building site's watchman's dog.
mod sitegfx;
mod stealthgfx;
/// The stinger across the road (`stinger.rs`).
mod stingergfx;
mod strays;
/// What he keeps his cob with, in his hands and on the ground (`gesture/tend.rs`).
mod tack;
/// The match on a pub's outdoor screen (`garden.rs`).
mod telly;
mod traps;
/// The tractor, the quad and the scooter in a turn: the machine rolls out, the rider leans in.
mod turnroll;
use traps::*;
/// His varder's doors and lamp, him inside it, the marker at its steps (`crate::varder`).
mod vardergfx;
#[cfg(test)]
pub(crate) use people::Drawn;

use crate::math::{rot_x, rot_y, rot_z, smooth};
use crate::math::wrap_angle_euclid;

pub(crate) fn mesh_node(scene: &mut Scene, surfaces: Surfs, shadows: bool) -> H {
    scene.mesh(surfaces, shadows)
}

pub(crate) fn parts_surfaces(mats: &Mats, mut p: Parts) -> Surfs {
    let mut s = vec![];
    // (the near-only things with the rest, where they are not drawn by distance: `sync_cells`)
    if !p.near.is_empty() {
        let near = std::mem::take(&mut p.near);
        p.solid.append(&near, &Matrix4::identity());
    }
    if !p.solid.is_empty() {
        s.push((p.solid.build(), mats.solid.clone()));
    }
    if !p.gloss.is_empty() {
        s.push((p.gloss.build(), mats.gloss.clone()));
    }
    if !p.glow.is_empty() {
        s.push((p.glow.build(), mats.glow.clone()));
    }
    if !p.lamp.is_empty() {
        s.push((p.lamp.build(), mats.lamp.clone()));
    }
    let [_, mid, _] = p.trees;
    let [_, veg, _] = p.veg;
    for (id, g) in p.tex.into_iter().chain((!mid.is_empty()).then(|| (crate::tex::T_TREES, mid))).chain(veg) {
        if !g.is_empty() {
            s.push((g.build(), mats.tex[id].clone()));
        }
    }
    for (id, g) in p.glass {
        if !g.is_empty() {
            s.push((g.build(), Mat::Glass(id)));
        }
    }
    for (k, g) in p.water {
        if !g.is_empty() {
            s.push((g.build(), Mat::Water(k)));
        }
    }
    s
}

/// Out to here a map cell's trees are drawn in full, and from here in their far form (metres
/// from the middle of the cell's trees; a cell is 80 m across).
const TREE_LOD: [f32; 2] = [85.0, 200.0];
/// Out to here a map cell's small near-only things are drawn (`Parts::near`: a farmyard's kit and
/// clutter), metres from their middle.
pub(crate) const NEAR_LOD: f32 = 170.0;
/// Width of the cross-fade between two levels.
const TREE_FADE: f32 = 10.0;
/// A job marker whose middle the camera is this near (metres, on the ground) is not drawn: its
/// beacon and column of light would fill the screen.
const MARKER_CLEAR: f32 = 3.5;

fn parts_node(scene: &mut Scene, mats: &Mats, p: Parts, shadows: bool) -> H {
    let s = parts_surfaces(mats, p);
    mesh_node(scene, s, shadows)
}

pub(crate) fn pivot(scene: &mut Scene) -> H {
    scene.pivot()
}

pub(crate) fn set(scene: &mut Scene, h: H, pos: V3, rot: UnitQuaternion<f32>) {
    scene.node(h).set_position(pos).set_rotation(rot);
}

fn diamond(g: &mut Geo, r: f32) {
    g.prism(&Matrix4::new_translation(&v3(0.0, -r, 0.0)), 0.0, r, r, 6, false);
    g.prism(&Matrix4::identity(), r, 0.0, r, 6, false);
}

// ---------------------------------------------------------------------------------------------
// Scene objects
// ---------------------------------------------------------------------------------------------

/// Close enough to the camera for a face and fingers to be worth moving.
fn near_cam(cam: V3, p: V3) -> bool {
    (p.x - cam.x).hypot(p.z - cam.z) < crate::face::NEAR
}

/// The passes of posing (`Render::sync`), in the order they run. Posing names its pass when it
/// registers (`render::POSING`); within a pass it runs in the order registered. The told golden
/// (`app/tests.rs`) pins the order: add a pass only where the order needs one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pass {
    /// The map's cells (sets `Posing::moved`), the sliding doors.
    Ground,
    /// The lights, how far indoors the camera is, the animals, the guard dogs, the strays.
    Around,
    /// The far map; the boxing's, gang's and prejudice's things (these may change the `Sim`).
    Far,
    /// The cars (sets the views and `Posing::seats`), the people, the street's screens, clocks
    /// and signals.
    Street,
    /// The rider and the player; the props, pickups, rockets, helicopter and effects.
    Player,
}

impl Pass {
    pub(crate) const ALL: [Pass; 5] = [Pass::Ground, Pass::Around, Pass::Far, Pass::Street, Pass::Player];
}

/// What posing in one frame may reach, and what one pass hands on to a later one.
pub(crate) struct Posing<'a> {
    scene: &'a mut Scene,
    sim: &'a mut Sim,
    dt: f32,
    /// the street lamps lit (dusk to dawn)
    lamps_on: bool,
    /// whether any map cell came or went (`Pass::Ground`)
    moved: bool,
    /// the views the cars were posed with (`Pass::Street`), for the rider and the player
    board: Option<BoardView>,
    rider: Option<crate::jobs::RiderView>,
    load: LoadView,
    /// where the player sits, as the cars found him (`Pass::Street`)
    seats: Option<Seats>,
}

/// Posing in one pass: one registered entry of `render::POSING`.
pub(crate) type Pose = fn(&mut Render, &mut Posing<'_>);

/// The posing of the scene, each file's own list (`POSES`) under its file's name, in
/// registration order: by pass (`Pass::ALL`) and within a pass in this order, these lists one
/// after another. The order is what happens (a later pose sees what an earlier one did), so do
/// not sort or reorder: a new feature's posing adds its list as a line at the end, saying beside
/// it what it must come after, and its name to `tests::posing_runs_in_the_order_registered`.
/// (Here, not in `feature.rs`, as its state is a field of `Render` anyway; this keeps the
/// renderer out of the features' dependency cycle.)
const POSING: &[(&str, &[(Pass, Pose)])] = &[
    // the renderer's own, first in every pass: the cells, the lights, the animals, the cars
    // (which say where the player sits), the people, the player, the props and the effects
    ("render", POSES),
    // Ground: once the cells are in
    ("doors", doors::POSES),
    // Around: after the lights and the animals
    ("stealthgfx", stealthgfx::POSES),
    ("strays", strays::POSES),
    // Far: the far map, then the boxing's, gang's and prejudice's things
    ("far", far::POSES),
    ("fightgfx", fightgfx::POSES),
    // Street: after the cars and the people
    ("telly", telly::POSES),
    ("clocks", clocks::POSES),
    ("signals", signals::POSES),
    // Street: after the cars have said where the player sits, which this puts right on a bike
    ("motos", motos::POSES),
    // Player: after the player's, whom it may hide
    ("vardergfx", vardergfx::POSES),
    // Player: after the player's and the effects' (the funnel hangs on his figure as posed)
    ("eggs", eggs::POSES),
    // Around: after the animals and the guards' dogs, as the watchman's dog is one of them
    ("sitegfx", sitegfx::POSES),
    // Player: after the player's, in whose hands it goes
    ("tack", tack::POSES),
    // Street: after the cars, whose figures it marks and bends
    ("derby", derby::POSES),
    // Street: after the people, under whom it goes
    ("scooters", scooters::POSES),
    // Player: after the pickups, whose places it follows
    ("pickglow", pickglow::POSES),
    // Street: on the road, after the cars and the people
    ("stingergfx", stingergfx::POSES),
];

/// The renderer's own posing.
pub(crate) const POSES: &[(Pass, Pose)] = &[
    (Pass::Ground, |r, cx| cx.moved = r.sync_cells(cx.scene, cx.sim)),
    (Pass::Around, |r, cx| r.sync_lights(cx.scene, cx.sim)),
    // how far indoors the camera is: a client takes the sky's light down under a roof
    (Pass::Around, |_, cx| cx.scene.indoor = crate::docks::indoor(cx.sim.shot().pos.x, cx.sim.shot().pos.z)),
    (Pass::Around, |r, cx| r.sync_animals(cx.scene, cx.sim, cx.dt)),
    (Pass::Street, |r, cx| {
        cx.board = cx.sim.board_view();
        cx.rider = crate::jobs::of(cx.sim).rider_view(cx.sim);
        cx.load = crate::jobs::of(cx.sim).load_view(cx.sim);
        cx.seats = Some(r.sync_cars(cx.scene, cx.sim, cx.lamps_on, cx.board, &cx.rider, &cx.load, cx.dt));
    }),
    (Pass::Street, |r, cx| r.sync_humans(cx.scene, cx.sim, cx.dt)),
    (Pass::Street, |r, cx| r.sync_cases(cx.scene, cx.sim)),
    (Pass::Player, |r, cx| r.sync_rider(cx.scene, cx.sim, cx.rider, cx.dt)),
    (Pass::Player, |r, cx| {
        let seats = cx.seats.take().expect("the cars are posed before the player");
        r.sync_player(cx.scene, cx.sim, seats, cx.board, &cx.load, cx.dt)
    }),
    (Pass::Player, |r, cx| r.sync_props(cx.scene, cx.sim)),
    (Pass::Player, |r, cx| r.sync_pickups(cx.scene, cx.sim)),
    (Pass::Player, |r, cx| r.sync_rockets(cx.scene, cx.sim)),
    (Pass::Player, |r, cx| r.sync_heli(cx.scene, cx.sim)),
    (Pass::Player, |r, cx| r.sync_effects(cx.scene, cx.sim, cx.dt)),
];

pub struct Render {
    mats: Mats,
    /// where the camera was this frame (faces near it are animated)
    cam: V3,
    /// The sea from the shore out (it stays where it is).
    #[allow(dead_code)]
    ground: H,
    /// The map beyond the loaded cells, at low detail (see `Far`).
    far: Far,
    horses: HashMap<u32, HorseGfx>,
    horse_surf: RigSurf,
    harness_surf: Surfs,
    traps: HashMap<u32, TrapGfx>,
    cart_surf: RigSurf,
    courses: HashMap<u32, CourseGfx>,
    hound_surf: RigSurf,
    hare_surf: RigSurf,
    sheep: HashMap<u32, SheepGfx>,
    sheep_surf: RigSurf,
    sheep_whole: SheepWhole,
    /// unit box in dark leather: reins and slip leads
    line_surf: Mesh,
    cells: HashMap<(i32, i32), H>,
    /// the light sources of the loaded cells (street lamps, shop fronts, windows)
    cell_lights: HashMap<(i32, i32), Vec<Light>>,
    /// the sliding door leaves of the loaded cells
    doors: doors::Doors,
    cars: HashMap<u32, CarGfx>,
    car_surf: HashMap<CarKind, Rc<CarSurf>>,
    /// by character model: 0.. the townspeople and police (`meshgen::person_models`)
    human_surf: HashMap<usize, HumanSurf>,
    /// the weapons, by shape (`models::weapon_geo`)
    gun_surf: Vec<Mesh>,
    /// whoever is being given a lift
    rider: Option<(Look, HumanGfx)>,
    /// the bale in the player's arms
    bale: H,
    /// STORY HOOK: where the player's hands were as he was posed this frame (left, right) and how
    /// far what he reached for is in his right hand (`gesture::Body::hold`): a tether's rope
    /// taken up (`act.rs`)
    player_hands: Option<([V3; 2], f32)>,
    /// the tethers' ropes: by prop, the rope's pieces and its cut end
    ropes: HashMap<u32, (Vec<H>, H)>,
    /// job markers: the whole thing and the beacon that turns in it
    markers: HashMap<u32, (H, H)>,
    beacon_surf: Mesh,
    beam_surf: Mesh,
    /// Hour of the day, 0-24: set by the app before `sync`.
    pub(crate) hour: f32,
    /// Harness: hold every parked car's doors this far open (0..1) and its wheels at this lock
    /// (-1..1), for looking at them.
    pub(crate) show: Option<(f32, f32)>,
    /// STORY HOOK: a cut scene or a conversation: Ladjo's hands are empty.
    pub(crate) story_unarmed: bool,
    /// BOXING HOOK: the ring, Mallone's boards, the Gazette's billboards (`render/fightgfx.rs`).
    pub(crate) extra: fightgfx::Extra,
    /// what the townsfolk carry (`render/folk.rs`)
    folk: folk::FolkGfx,
    /// the old lads' scooters under them (`render/scooters.rs`)
    scooters: scooters::ScooterGfx,
    /// the tractor's, the quad's and the scooters' roll in a turn and their riders' lean (`render/turnroll.rs`)
    turnroll: turnroll::TurnRolls,
    /// the cars' lift by the kerbs under them, on their springs (`render/kerbspring.rs`)
    kerbs: kerbspring::KerbSprings,
    /// the match on the pubs' outdoor screens (`render/telly.rs`)
    telly: telly::TellyGfx,
    /// the soft clocks' hands and ants (`render/clocks.rs`)
    clocks: clocks::ClocksGfx,
    /// the pickups' glow after dark (`render/pickglow.rs`)
    pickglow: pickglow::PickGlow,
    /// the lit lamps of the signals and level crossings, the crossings' booms (`render/signals.rs`)
    signals: signals::SignalsGfx,
    /// MOVES: what the moves' posing carries from frame to frame.
    moves_gfx: moves::MovesGfx,
    /// STEALTH: the warehouse's door, the kennel's gate, the guard dogs (`render/stealthgfx.rs`).
    stealth: stealthgfx::StealthGfx,
    /// The stray dogs of the terraces (`render/strays.rs`).
    strays: strays::StraysGfx,
    /// The stinger across the road (`render/stingergfx.rs`).
    stinger: stingergfx::StingerGfx,
    /// SCRAMBLERS: the bikes and their riders (`render/motos.rs`).
    motos: motos::Motos,
    /// The player's body at the wheel of a car (`render/drivelife.rs`).
    drivelife: drivelife::DriveLife,
    /// His varder's doors and lamp (`render/vardergfx.rs`), and what the story says of them
    /// this frame (set by the app before `sync`).
    varder: vardergfx::VarderGfx,
    pub(crate) varder_show: crate::varder::Show,
    /// The eggs' things (`render/eggs.rs`), and what the feature says of them this frame (handed
    /// over before `sync`, `Feature::pose`).
    eggs: eggs::EggsGfx,
    pub(crate) eggs_show: crate::eggs::Show,
    /// The building site's watchman's dog (`render/sitegfx.rs`), and where the feature says it
    /// is this frame (handed over before `sync`, `Feature::pose`).
    site: sitegfx::SiteGfx,
    pub(crate) site_dog: Option<crate::site::DogView>,
    /// The derby's arena and its bangers' numbers and dents (`render/derby.rs`), and what the
    /// feature says of them this frame (handed over before `sync`, `Feature::pose`).
    derby: derby::DerbyGfx,
    pub(crate) derby_show: crate::derby::Show,
    /// The bucket, brush, hoof pick, mallet and pin he keeps his cob with (`render/tack.rs`).
    tack: tack::Tack,
    /// What the features hand the posing this frame (`Feature::pose`): each feature's posing
    /// takes its own into its field above (`derby_show` ...).
    pub(crate) handed: crate::feature::Handed,
    humans: HashMap<u32, HumanGfx>,
    player: HumanGfx,
    /// PLAY-AS HOOK: whom `player` is drawn as (`Player::look`), and the others built so far,
    /// hidden, by look (`render/people.rs`, `play_look`).
    player_look: Option<CastId>,
    player_others: Vec<(Option<CastId>, HumanGfx)>,
    props: HashMap<u32, H>,
    prop_surf: HashMap<(PropKind, u32), Surfs>,
    load_surf: HashMap<PropKind, Surfs>,
    pickups: HashMap<u32, H>,
    /// The pickups' looks: the heart, the hoody, the ammunition tin (assets/props.py
    /// `pickups`), the cash's glowing token and a work board's marker, the glowing diamond.
    pick_surf: [Surfs; 5],
    rockets: HashMap<u32, H>,
    rocket_surf: Mesh,
    heli: H,
    heli_rotor: H,
    heli_tail: H,
    /// fire, smoke, sparks and the rest (`fx.rs`); its settings are `gfx fx_<name>`
    pub(crate) fx: crate::fx::Effects,
    tracers: Vec<(H, f32)>,
    tracers_cop: Vec<(H, f32)>,
    tr_next: usize,
    trc_next: usize,
    time: f32,
    /// Harness: the deepest any hoof of a horse in the shafts near the camera has been under the
    /// ground since the start, metres (snapshot `hoof_sink`).
    pub(crate) hoof_sink: f32,
    /// Harness: hooves planted on a horsebox's ramp let down (`sim::horsebox::ramp_y`) since the
    /// start: the frames a horse had one there, the deepest one has been into its walking face,
    /// and the most one has stood off it, metres (snapshot `ramp_frames`, `ramp_sink`,
    /// `ramp_float`); and where each horse and its hooves were the frame before (a planted hoof
    /// has not moved while the horse has: a frame the simulation did not step holds them all).
    pub(crate) ramp_hooves: (u32, f32, f32),
    ramp_was: HashMap<u32, ([V3; 4], f32, f32)>,
    /// Harness: the snap measure (`render/blend.rs`) of the player and of the people near the
    /// camera since it was last reset (snapshot `snap_*`, command `snap`).
    pub(crate) snap: blend::SnapStats,
    pub(crate) snap_npc: blend::SnapStats,
    /// Harness: how far the player on foot has been drawn from where the simulation has him,
    /// and how near the screen's edge, since the snap measure was reset (snapshot `drawn_off`,
    /// `drawn_turn`, `screen_edge`).
    pub(crate) drift: blend::Drift,
}

impl Render {
    /// Harness: the inertial blends the player's figure has started (snapshot `blends`).
    /// And the joint that started the last, and the joint-frames held to the most a joint turns.
    pub(crate) fn player_blends(&self) -> (u32, &'static str, u32) {
        let i = &self.player.inertia;
        (i.blends, i.cause, i.held)
    }

    /// Harness: how far open the player's mouth is (his jaw's turn, degrees) and the widest open
    /// of anybody else's whose face is being animated (snapshot fields `mouth`, `mouth_other`);
    /// how far apart the middles of his lips are (mm) and those of whoever else spoke last, in
    /// the last half second (`lips`, `lips_other`; -1 for nobody). Read only.
    pub(crate) fn mouths(&self) -> (f32, f32, f32, f32) {
        let jaw = |g: &HumanGfx| g.face.as_ref().map_or(0.0, |f| f.jaw_now.to_degrees());
        // (the drivers too: the story's driver speaks at the wheel)
        let others = || self.humans.values().chain(self.cars.values().filter_map(|c| c.driver.as_ref()));
        let speaker = others().filter_map(|g| g.face.as_ref()).filter(|f| f.quiet_for < 0.5).min_by(|a, b| a.quiet_for.total_cmp(&b.quiet_for));
        let gap = self.player.face.as_ref().map_or(0.0, |f| f.gap_now * 1000.0);
        (jaw(&self.player), others().map(jaw).fold(0.0, f32::max), gap, speaker.map_or(-1.0, |f| f.gap_now * 1000.0))
    }
}

fn model_surfs(m: PropModel, color: u32) -> Surfs {
    let t = meshgen::prop_tex(m);
    meshgen::prop_models(m)
        .iter()
        .map(|part| {
            let mut g = Geo::default();
            g.append(&part.geo, &Matrix4::new_translation(&part.pivot));
            (g.build(), if part.name.ends_with("_paint") { Mat::Tint(t, color) } else { Mat::Tex(t) })
        })
        .collect()
}

/// One part of a prop's model (its own origin kept: the part is built about it).
fn model_part_surfs(m: PropModel, name: &str) -> Surfs {
    let t = meshgen::prop_tex(m);
    meshgen::prop_models(m).iter().filter(|part| part.name == name).map(|part| (part.geo.clone().build(), Mat::Tex(t))).collect()
}

/// A tether's rope pieces as built (assets/props.py `tether`): `rope` this long along +z, and the
/// cut end `rope_end` this long, its cut face at the far end.
const ROPE_PIECE: f32 = 0.2;
const ROPE_END_LEN: f32 = 0.05;

fn glow_surface(color: u32, f: impl FnOnce(&mut Geo)) -> Mesh {
    let mut g = Geo::default();
    g.uv_fix = Some(crate::meshgen::pal_uv(color));
    f(&mut g);
    g.build()
}

/// The endless ground beyond the generated cells: bare tarmac inland, sand and the North Sea.
/// Tiled so no triangle is huge.
fn sea_node(scene: &mut Scene, mats: &Mats) -> H {
    let mut g = Parts::default();
    let t = 160.0;
    let flat = |g: &mut Geo, tm: f32, x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32| {
        g.quad([v3(x0, y0, z1), v3(x1, y1, z1), v3(x1, y1, z0), v3(x0, y0, z0)], [(x0 / tm, z1 / tm), (x1 / tm, z1 / tm), (x1 / tm, z0 / tm), (x0 / tm, z0 / tm)]);
    };
    let water_m = tile_m(T_WATER).0;
    // the tiles bring their own sands, and the harbour's water and the becks'; the sea is
    // the rest: from the shore out, starting on each four-metre strip of the ground's lattice
    // at the first square whose middle is past the shore, as the tiles stop theirs, so that
    // no water lies on other water. It stays where it is: the sea is the same everywhere.
    let lay = &crate::roads::net().layout;
    let step = crate::roads::ground::STEP;
    for k in -28..28 {
        let (z0, z1) = (k as f32 * t, (k + 1) as f32 * t);
        let strips: Vec<f32> = (0..(t / step) as usize).map(|s| ((lay.shore(z0 + (s as f32 + 0.5) * step) - step * 0.5) / step).ceil() * step).collect();
        let xt = (strips.iter().fold(f32::MIN, |a, b| a.max(*b)) / t).ceil() * t;
        for (s, xs) in strips.iter().enumerate() {
            if *xs < xt {
                let za = z0 + s as f32 * step;
                flat(g.water(crate::gfx::WaterKind::Sea), water_m, *xs, xt, crate::roads::ground::SEA_Y, crate::roads::ground::SEA_Y, za, za + step);
            }
        }
        for i in 0..((3600.0 - xt) / t).ceil() as i32 {
            let x0 = xt + i as f32 * t;
            flat(g.water(crate::gfx::WaterKind::Sea), water_m, x0, x0 + t, -0.5, -0.5, z0, z1);
        }
    }
    let ground = parts_node(scene, &mats, g, false);
    ground
}

/// The police helicopter, hidden: its body, and the main and tail rotors linked to it.
fn heli_nodes(scene: &mut Scene, mats: &Mats) -> (H, H, H) {
    let mut hp = Parts::default();
    hp.col(0x15181d).cuboid(v3(0.0, 0.0, 0.0), v3(1.9, 1.7, 3.6));
    hp.col(0x1b2a38).cuboid(v3(0.0, 0.1, 1.9), v3(1.7, 1.0, 1.2));
    hp.col(0xf0f0f0).cuboid(v3(0.0, -0.2, -0.2), v3(1.92, 0.5, 2.2));
    hp.col(0x15181d).cuboid(v3(0.0, 0.4, -3.7), v3(0.4, 0.5, 4.2));
    hp.col(0xf0f0f0).cuboid(v3(0.0, 1.0, -5.5), v3(0.12, 1.4, 0.7));
    hp.col(0x15181d).cuboid(v3(0.0, 1.05, 0.0), v3(0.2, 0.4, 0.2));
    for sx in [-0.9f32, 0.9] {
        hp.col(0x15181d).cuboid(v3(sx, -1.3, 0.2), v3(0.1, 0.1, 3.2));
        hp.col(0x15181d).cuboid(v3(sx, -1.05, 1.0), v3(0.08, 0.5, 0.08));
        hp.col(0x15181d).cuboid(v3(sx, -1.05, -0.6), v3(0.08, 0.5, 0.08));
    }
    hp.glow(0xff1a1a).cuboid(v3(-0.5, -0.92, 1.2), v3(0.3, 0.14, 0.3));
    hp.glow(0x1a4bff).cuboid(v3(0.5, -0.92, 1.2), v3(0.3, 0.14, 0.3));
    hp.glow(0xfff7d6).cuboid(v3(0.0, -0.8, 1.9), v3(0.5, 0.3, 0.3));
    let heli = parts_node(scene, &mats, hp, true);
    let mut rp = Parts::default();
    rp.col(0x15181d).cuboid(v3(0.0, 0.0, 0.0), v3(11.0, 0.05, 0.34));
    rp.col(0x15181d).cuboid(v3(0.0, 0.0, 0.0), v3(0.34, 0.05, 11.0));
    let heli_rotor = parts_node(scene, &mats, rp, false);
    scene.node(heli_rotor).set_position(v3(0.0, 1.3, 0.0));
    scene.link(heli_rotor, heli);
    let mut tp = Parts::default();
    tp.col(0x15181d).cuboid(v3(0.0, 0.0, 0.0), v3(0.04, 1.8, 0.16));
    let heli_tail = parts_node(scene, &mats, tp, false);
    scene.node(heli_tail).set_position(v3(0.25, 0.5, -5.5));
    scene.link(heli_tail, heli);
    scene.node(heli).set_visibility(false);
    (heli, heli_rotor, heli_tail)
}

impl Render {
    pub fn new(scene: &mut Scene) -> Self {
        // (a new game has the pose blending on: `blend 0` turns it off)
        blend::set_on(true);
        let mats = Mats::new();

        let ground = sea_node(scene, &mats);

        let harness_surf = harness_surfs(&mats);
        let line_surf = {
            let mut g = Geo::default();
            g.uv_fix = Some(crate::meshgen::pal_uv(0x1c140d));
            g.cuboid(v3(0.0, 0.0, 0.0), v3(1.0, 1.0, 1.0));
            g.build()
        };
        let gun_surf: Vec<Mesh> = (0..WEAPON_SHAPES).map(|w| weapon_geo(w).build()).collect();
        // (and the receiver he holds to his ear at a call box: STORY HOOK)
        let held = gun_surf.iter().enumerate().map(|(w, m)| (w, (m.clone(), mats.solid))).chain(std::iter::once((crate::models::RECEIVER, (crate::models::receiver_geo().build(), mats.solid)))).collect();
        let ps = person_surf(meshgen::player_models(), meshgen::player_bones(), mats.tex[crate::tex::T_PLAYER], held);
        let player = build_human(scene, &ps, 1.0);
        let bale = mesh_node(scene, model_surfs(PropModel::Bale, 0), true);
        scene.node(bale).set_position(v3(0.0, 0.55, 0.31)).set_visibility(false);
        scene.link(bale, player.root);
        // job markers: the beacon in one glowing colour, and a soft column of light over it
        let beacon_surf = {
            let mut g = Geo::default();
            let uv = meshgen::pal_uv(0xffb020);
            for m in meshgen::prop_models(PropModel::Beacon) {
                g.append(&m.geo, &Matrix4::new_translation(&m.pivot));
            }
            for v in &mut g.v {
                v.tex_coord = nalgebra::Vector2::new(uv.0, uv.1);
            }
            g.build()
        };
        let beam_surf = {
            let mut g = Geo::default();
            g.prism(&Matrix4::identity(), 0.7, 0.3, 46.0, 14, false);
            g.build()
        };

        let (heli, heli_rotor, heli_tail) = heli_nodes(scene, &mats);

        let pick_surf = [
            model_part_surfs(PropModel::Pickups, "heart"),
            model_part_surfs(PropModel::Pickups, "hoody"),
            model_part_surfs(PropModel::Pickups, "tin"),
            vec![(glow_surface(0x4dff88, |g| g.cuboid(v3(0.0, 0.0, 0.0), v3(0.5, 0.2, 0.3))), mats.glow.clone())],
            vec![(glow_surface(0xffd23f, |g| diamond(g, 0.6)), mats.glow.clone())],
        ];
        let rocket_surf = glow_surface(0xffc83d, |g| g.cuboid(v3(0.0, 0.0, 0.0), v3(0.16, 0.16, 0.9)));

        let tr_s = glow_surface(0xfff1b0, |g| g.cuboid(v3(0.0, 0.0, 0.0), v3(1.0, 1.0, 1.0)));
        let trc_s = glow_surface(0xff8a5c, |g| g.cuboid(v3(0.0, 0.0, 0.0), v3(1.0, 1.0, 1.0)));
        let mut mk = |scene: &mut Scene, s: &Mesh, n: usize| -> Vec<(H, f32)> {
            (0..n)
                .map(|_| {
                    let h = mesh_node(scene, vec![(s.clone(), mats.glow.clone())], false);
                    scene.node(h).set_visibility(false);
                    (h, 0.0)
                })
                .collect()
        };
        let tracers = mk(scene, &tr_s, 36);
        let tracers_cop = mk(scene, &trc_s, 28);

        Render {
            mats,
            ground,
            far: Far::default(),
            horses: HashMap::new(),
            horse_surf: rig_surf(crate::meshgen::horse_models()),
            harness_surf,
            traps: HashMap::new(),
            cart_surf: rig_surf(crate::meshgen::cart_models()),
            courses: HashMap::new(),
            hound_surf: rig_surf(crate::meshgen::hound_models()),
            hare_surf: rig_surf(crate::meshgen::hare_models()),
            sheep: HashMap::new(),
            sheep_surf: rig_surf(crate::meshgen::sheep_models()),
            sheep_whole: crate::beasts::sheep_whole(crate::meshgen::sheep_models()),
            line_surf,
            cells: HashMap::new(),
            cell_lights: HashMap::new(),
            doors: Default::default(),
            cars: HashMap::new(),
            car_surf: HashMap::new(),
            human_surf: HashMap::new(),
            gun_surf,
            rider: None,
            bale,
            player_hands: None,
            ropes: HashMap::new(),
            markers: HashMap::new(),
            beacon_surf,
            beam_surf,
            hour: crate::sun::DEFAULT_HOUR,
            show: None,
            story_unarmed: false,
            hoof_sink: 0.0,
            ramp_hooves: (0, 0.0, 0.0),
            ramp_was: HashMap::new(),
            snap: Default::default(),
            snap_npc: Default::default(),
            drift: Default::default(),
            extra: Default::default(),
            folk: Default::default(),
            scooters: Default::default(),
            turnroll: Default::default(),
            kerbs: Default::default(),
            telly: Default::default(),
            clocks: Default::default(),
            pickglow: Default::default(),
            signals: Default::default(),
            moves_gfx: Default::default(),
            stealth: Default::default(),
            strays: Default::default(),
            stinger: Default::default(),
            motos: Default::default(),
            drivelife: Default::default(),
            varder: Default::default(),
            varder_show: Default::default(),
            eggs: Default::default(),
            eggs_show: Default::default(),
            site: Default::default(),
            site_dog: None,
            derby: Default::default(),
            derby_show: Default::default(),
            tack: Default::default(),
            handed: Default::default(),
            humans: HashMap::new(),
            cam: V3::zeros(),
            player,
            player_look: None,
            player_others: vec![],
            props: HashMap::new(),
            prop_surf: HashMap::new(),
            load_surf: HashMap::new(),
            pickups: HashMap::new(),
            pick_surf,
            rockets: HashMap::new(),
            rocket_surf,
            heli,
            heli_rotor,
            heli_tail,
            fx: crate::fx::Effects::new(),
            tracers,
            tracers_cop,
            tr_next: 0,
            trc_next: 0,
            time: 0.0,
        }
    }

    /// The surfaces of a knock-over prop.
    fn prop_surfs(&mut self, kind: PropKind, color: u32) -> Surfs {
        let mats = &self.mats;
        self.prop_surf
            .entry((kind, color))
            .or_insert_with(|| match kind {
                PropKind::Windbreak => parts_surfaces(mats, windbreak_parts(color)),
                PropKind::Bin => model_surfs(PropModel::Wheelie, color),
                PropKind::Postbox => model_surfs(PropModel::PostBox, 0),
                PropKind::Cone => model_surfs(PropModel::Cone, 0),
                PropKind::Bench => model_surfs(PropModel::Bench, 0),
                PropKind::Trolley => model_surfs(PropModel::Trolley, 0),
                PropKind::Fridge => model_surfs(PropModel::Fridge, 0),
                PropKind::Washer => model_surfs(PropModel::Washer, 0),
                PropKind::Cooker => model_surfs(PropModel::Cooker, 0),
                PropKind::Bale => model_surfs(PropModel::Bale, 0),
                PropKind::Stall => model_surfs(PropModel::Stall, 0),
                PropKind::Board => model_surfs(PropModel::Board, 0),
                PropKind::Brazier => parts_surfaces(mats, crate::models::brazier_parts()),
                PropKind::Butt => parts_surfaces(mats, crate::models::butt_parts()),
                PropKind::Patrin => parts_surfaces(mats, crate::models::patrin_parts()),
                PropKind::Campfire => parts_surfaces(mats, crate::models::campfire_parts()),
                PropKind::Cylinder => parts_surfaces(mats, crate::models::cylinder_parts()),
                PropKind::CableDrum => parts_surfaces(mats, crate::models::cable_drum_parts()),
                // (the stake is the town's, by his cob's spot on The Green: the prop is the rope
                // knotted to it, `sync_rope`)
                PropKind::Tether => vec![],
            })
            .clone()
    }

    /// STORY HOOK: a tether's rope, from the knot at its stake's ring to its cut end: lying in the
    /// grass, or taken up in the player's right hand as he examines it (`act::rope_points`,
    /// `gesture::Body::hold`). Pieces of rope (assets/props.py `tether` part `rope`, 0.2 m along
    /// +z) laid end to end through the points, the cut end (`rope_end`) on the last.
    fn sync_rope(&mut self, scene: &mut Scene, pr: &crate::sim::Prop) {
        let n = crate::act::ROPE_POINTS - 1;
        if !self.ropes.contains_key(&pr.id) {
            let piece = model_part_surfs(PropModel::Tether, "rope");
            let end = model_part_surfs(PropModel::Tether, "rope_end");
            let pieces = (0..n).map(|_| mesh_node(scene, piece.clone(), true)).collect();
            let end = mesh_node(scene, end, true);
            self.ropes.insert(pr.id, (pieces, end));
        }
        let y0 = footing::at(pr.x, pr.z, Asker::Feet, Hint::NONE).y;
        // (his hand, if he is at this rope and has it)
        let hand = self.player_hands.filter(|(h, held)| *held > 0.0 && (h[1].x - pr.x).hypot(h[1].z - pr.z) < crate::act::ROPE_LEN + 0.6);
        let pts = crate::act::rope_points((pr.x, pr.z), y0, pr.yaw, hand.map(|h| h.0[1]), hand.map_or(0.0, |h| h.1), |x, z| footing::at(x, z, Asker::Feet, Hint::NONE).y);
        let (pieces, end) = &self.ropes[&pr.id];
        for (k, h) in pieces.iter().enumerate() {
            let (a, b) = (pts[k], pts[k + 1]);
            // (the last piece stops where the cut end begins)
            let b = if k + 1 == n { b - (b - a).normalize() * ROPE_END_LEN } else { b };
            let d = b - a;
            let len = d.norm().max(1e-4);
            let q = UnitQuaternion::rotation_between(&Vector3::z(), &(d / len)).unwrap_or_else(UnitQuaternion::identity);
            scene.node(*h).set_position(a).set_rotation(q).set_scale(v3(1.0, 1.0, len / ROPE_PIECE));
        }
        let (a, b) = (pts[n - 1], pts[n]);
        let dir = (b - a).try_normalize(1e-5).unwrap_or(Vector3::z());
        let q = UnitQuaternion::rotation_between(&Vector3::z(), &dir).unwrap_or_else(UnitQuaternion::identity);
        scene.node(*end).set_position(b - dir * ROPE_END_LEN).set_rotation(q);
    }

    /// A job marker: the beacon on the ground, a ring round the place to stop in (lying on the
    /// ground whatever its slope), a thin bright pole and a tall soft column of light that can be
    /// seen down a street.
    fn build_marker(&mut self, scene: &mut Scene, x: f32, z: f32, r: f32) -> (H, H) {
        let root = pivot(scene);
        let y0 = footing::at(x, z, Asker::Feet, Hint::NONE).y;
        scene.node(root).set_position(v3(x, y0, z));
        let beacon = mesh_node(scene, vec![(self.beacon_surf.clone(), Mat::Glow)], false);
        scene.node(beacon).set_position(v3(0.0, 0.03, 0.0));
        scene.link(beacon, root);
        let mut g = Geo::default();
        g.uv_fix = Some(meshgen::pal_uv(0xffb020));
        if r > 2.0 {
            let (n, w) = (72, 0.11);
            let pt = |k: usize, rr: f32| {
                let a = k as f32 / n as f32 * 2.0 * PI;
                let (px, pz) = (a.sin() * rr, a.cos() * rr);
                v3(px, footing::at(x + px, z + pz, Asker::Feet, Hint::NONE).y - y0 + 0.07, pz)
            };
            for k in 0..n {
                // every third piece is left out: a broken line reads as paint on the road
                if k % 3 != 2 {
                    g.quad([pt(k, r - w), pt(k + 1, r - w), pt(k + 1, r + w), pt(k, r + w)], [(0.0, 0.0); 4]);
                }
            }
        }
        g.prism(&Matrix4::identity(), 0.045, 0.02, 16.0, 6, false);
        let ring = mesh_node(scene, vec![(g.build(), Mat::Glow)], false);
        scene.link(ring, root);
        let beam = mesh_node(scene, vec![(self.beam_surf.clone(), Mat::Beam)], false);
        scene.link(beam, root);
        (root, beacon)
    }

    fn apply_fx(&mut self, scene: &mut Scene, fx: &Fx) {
        match fx {
            Fx::Explosion { .. } | Fx::Smoke { .. } | Fx::Fire { .. } | Fx::Hearth { .. } | Fx::Spark { .. } | Fx::Water { .. } | Fx::Blood { .. } => self.fx.event(fx),
            Fx::Tracer { a, b, cop } => {
                let (list, next) = if *cop { (&mut self.tracers_cop, &mut self.trc_next) } else { (&mut self.tracers, &mut self.tr_next) };
                let n = list.len();
                let d = b - a;
                let len = d.norm();
                if len > 0.05 {
                    let it = &mut list[*next];
                    *next = (*next + 1) % n;
                    it.1 = 0.07;
                    let up = if d.normalize().y.abs() > 0.98 { Vector3::x() } else { Vector3::y() };
                    let q = UnitQuaternion::face_towards(&d, &up);
                    let node = &mut scene.node(it.0);
                    node.set_visibility(true);
                    node.set_position((a + b) * 0.5).set_rotation(q).set_scale(v3(0.045, 0.045, len));
                }
            }
            _ => {}
        }
    }

    /// How many chunks of the far map have been made so far: a frame that made any is named by
    /// the frame-time overlay (`app/perf.rs`).
    pub(crate) fn far_made(&self) -> u32 {
        self.far.made
    }

    /// How far the far map reaches, cells each way (`App::set_far_reach`).
    pub(crate) fn set_far_reach(&mut self, cells: i32) {
        self.far.set_reach(cells)
    }

    fn cam_near(&self, p: V3) -> bool {
        near_cam(self.cam, p)
    }

    /// What the renderer hands back to the features, before they pose (`Feature::pose`): how
    /// much of the eggs' is drawn (`eggs_drawn`).
    pub(crate) fn hand_back(&mut self) {
        let drawn = self.eggs_drawn();
        self.handed.put(drawn);
    }

    /// Poses the scene for this frame: the posing of every pass (`Pass::ALL`, in order), each
    /// pass's in the order it is registered (`render::POSING`).
    pub fn sync(&mut self, scene: &mut Scene, sim: &mut Sim, dt: f32) {
        self.time += dt;
        self.cam = sim.shot().pos;
        let lamps_on = crate::daytime::lamps_on(self.hour);
        let mut cx = Posing { scene, sim, dt, lamps_on, moved: false, board: None, rider: None, load: LoadView::default(), seats: None };
        for pass in Pass::ALL {
            for (_, poses) in POSING {
                for &(p, pose) in *poses {
                    if p == pass {
                        pose(self, &mut cx);
                    }
                }
            }
        }
    }

    /// The map's cells: new ones made into nodes, dropped ones taken away. Says whether any came
    /// or went.
    fn sync_cells(&mut self, scene: &mut Scene, sim: &mut Sim) -> bool {
        // map cells
        let tiles = sim.take_tiles();
        let moved = !tiles.made.is_empty() || !tiles.dropped.is_empty();
        for (k, mut parts) in tiles.made {
            if parts.is_empty() {
                continue;
            }
            self.cell_lights.insert(k, std::mem::take(&mut parts.lights));
            // the cell's trees come three times over, each drawn over its own range of distances
            let trees = std::mem::take(&mut parts.trees);
            let veg = std::mem::take(&mut parts.veg);
            let near = std::mem::take(&mut parts.near);
            let sliders = std::mem::take(&mut parts.sliders);
            let h = parts_node(scene, &self.mats, parts, true);
            self.doors.add(scene, &self.mats, k, h, sliders);
            let ranges = [(0.0, TREE_LOD[0]), (TREE_LOD[0], TREE_LOD[1]), (TREE_LOD[1], f32::MAX)];
            for (g, range) in trees.into_iter().zip(ranges).filter(|(g, _)| !g.is_empty()) {
                let c = mesh_node(scene, vec![(g.build(), self.mats.tex[crate::tex::T_TREES])], true);
                scene.node(c).range = Some(range);
                scene.link(c, h);
            }
            // the planting the same way, each level one node of its atlases
            for (l, range) in veg.into_iter().zip(ranges) {
                let s: Surfs = l.into_iter().filter(|(_, g)| !g.is_empty()).map(|(id, g)| (g.build(), self.mats.tex[id])).collect();
                if !s.is_empty() {
                    let c = mesh_node(scene, s, true);
                    scene.node(c).range = Some(range);
                    scene.link(c, h);
                }
            }
            // the small things only near by (`Parts::near`)
            if !near.is_empty() {
                let c = mesh_node(scene, vec![(near.build(), self.mats.solid.clone())], true);
                scene.node(c).range = Some((0.0, NEAR_LOD));
                scene.link(c, h);
            }
            if let Some(old) = self.cells.insert(k, h) {
                scene.remove(old);
            }
        }
        for k in tiles.dropped {
            self.cell_lights.remove(&k);
            self.doors.drop_cell(k);
            if let Some(h) = self.cells.remove(&k) {
                scene.remove(h);
            }
        }
        moved
    }

    /// The street props near the player.
    fn sync_props(&mut self, scene: &mut Scene, sim: &Sim) {
        // street props (only the ones near the player get scene nodes)
        let p = sim.posing().him;
        let mut seen: HashSet<u32> = HashSet::new();
        let (px, pz) = (p.x, p.z);
        for pr in &sim.props {
            let near = (pr.x - px).abs() < 150.0 && (pr.z - pz).abs() < 150.0;
            if !near && !self.props.contains_key(&pr.id) {
                continue;
            }
            if (pr.x - px).abs() > 175.0 || (pr.z - pz).abs() > 175.0 {
                continue;
            }
            seen.insert(pr.id);
            if !self.props.contains_key(&pr.id) {
                let surf = self.prop_surfs(pr.kind, pr.color);
                let h = mesh_node(scene, surf, true);
                self.props.insert(pr.id, h);
            }
            let (r, _) = pr.kind.size();
            let lift = if pr.state == 0 { 0.0 } else { -r * 0.6 + r * 0.6 * pr.tumble.sin().abs() + 0.02 };
            let y = if pr.state == 0 { footing::at(pr.x, pr.z, Asker::Feet, Hint::NONE).y } else { pr.y + lift };
            set(scene, self.props[&pr.id], v3(pr.x, y, pr.z), rot_y(pr.yaw) * rot_x(pr.tumble));
            if pr.kind == PropKind::Tether {
                self.sync_rope(scene, pr);
            }
        }
        let gone: Vec<u32> = self.props.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(h) = self.props.remove(&k) {
                scene.remove(h);
            }
            if let Some((pieces, end)) = self.ropes.remove(&k) {
                for h in pieces {
                    scene.remove(h);
                }
                scene.remove(end);
            }
        }
    }

    /// The pickups, the job markers and the work boards' markers.
    fn sync_pickups(&mut self, scene: &mut Scene, sim: &Sim) {
        // pickups, and the markers that are kept in the same list: job destinations (tag 1) and
        // work boards (tag 2)
        let mut seen: HashSet<u32> = HashSet::new();
        // STORY HOOK: while a cut scene or a conversation holds the camera the markers are not
        // part of the picture; nor is one the camera stands in (its beacon and column of light
        // would fill the screen)
        let staged = sim.asked.shield;
        for pk in &sim.pickups {
            seen.insert(pk.id);
            if pk.tag == 1 {
                if !self.markers.contains_key(&pk.id) {
                    let m = self.build_marker(scene, pk.x, pk.z, pk.amount as f32 / 10.0);
                    self.markers.insert(pk.id, m);
                }
                let (root, beacon) = self.markers[&pk.id];
                let near = (sim.shot().pos.x - pk.x).hypot(sim.shot().pos.z - pk.z) < MARKER_CLEAR;
                // (a marker over a vehicle moves with it)
                scene.node(root).set_position(v3(pk.x, footing::at(pk.x, pk.z, Asker::Feet, Hint::NONE).y, pk.z)).set_visibility(!staged && !near);
                let pulse = 1.0 + 0.07 * (self.time * 3.2).sin();
                scene.node(beacon).set_rotation(rot_y(self.time * 0.6)).set_scale(v3(pulse, 1.0 + 0.5 * (pulse - 1.0), pulse));
                continue;
            }
            // which look: a board's marker (tag 2) is the glowing diamond whatever its kind
            let i = match (pk.tag, pk.kind) {
                (2, _) => 4,
                (_, PickKind::Health) => 0,
                (_, PickKind::Armor) => 1,
                (_, PickKind::Ammo) => 2,
                (_, PickKind::Cash) => 3,
            };
            if !self.pickups.contains_key(&pk.id) {
                // (the heart, hoody and tin are things in the light and cast a shadow; the
                // glowing tokens do not)
                let h = mesh_node(scene, self.pick_surf[i].clone(), i < 3);
                // (larger than life, to be seen across a street: the heart 0.65 m across, the
                // hoody 0.76 across its sleeves, the tin 0.64 long)
                let k = [1.4, 1.15, 1.45, 1.0, 0.45][i];
                if k != 1.0 {
                    scene.node(h).set_scale(v3(k, k, k));
                }
                self.pickups.insert(pk.id, h);
            }
            let (t, ph) = (self.time, pk.id as f32);
            // how high its middle floats, how far it bobs, and how it turns: the heart and the
            // tin bob and spin; the hoody hangs at the height it would on a rail, barely moving,
            // turning a little to and fro (spun, it would show its thin edge half the time);
            // a board's marker floats over its little roof
            let (high, bob, yaw) = match i {
                0 => (1.15, 0.12, t * 2.0 + ph),
                1 => (1.25, 0.03, ph * 1.7 + 0.5 * (t * 0.8 + ph).sin()),
                2 => (0.95, 0.08, t * 1.4 + ph),
                3 => (0.5, 0.15, t * 2.0 + ph),
                _ => (2.75, 0.15, t * 2.0 + ph),
            };
            let y = footing::at(pk.x, pk.z, Asker::Feet, Hint::NONE).y + high + bob * (t * 2.5 + ph).sin();
            set(scene, self.pickups[&pk.id], v3(pk.x, y, pk.z), rot_y(yaw));
            // (the pickups and the boards' markers are the game's, not the scene's)
            scene.node(self.pickups[&pk.id]).set_visibility(!staged);
        }
        let gone: Vec<u32> = self.pickups.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(h) = self.pickups.remove(&k) {
                scene.remove(h);
            }
        }
        let gone: Vec<u32> = self.markers.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some((h, _)) = self.markers.remove(&k) {
                scene.remove(h);
            }
        }
    }

    /// The rockets in flight.
    fn sync_rockets(&mut self, scene: &mut Scene, sim: &Sim) {
        // rockets
        let mut seen: HashSet<u32> = HashSet::new();
        for r in &sim.rockets {
            seen.insert(r.id);
            if !self.rockets.contains_key(&r.id) {
                let h = mesh_node(scene, vec![(self.rocket_surf.clone(), self.mats.glow.clone())], false);
                self.rockets.insert(r.id, h);
            }
            let up = if r.d.y.abs() > 0.98 { Vector3::x() } else { Vector3::y() };
            set(scene, self.rockets[&r.id], r.p, UnitQuaternion::face_towards(&r.d, &up));
        }
        let gone: Vec<u32> = self.rockets.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(h) = self.rockets.remove(&k) {
                scene.remove(h);
            }
        }
    }

    /// The police helicopter.
    fn sync_heli(&mut self, scene: &mut Scene, sim: &Sim) {
        // helicopter
        let hl = &sim.heli;
        scene.node(self.heli).set_visibility(hl.active);
        if hl.active {
            let tilt = if hl.down { 0.5 } else { 0.12 };
            set(scene, self.heli, v3(hl.x, hl.y, hl.z), rot_y(hl.yaw) * rot_x(tilt));
            scene.node(self.heli_rotor).set_rotation(rot_y(hl.spin));
            scene.node(self.heli_tail).set_rotation(rot_x(hl.spin * 1.3));
        }
    }

    /// The effects the sim asked for this frame, and the tracers fading.
    fn sync_effects(&mut self, scene: &mut Scene, sim: &mut Sim, dt: f32) {
        // effects
        for f in sim.shown() {
            self.apply_fx(scene, f);
        }
        let cam = sim.shot().pos;
        self.fx.update(scene, sim.posing().vehicles, cam, dt);
        for list in [&mut self.tracers, &mut self.tracers_cop] {
            for t in list.iter_mut() {
                if t.1 > 0.0 {
                    t.1 -= dt;
                    if t.1 <= 0.0 {
                        scene.node(t.0).set_visibility(false);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::JobKind;

    /// The posing lists run in the order `POSING` registers them, which is this one: a later
    /// list's poses see what an earlier one's did (the doors want the cells in, the bikes the
    /// cars' seats, the varder and the eggs the player posed). A new list goes at the end of
    /// both; moving one is a change to what is drawn, to be made on purpose.
    #[test]
    fn posing_runs_in_the_order_registered() {
        let names: Vec<&str> = POSING.iter().map(|p| p.0).collect();
        assert_eq!(names, ["render", "doors", "stealthgfx", "strays", "far", "fightgfx", "telly", "clocks", "signals", "motos", "vardergfx", "eggs", "sitegfx", "tack", "derby", "scooters", "pickglow", "stingergfx"]);
        // and each pass a list poses in is one `sync` runs
        assert!(POSING.iter().flat_map(|p| p.1).all(|(pass, _)| Pass::ALL.contains(pass)));
    }

    fn run(s: &mut Sim, scene: &mut Scene, r: &mut Render, secs: f32) {
        for _ in 0..(secs * 30.0) as usize {
            s.step(&Input::default(), 1.0 / 30.0);
            r.sync(scene, s, 1.0 / 30.0);
            scene.take_changes();
        }
    }

    /// A node's transform in the world: every parent's, scale included.
    fn world(scene: &Scene, h: H) -> Matrix4<f32> {
        let n = scene.get(h).unwrap();
        let m = Matrix4::new_translation(&n.pos) * n.rot.to_homogeneous() * Matrix4::new_nonuniform_scaling(&n.scale);
        n.parent.map_or(m, |p| world(scene, p) * m)
    }

    /// What each bone of a skinned figure does to the rest pose: its node's world transform
    /// after a move by minus its bind pivot.
    fn skin_matrices(scene: &Scene, g: &HumanGfx) -> Vec<Matrix4<f32>> {
        let skin = scene.get(g.skin.as_ref().unwrap().node).unwrap().skin.as_ref().unwrap();
        skin.bones.iter().zip(&skin.bind).map(|(b, p)| world(scene, *b) * Matrix4::new_translation(&-p)).collect()
    }

    fn walking() -> Gait {
        let mut gait = Gait::on_foot(3.0, 0.0, 4.0, 0.7, 1.1, 6.5);
        gait.look = (0.6, 0.1);
        gait
    }

    #[test]
    fn a_skinned_figure_rests_on_its_bind_pose_and_its_helpers_go_halfway() {
        let f = meshgen::parse_hwm_file(&meshgen::synthetic_hwm3());
        let hs = person_surf(&f.models, &f.bones, Mat::Solid, vec![(0, (weapon_geo(0).build(), Mat::Solid))]);
        assert!(hs.skin.is_some() && hs.body.is_empty() && hs.hand.as_ref().is_some_and(|h| h.is_empty()));
        let mut scene = Scene::new();
        let mut g = build_human(&mut scene, &hs, 1.0);
        // the parts are pivots, the skin is the one mesh besides the gun, and every bone is a node
        let rig = g.skin.as_ref().unwrap();
        assert_eq!(rig.helpers.len(), 9);
        let node = scene.get(rig.node).unwrap();
        assert!(node.parent == Some(g.root) && node.surfs.len() == 1 && node.shadows);
        let skin = node.skin.clone().unwrap();
        assert_eq!(skin.bones.len(), f.bones.len());
        assert!(skin.bones[..11] == [g.body, g.head.unwrap(), g.leg[0], g.leg[1], g.shin[0], g.shin[1], g.arm[0], g.arm[1], g.fore[0], g.fore[1], g.hand.unwrap()]);
        for h in [g.body, g.leg[0], g.shin[1], g.arm[0], g.fore[1], g.head.unwrap(), g.hand.unwrap()] {
            assert!(scene.get(h).unwrap().surfs.is_empty() && scene.get(h).unwrap().bind.is_some());
        }
        assert!(scene.get(g.gun).unwrap().bind.is_none() && scene.get(g.guns[0].1).unwrap().surfs.len() == 1);
        // as built, and again once the helpers have been placed, nothing moves a vertex
        for pass in 0..2 {
            for (k, m) in skin_matrices(&scene, &g).iter().enumerate() {
                assert!((m - Matrix4::identity()).norm() < 1e-5, "pass {pass}: bone {} is off its bind pose: {m}", f.bones[k].name);
            }
            pose_helpers(&mut scene, &g);
        }
        // a bent left knee: thigh forward 0.6, shin back 1.0 on it. The knee's helper turns half
        // of the 1.0 and is pushed out along its own z by the bulge times sin(0.5)
        scene.node(g.leg[0]).set_rotation(rot_x(-0.6));
        scene.node(g.shin[0]).set_rotation(rot_x(1.0));
        pose_helpers(&mut scene, &g);
        let knee = scene.get(g.skin.as_ref().unwrap().helpers[2].node).unwrap();
        assert!(knee.rot.angle_to(&rot_x(-0.1)) < 1e-4, "{:?}", knee.rot);
        let joint = v3(HIP_X, HIP_Y, 0.0) + rot_x(-0.6) * v3(0.0, -KNEE, 0.0);
        assert!((knee.pos - (joint + rot_x(-0.1) * v3(0.0, 0.0, 0.03) * 0.5f32.sin())).norm() < 1e-5, "{:?}", knee.pos);
        // the hip's helper goes halfway between the body and the thigh, and stays on the hip
        let hip = scene.get(g.skin.as_ref().unwrap().helpers[0].node).unwrap();
        assert!(hip.rot.angle_to(&rot_x(-0.3)) < 1e-4 && (hip.pos - v3(HIP_X, HIP_Y, 0.0)).norm() < 1e-5);
        // the right side has not moved
        let m = skin_matrices(&scene, &g);
        assert!((m[3] - Matrix4::identity()).norm() < 1e-5 && (m[12] - Matrix4::identity()).norm() < 1e-5);
        // more than half a turn apart the shorter arc is taken: 3.5 forward is 2.78 back
        scene.node(g.leg[0]).set_rotation(rot_x(3.0));
        scene.node(g.shin[0]).set_rotation(rot_x(3.5));
        pose_helpers(&mut scene, &g);
        let knee = scene.get(g.skin.as_ref().unwrap().helpers[2].node).unwrap();
        assert!(knee.rot.angle_to(&rot_x(3.0 - (2.0 * PI - 3.5) / 2.0)) < 1e-3, "{:?}", knee.rot);

        // posed by the game: running, the joints hold together (each joint is where both of its
        // bones put it), the skinned node sits at the root, and a smaller figure is all smaller
        scene.node(g.root).set_scale(v3(0.9, 0.9, 0.9));
        g.scale = 0.9;
        for _ in 0..20 {
            pose_human(&mut scene, &mut g, &walking(), 1.0 / 30.0);
        }
        let m = skin_matrices(&scene, &g);
        let at = |k: usize, p: V3| m[k].transform_point(&nalgebra::Point3::from(p)).coords;
        for (k, b) in f.bones.iter().enumerate() {
            assert!((m[k].fixed_view::<3, 3>(0, 0).determinant() - 0.729).abs() < 1e-3, "{}", b.name);
            if b.kind == 1 && b.bulge == V3::zeros() {
                assert!((at(k, b.pivot) - at(b.b as usize, b.pivot)).norm() < 1e-4, "helper {} has left its joint", b.name);
            }
        }
        for (child, parent) in [(4, 2), (5, 3), (8, 6), (9, 7), (10, 9)] {
            assert!((at(child, f.bones[child].pivot) - at(parent, f.bones[child].pivot)).norm() < 1e-4, "{} has come off {}", f.bones[child].name, f.bones[parent].name);
        }
        assert!(at(4, f.bones[4].pivot).y > 0.2 && (at(0, V3::zeros()) - v3(3.0, 0.0, 4.0)).xz().norm() < 0.3);
        let node = scene.get(g.skin.as_ref().unwrap().node).unwrap();
        assert!(node.pos == V3::zeros() && node.rot == UnitQuaternion::identity());

        // knocked down: the root goes to the world's origin and the skinned node to the body
        let rd = Ragdoll::new(30.0, 2.0, -12.0, 0.4, v3(2.0, 3.0, 0.0), &mut crate::math::Rng(7));
        pose_ragdoll(&mut scene, &g, &rd, false);
        let (node, body) = (scene.get(g.skin.as_ref().unwrap().node).unwrap(), scene.get(g.body).unwrap());
        assert!(node.pos == body.pos && node.rot == body.rot && (node.pos - rd.hips()).norm() < 1.0);
        let m = skin_matrices(&scene, &g);
        for (k, b) in f.bones.iter().enumerate() {
            let p = m[k].transform_point(&nalgebra::Point3::from(b.pivot)).coords;
            assert!((p - rd.hips()).norm() < 1.6 && (m[k].fixed_view::<3, 3>(0, 0).determinant() - 1.0).abs() < 1e-3, "{} at {p:?}", b.name);
        }
        // and back on his feet the node returns to the root
        pose_human(&mut scene, &mut g, &walking(), 1.0 / 30.0);
        assert!(scene.get(g.skin.as_ref().unwrap().node).unwrap().pos == V3::zeros());
        scene.remove(g.root);
        assert!(scene.is_empty());
    }

    /// Each shipped character, rigid or skinned, builds and poses; a skinned one starts exactly
    /// on its bind pose (so the file's bones agree with the parts the game hangs them on).
    #[test]
    fn every_shipped_character_builds_and_a_skinned_one_starts_on_its_bind_pose() {
        let mut all: Vec<(&[Model], &[Bone])> = vec![(meshgen::player_models(), meshgen::player_bones())];
        all.extend((0..crate::look::PEOPLE.len()).map(|i| (meshgen::person_models(i), meshgen::person_bones(i))));
        for (i, (models, bones)) in all.into_iter().enumerate() {
            let hs = person_surf(models, bones, Mat::Solid, vec![]);
            let mut scene = Scene::new();
            let mut g = build_human(&mut scene, &hs, 1.0);
            assert_eq!(g.skin.is_some(), !bones.is_empty(), "character {i}");
            if g.skin.is_some() {
                pose_helpers(&mut scene, &g);
                for (k, m) in skin_matrices(&scene, &g).iter().enumerate() {
                    assert!((m - Matrix4::identity()).norm() < 2e-3, "character {i}: bone {} is off its bind pose: {m}", bones[k].name);
                }
            } else {
                assert!(!scene.get(g.body).unwrap().surfs.is_empty() && !scene.get(g.shin[0]).unwrap().surfs.is_empty());
            }
            pose_human(&mut scene, &mut g, &walking(), 1.0 / 30.0);
        }
    }

    /// Skeleton v2 on the shipped player: walking, running and stood still, every joint stays
    /// where both of its bones put it, the back and the feet really move, and the lowest of heel,
    /// ball and toe is on the ground.
    #[test]
    fn skeleton_v2_bends_the_trunk_and_rolls_the_feet_without_coming_apart() {
        let bones = meshgen::player_bones();
        let ix = |n: &str| bones.iter().position(|b| b.name == n).unwrap_or_else(|| panic!("the player has no bone {n}"));
        let hs = person_surf(meshgen::player_models(), bones, Mat::Solid, vec![]);
        let mut scene = Scene::new();
        let mut g = build_human(&mut scene, &hs, 1.0);
        assert!(g.trunk.is_some(), "the shipped player has skeleton v2");
        let joints = [
            ("thigh_l", "body"), ("thigh_r", "body"), ("spine", "body"), ("spine2", "spine"), ("chest", "spine2"),
            ("chest2", "chest"), ("clav_l", "chest2"), ("clav_r", "chest2"), ("head", "chest2"),
            ("upper_l", "clav_l"), ("upper_r", "clav_r"), ("shin_l", "thigh_l"), ("foot_l", "shin_l"),
            ("foot_r", "shin_r"), ("toe_l", "foot_l"), ("toe_r", "foot_r")
        ];
        let (mut roll_min, mut roll_max, mut bent) = (f32::MAX, f32::MIN, 0.0f32);
        for (speed, near, label) in [(1.6, false, "walking"), (6.5, false, "running"), (0.0, true, "stood")] {
            for i in 0..48 {
                let mut gait = Gait::on_foot(0.0, 0.0, 0.0, 0.0, i as f32 * 0.4, speed);
                gait.near = near;
                gait.t = i as f32 * 0.9;
                pose_human(&mut scene, &mut g, &gait, 1.0 / 30.0);
                let m = skin_matrices(&scene, &g);
                let at = |k: usize, p: V3| m[k].transform_point(&nalgebra::Point3::from(p)).coords;
                for (c, p) in joints {
                    let (c, p) = (ix(c), ix(p));
                    assert!((at(c, bones[c].pivot) - at(p, bones[c].pivot)).norm() < 1e-4, "{label}, frame {i}: {} has come off {}", bones[c].name, bones[p].name);
                }
                let t = g.trunk.as_ref().unwrap();
                let foot = scene.get(t.foot[0]).unwrap().rot.angle();
                (roll_min, roll_max) = (roll_min.min(foot), roll_max.max(foot));
                bent = bent.max(t.back.iter().map(|h| scene.get(*h).unwrap().rot.angle()).fold(0.0, f32::max));
                // (the first frames ease into the speed)
                if i > 10 {
                    let mut ground = f32::MAX;
                    for (s, f, tt) in [(1.0, ix("foot_l"), ix("toe_l")), (-1.0, ix("foot_r"), ix("toe_r"))] {
                        let ball = bones[tt].pivot.z;
                        ground = ground.min(at(f, v3(s * HIP_X, 0.0, -0.08)).y).min(at(f, v3(s * HIP_X, 0.0, ball)).y).min(at(tt, v3(s * HIP_X, 0.0, 0.19)).y);
                    }
                    // (running he is off the ground for part of the stride)
                    assert!(ground > -0.008 && (speed > 5.0 || ground < 0.008), "{label}, frame {i}: lowest point of the feet at {ground}");
                }
            }
        }
        assert!(roll_max - roll_min > 0.3, "the foot hardly turns at the ankle: {roll_min}..{roll_max}");
        assert!(bent > 0.04, "the back hardly bends: {bent}");
    }

    /// Skeleton v2 under the ragdoll: knocked over from a run, the shipped player falls and
    /// settles (`ragdoll/tests.rs` tests the fall itself), and posed from the body at every step
    /// the four pieces of the back, the collarbones and the feet lie as they rest (the ragdoll has
    /// no back or ankles of its own), every joint holds, and once settled the whole figure lies on
    /// the ground with its ankles at the body's feet.
    #[test]
    fn skeleton_v2_lies_in_one_piece_on_a_settled_ragdoll() {
        let bones = meshgen::player_bones();
        let ix = |n: &str| bones.iter().position(|b| b.name == n).unwrap_or_else(|| panic!("the player has no bone {n}"));
        let hs = person_surf(meshgen::player_models(), bones, Mat::Solid, vec![]);
        let mut scene = Scene::new();
        let mut g = build_human(&mut scene, &hs, 1.0);
        assert!(g.trunk.is_some(), "the shipped player has skeleton v2");
        // bent and rolled by a run first, so that the ragdoll's posing has to undo it
        for i in 0..20 {
            let mut gait = Gait::on_foot(30.0, crate::world::ground_y(30.0, -12.0), -12.0, 0.4, i as f32 * 0.4, 6.5);
            gait.t = i as f32 * 0.9;
            pose_human(&mut scene, &mut g, &gait, 1.0 / 30.0);
        }
        let joints = [
            ("thigh_l", "body"), ("thigh_r", "body"), ("spine", "body"), ("spine2", "spine"), ("chest", "spine2"),
            ("chest2", "chest"), ("clav_l", "chest2"), ("clav_r", "chest2"), ("head", "chest2"),
            ("upper_l", "clav_l"), ("upper_r", "clav_r"), ("shin_l", "thigh_l"), ("shin_r", "thigh_r"),
            ("foot_l", "shin_l"), ("foot_r", "shin_r"), ("toe_l", "foot_l"), ("toe_r", "foot_r")
        ];
        let world = crate::world::World::default();
        let gy = crate::world::ground_y(30.0, -12.0);
        let mut rd = Ragdoll::new(30.0, gy, -12.0, 0.4, v3(6.5 * 0.4f32.sin(), 1.0, 6.5 * 0.4f32.cos()), &mut crate::math::Rng(11));
        let mut t = 0.0;
        while t < 9.0 && rd.rest <= 2.5 {
            rd.step(&world, &[], 1.0 / 60.0);
            t += 1.0 / 60.0;
            pose_ragdoll(&mut scene, &g, &rd, false);
            let tr = g.trunk.as_ref().unwrap();
            for h in tr.back.iter().chain(&tr.clav).chain(&tr.foot).chain(&tr.toe) {
                assert!(scene.get(*h).unwrap().rot.angle() < 1e-4, "{t:.2}s: a piece of the trunk is not at rest under the ragdoll");
            }
            let m = skin_matrices(&scene, &g);
            let at = |k: usize, p: V3| m[k].transform_point(&nalgebra::Point3::from(p)).coords;
            for (c, p) in joints {
                let (c, p) = (ix(c), ix(p));
                assert!((at(c, bones[c].pivot) - at(p, bones[c].pivot)).norm() < 1e-4, "{t:.2}s: {} has come off {}", bones[c].name, bones[p].name);
            }
        }
        assert!(rd.rest > 2.5 && t < 7.0, "the ragdoll took {t:.1}s to settle");
        let m = skin_matrices(&scene, &g);
        let at = |k: usize, p: V3| m[k].transform_point(&nalgebra::Point3::from(p)).coords;
        let above = |p: V3| p.y - crate::world::ground_y(p.x, p.z);
        for (k, b) in bones.iter().enumerate() {
            let p = at(k, b.pivot);
            assert!(above(p) > -0.1 && above(p) < 0.6, "settled, bone {} is {:.2} above the ground", b.name, above(p));
            assert!((p - rd.hips()).norm() < 1.6, "settled, bone {} is {:.2} from the hips", b.name, (p - rd.hips()).norm());
        }
        for (k, (foot, pt)) in [("foot_l", ragdoll::FOOT_L), ("foot_r", ragdoll::FOOT_R)].into_iter().enumerate() {
            let ankle = at(ix(foot), bones[ix(foot)].pivot);
            let d = (ankle - rd.p[pt]).norm();
            assert!(d < 0.3, "settled, the {} ankle is {d:.2} from the body's foot", ["left", "right"][k]);
        }
    }

    /// Every gesture of the story syntax, held or at its moments, on Ladjo and on each of the cast
    /// (their own models on the shared rig, `look::CastId`): the forearms (elbow to the
    /// curled fingers) stay out of the chest and out of each other, and the fingers out of the
    /// head. Measured in the chest's rest frame (the trunk hunches and leans; the head stays
    /// level), against the shipped player's chest (0.145 m deep at the middle, 0.09 m at 0.15 m
    /// out, from 1.0 to 1.35 m up) less 2.5 cm. (`fold` crossed the forearms at one depth, 2.4 cm
    /// apart and 5 cm into his chest; `cap` put his fingers in his eye.)
    #[test]
    fn every_gesture_keeps_the_hands_out_of_the_body() {
        use crate::gesture::{body, once, GESTURES};
        let mut figures: Vec<(&str, &[Model], &[Bone])> = vec![("ladjo", meshgen::player_models(), meshgen::player_bones())];
        for c in CastId::ALL {
            let m = c.person();
            figures.push((c.name(), meshgen::person_models(m), meshgen::person_bones(m)));
        }
        let dt = 1.0 / 60.0;
        let mut checked = 0;
        for (who, models, bones) in figures {
            let hs = person_surf(models, bones, Mat::Solid, vec![]);
            let mut scene = Scene::new();
            let mut g = build_human(&mut scene, &hs, 1.0);
            let Some(trunk) = g.trunk.as_ref() else { continue };
            let (chest, chest_at) = (trunk.back[3], trunk.at_back[3]);
            let head = g.head.unwrap();
            let neck = bones.iter().find(|b| b.name == "head").unwrap().pivot;
            let hand_nodes = [g.fingers[0].as_ref().and_then(|f| f.hand).unwrap(), g.hand.unwrap()];
            for gi in 1..GESTURES.len() as u8 {
                // a held one once taken up; one that plays once at a few moments through it
                let times: Vec<f32> = match once(gi) {
                    Some(len) => (1..8).map(|k| len * k as f32 / 8.0).collect(),
                    None => vec![1.5],
                };
                for t in times {
                    // (stood a moment, then the gesture played from its start to `t`)
                    g.act = -1.0;
                    let frames = (t / dt) as usize + 30;
                    for i in 0..frames {
                        let mut gait = Gait::on_foot(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                        gait.near = true;
                        gait.t = i as f32 * dt;
                        gait.perf.gesture = gi;
                        gait.perf.gesture_t = (i as f32 - 30.0).max(0.0) * dt;
                        pose_human(&mut scene, &mut g, &gait, dt);
                    }
                    let b = body(gi, t, 0.0, false);
                    let Some((_, w)) = b.hands else { continue };
                    let name = GESTURES[gi as usize];
                    let to_chest = world(&scene, chest).try_inverse().unwrap();
                    let in_chest = |p: V3| to_chest.transform_point(&nalgebra::Point3::from(p)).coords + chest_at;
                    let to_head = world(&scene, head).try_inverse().unwrap();
                    let in_head = |p: V3| to_head.transform_point(&nalgebra::Point3::from(p)).coords + neck;
                    let pt = |h: H, p: V3| world(&scene, h).transform_point(&nalgebra::Point3::from(p)).coords;
                    // each arm, elbow to the middle of the fingers, in the chest's frame
                    let arm = |k: usize| {
                        let s = if k == 0 { 1.0 } else { -1.0 };
                        [pt(g.fore[k], V3::zeros()), pt(hand_nodes[k], V3::zeros()), pt(hand_nodes[k], v3(s * 0.0, -0.06, 0.01))].map(&in_chest)
                    };
                    let arms = [arm(0), arm(1)];
                    let along = |a: &[V3; 3]| -> Vec<V3> { (0..=20).map(|j| { let f = j as f32 / 10.0; if f <= 1.0 { a[0] + (a[1] - a[0]) * f } else { a[1] + (a[2] - a[1]) * (f - 1.0) } }).collect() };
                    for k in 0..2 {
                        if w[k] < 0.5 {
                            continue;
                        }
                        // (only where the chest is: the middle 0.26 m, 1.0 to 1.35 m up)
                        for p in along(&arms[k]) {
                            if p.x.abs() < 0.13 && (1.0..1.35).contains(&p.y) && p.z > -0.05 {
                                let skin = 0.145 - 2.4 * p.x * p.x;
                                assert!(p.z > skin + 0.025, "{who} {name} at {t:.2}s: the {} forearm is in the chest at {p:?} (its front {skin:.3})", ["left", "right"][k]);
                            }
                        }
                        // the fingers' ends out of the head (an ellipsoid round the skull and face)
                        let s = if k == 0 { 1.0 } else { -1.0 };
                        for f in [v3(s * 0.0, -0.1, 0.01), v3(s * 0.0, -0.08, 0.03), v3(0.0, -0.08, -0.01)] {
                            let q = in_head(pt(hand_nodes[k], f)) - v3(0.0, 1.67, 0.02);
                            let e = (q.x / 0.075).powi(2) + (q.y / 0.11).powi(2) + (q.z / 0.095).powi(2);
                            assert!(e > 1.0, "{who} {name} at {t:.2}s: the {} fingers are in his head ({q:?} from its middle)", ["left", "right"][k]);
                        }
                    }
                    if w[0] > 0.5 && w[1] > 0.5 {
                        // (elbow to palm: hands may meet, as they cup a flame)
                        let (a, b2) = (along(&arms[0])[..11].to_vec(), along(&arms[1])[..11].to_vec());
                        let d = a.iter().flat_map(|p| b2.iter().map(move |q| (p - q).norm())).fold(f32::MAX, f32::min);
                        assert!(d > 0.06, "{who} {name} at {t:.2}s: the forearms are {d:.3} m apart (through each other)");
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked > 100, "{checked} poses checked");
    }

    /// The gesture `tab` on the shipped player, as 01-out's release cut has it (story/scenes/
    /// 01-out.txt): asked for while he strolls to his mark, and he gets there 2.2 s into it. His
    /// hands never jump (they used to wait for him to stop and then snap to his face, fingers over
    /// his eyes); the tab in his hand is where the one in his lips is when it changes hands; the
    /// flame is at the tab's end while it is lit; and the tab, the lighter and the flame are there
    /// when the gesture has them, and only then.
    #[test]
    fn ladjo_lights_a_tab_on_the_move_and_his_hands_never_jump() {
        use crate::gesture::{TAB, TAB_LEN};
        let held = vec![(crate::models::RECEIVER, (crate::models::receiver_geo().build(), Mat::Solid))];
        let hs = person_surf(meshgen::player_models(), meshgen::player_bones(), Mat::Solid, held);
        let mut scene = Scene::new();
        let mut g = build_human(&mut scene, &hs, 1.0);
        let (in_hand, in_lips, lighter, flame) = {
            let t = g.tab.as_ref().expect("Ladjo has the tab's things");
            (t.in_hand, t.in_lips, t.lighter, t.flame)
        };
        let (hand_r, hand_l) = (g.hand.unwrap(), g.fingers[0].as_ref().unwrap().hand.unwrap());
        let dt = 1.0 / 60.0;
        let (mut x, mut phase) = (0.0f32, 0.0f32);
        let mut last: Option<[V3; 2]> = None;
        let (mut handed, mut lit) = (0, 0);
        let pt = |scene: &Scene, h: H, p: V3| world(scene, h).transform_point(&nalgebra::Point3::from(p)).coords;
        // a second of strolling first, then the gesture from 0 to two seconds after it is done
        for i in 0..((1.0 + TAB_LEN + 2.0) / dt) as usize {
            let t = i as f32 * dt - 1.0;
            let speed = if t < 2.2 { 1.0 } else { 0.0 };
            x += speed * dt;
            phase += speed * dt * 5.5;
            let mut gait = Gait::on_foot(x, 0.0, 0.0, PI / 2.0, phase, speed);
            gait.near = true;
            gait.t = t + 1.0;
            if t >= 0.0 {
                gait.perf.gesture = TAB;
                gait.perf.gesture_t = t;
            }
            pose_human(&mut scene, &mut g, &gait, dt);
            // the hands in the figure's own frame (he walks on under them)
            let inv = world(&scene, g.root).try_inverse().unwrap();
            let own = |h: H| inv.transform_point(&nalgebra::Point3::from(pt(&scene, h, V3::zeros()))).coords;
            let hands = [own(hand_l), own(hand_r)];
            if let Some(was) = last {
                for k in 0..2 {
                    let d = (hands[k] - was[k]).norm();
                    assert!(d < 0.06, "{t:.2}s: the {} hand jumps {d:.3} m in a frame", ["left", "right"][k]);
                }
            }
            last = Some(hands);
            let vis = |h: H| scene.get(h).unwrap().visible;
            let tab = (t >= 0.0).then(|| crate::gesture::body(TAB, t, 0.0, false).tab.unwrap());
            assert_eq!((vis(in_hand), vis(in_lips), vis(lighter)), tab.map_or((false, false, false), |b| (b.cig == 1, b.cig == 2, b.lighter)), "{t:.2}s: the tab and the lighter");
            // where it changes hands, the one in his hand is the one in his lips
            if [1.2, 4.05].iter().any(|h| (t - h).abs() < dt * 0.6) {
                let (a, b) = (pt(&scene, in_hand, V3::zeros()), pt(&scene, in_lips, V3::zeros()));
                let (da, db) = (pt(&scene, in_hand, v3(0.0, 0.0, 0.05)) - a, pt(&scene, in_lips, v3(0.0, 0.0, 0.05)) - b);
                let ang = da.angle(&db);
                assert!((a - b).norm() < 0.015 && ang < 0.3, "{t:.2}s: the tab in his hand is {:.3} m and {ang:.2} rad off the one in his lips", (a - b).norm());
                handed += 1;
            }
            // lit: the flame is at its end
            if (1.5..2.1).contains(&t) {
                assert!(vis(flame));
                let end = pt(&scene, in_lips, v3(0.0, 0.0, crate::models::TAB_LONG));
                let fl = pt(&scene, flame, v3(0.0, 0.012, 0.0));
                assert!((end - fl).norm() < 0.015, "{t:.2}s: the flame is {:.3} m from the tab's end", (end - fl).norm());
                // his right hand cupped round it
                let cup = (pt(&scene, hand_r, V3::zeros()) - end).norm();
                assert!(cup < 0.07, "{t:.2}s: his right palm is {cup:.3} m from the flame");
                lit += 1;
            } else if !(1.4..2.2).contains(&t) {
                assert!(!vis(flame), "{t:.2}s: a flame");
            }
        }
        assert!(handed == 2 && lit > 30);
        // done: the arm is his own again, the tab between his fingers, lit
        assert!(scene.get(in_hand).unwrap().visible && !scene.get(lighter).unwrap().visible);
        let t = g.tab.as_ref().unwrap();
        assert!(scene.get(t.ember[0]).unwrap().visible);
        // and when the scene lets him go, it goes
        let gait = Gait::on_foot(x, 0.0, 0.0, PI / 2.0, phase, 0.0);
        pose_human(&mut scene, &mut g, &gait, dt);
        assert!(!scene.get(in_hand).unwrap().visible);
    }

    /// A cell is a pure function of its coordinates: made twice, it is the same to the last vertex.
    #[test]
    fn a_cell_generated_twice_is_identical() {
        let sum = |p: &Parts| {
            let geos = [&p.solid, &p.glow, &p.gloss, &p.lamp].into_iter().chain(p.tex.iter().map(|t| &t.1)).chain(p.water.iter().map(|t| &t.1));
            geos.map(|g| (g.v.len(), g.t.len(), g.v.iter().map(|v| (v.position.x as f64 + 3.0 * v.position.y as f64 + 7.0 * v.position.z as f64 + 11.0 * v.tex_coord.x as f64).to_bits()).fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b)))).collect::<Vec<_>>()
        };
        // the whole planned heartland, and a few blocks of the procedural land round it
        use chore_map::plan::{H as PH, I0, J0, W as PW};
        for ci in I0 - 3..I0 + PW + 1 {
            for cj in J0 - 3..J0 + PH + 3 {
                let (a, b) = (crate::town::gen_cell(ci, cj), crate::town::gen_cell(ci, cj));
                // the stand-in drawn from a distance is as fixed as the cell
                let (fa, fb) = (crate::town::far_cell(ci, cj), crate::town::far_cell(ci, cj));
                assert_eq!((fa.hard.v.len(), fa.soft.v.len(), fa.inner), (fb.hard.v.len(), fb.soft.v.len(), fb.inner));
                assert_eq!(sum(&a.1), sum(&b.1), "cell ({ci}, {cj}) geometry differs between two generations");
                assert_eq!((a.0.colliders.len(), a.0.props.len(), a.0.parked.len(), a.0.horses.len()), (b.0.colliders.len(), b.0.props.len(), b.0.parked.len(), b.0.horses.len()), "cell ({ci}, {cj}) contents differ");
            }
        }
    }

    /// The distant map: built on the first frame, its trees and hedges left out wherever the real
    /// cell is loaded, and the stand-in buildings no bigger than the real ones they sit inside.
    #[test]
    fn the_distant_map_agrees_with_the_cells() {
        let mut s = Sim::new(27);
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene);
        r.sync(&mut scene, &mut s, 1.0 / 60.0);
        // (the chunks out at sea, east of the town, have nothing)
        assert!(r.far.chunks.len() >= 36 && r.far.chunks.values().filter(|c| c.nodes[0].is_some()).count() >= 20, "ground and buildings are there from the first frame");
        assert!(r.far.chunks.values().filter(|c| c.nodes[2].is_some()).count() >= 20, "and far trees");
        assert!(r.far.cells.len() > 1000);
        // a stand-in box never rises above the buildings it stands in for: the tallest point of
        // each tile's stand-in against the tile's own solid things, over the town's districts
        for (x, z) in [(-60.0f32, 20.0f32), (-200.0, -420.0), (-560.0, -620.0), (-700.0, -100.0), (-1000.0, 0.0), (120.0, -300.0), (-760.0, -1300.0), (-500.0, -1100.0)] {
            let (ci, cj) = crate::grid::cell_of(x, z);
            let far = crate::town::far_cell(ci, cj);
            let cell = crate::town::gen_cell(ci, cj).0;
            if far.hard.v.is_empty() {
                continue;
            }
            let top = far.hard.v.iter().map(|v| v.position.y).fold(f32::MIN, f32::max);
            let real = cell.colliders.iter().map(|c| c.h).chain(cell.obbs.iter().map(|o| o.h)).fold(f32::MIN, f32::max);
            assert!(top <= real + 1.0, "the stand-in for tile {ci}, {cj} is {top} high, the real thing {real}");
        }
    }

    /// A shorter far map (the client's `low` and `medium` presets, `App::set_far_reach`): built
    /// again to the new square from the next frame, a few chunks a frame like any re-centring
    /// (the old square drawn until the new is whole), its cells beyond it let go, and back to the
    /// full square when asked; out of range is held to what the near trees need and `FAR_R`.
    #[test]
    fn the_far_map_reaches_as_far_as_asked() {
        let mut s = Sim::new(27);
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene);
        r.sync(&mut scene, &mut s, 1.0 / 60.0);
        let (full, builds) = (r.far.cells.len(), r.far.builds);
        let area = |r: &Render| r.far.chunks.values().map(|c| ((c.rect[2] - c.rect[0]) * (c.rect[3] - c.rect[1])) as usize).sum::<usize>();
        // frames until the new square is drawn
        let settle = |r: &mut Render, scene: &mut Scene, s: &mut Sim| {
            let before = area(r);
            let mut frames = 0;
            loop {
                r.sync(scene, s, 1.0 / 60.0);
                frames += 1;
                if r.far.todo.is_empty() && r.far.next.is_empty() {
                    return frames;
                }
                assert_eq!(area(r), before, "the old square is drawn whole until the new is made");
            }
        };
        r.set_far_reach(16);
        // (the chunks inside the smaller square are kept: only those cut by its edge are made)
        settle(&mut r, &mut scene, &mut s);
        assert_eq!(r.far.builds, builds + 1, "built again");
        assert_eq!(area(&r), 32 * 32);
        let short = r.far.cells.len();
        // (a square of 2 × 16 kept, and `FAR_TILE` round it, against 2 × 24 and the same)
        assert!(short < full * 8 / 10, "{short} cells kept of {full}");
        r.set_far_reach(16);
        r.sync(&mut scene, &mut s, 1.0 / 60.0);
        assert_eq!(r.far.builds, builds + 1, "the same reach again builds nothing");
        r.set_far_reach(100);
        assert_eq!(r.far.far_r(), far::FAR_R);
        assert!(settle(&mut r, &mut scene, &mut s) > 1, "a few chunks a frame, not all at once");
        assert_eq!(area(&r), 48 * 48);
        assert!(r.far.cells.len() >= full, "the full square again");
        r.set_far_reach(1);
        assert!(r.far.far_r() > far::FAR_NEAR);
    }

    /// The skyline (`town::skyline_cells`): The Quarry's tiles are drawn as a layer of their own
    /// from the pier, 2.3 km off and beyond the far map's square, and not twice from the start,
    /// where they are in the square; a kind of place listed for the skyline adds its tiles (Beck
    /// Lane Ground's are there).
    #[test]
    fn the_skyline_is_drawn_beyond_the_square_as_a_layer_of_its_own() {
        let sky = crate::town::skyline_cells();
        let summit = crate::grid::cell_of(-1950.0, 250.0);
        assert!(sky.contains(&summit), "The Quarry's summit is on the skyline");
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene);
        let mut s = Sim::new(27);
        s.rig().him.x = 176.0;
        s.rig().him.z = -440.0;
        r.sync(&mut scene, &mut s, 1.0 / 60.0);
        assert!(r.far.sky[0].is_some() && r.far.sky[1].is_some(), "from the pier the hill's ground and rock are drawn");
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene);
        let mut s = Sim::new(27);
        s.rig().him.x = -1900.0;
        s.rig().him.z = 200.0;
        r.sync(&mut scene, &mut s, 1.0 / 60.0);
        assert!(r.far.sky[0].is_none() && r.far.sky[1].is_none(), "on the hill its tiles are the square's, not drawn again");
        let n = crate::roads::net();
        let power = n.layout.places.iter().find(|p| p.kind == "power").expect("a power station");
        let with = crate::town::skyline_of(n, &["football", "power", "townhall"]);
        assert!(with.contains(&crate::grid::cell_of(power.x, power.z)) && sky.iter().all(|c| with.contains(c)));
        // Beck Lane Ground is on it: every tile its site covers
        let ground = n.layout.places.iter().find(|p| p.kind == "football").expect("a football ground");
        for (dx, dz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, 0.0)] {
            assert!(sky.contains(&crate::grid::cell_of(ground.x + dx * ground.half, ground.z + dz * ground.half)));
        }
    }

    /// Everything the renderer builds from the Blender models can be built and posed: every kind
    /// of car whole and burnt out, the people, the props, a lift with its passenger, loads.
    #[test]
    fn the_scene_can_be_posed_through_cars_wrecks_people_and_jobs() {
        let mut s = Sim::new(26);
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene);
        r.hour = 22.0;
        r.show = Some((1.0, 0.7));
        let (x, z) = (s.him().x, s.him().z);
        use CarKind::*;
        for (k, kind) in [Hatch, Mini, Sedan, Sports, Jeep, Van, Police, Swat].into_iter().enumerate() {
            s.spawn_car(kind, x - 14.0 + k as f32 * 4.2, z - 9.0, 0.5, CAR_COLORS[k]);
        }
        for k in 0..13 {
            let kind = if k < 10 { HKind::Ped } else if k < 12 { HKind::Cop } else { HKind::Swat };
            let i = s.spawn_human(kind, x - 6.0 + k as f32, z - 4.0);
            s.rig().people[i].look = kind.wear(k);
        }
        run(&mut s, &mut scene, &mut r, 0.5);
        let n = scene.len();
        for c in s.rig().vehicles.iter_mut().filter(|c| !c.is_trap()) {
            c.wreck = true;
        }
        run(&mut s, &mut scene, &mut r, 0.5);
        assert!(scene.len() < n, "wrecks have no glass, lamps or lights");
        // a lift: the passenger walks over and gets in
        let id = s.spawn_car(Sedan, x + 3.0, z + 3.0, 0.0, 0xffffff);
        let c = s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap();
        c.driver = Driver::Player;
        s.rig().him.car = Some(id);
        assert!(crate::jobs::with(&mut s, |j, s| j.job_start(s, JobKind::Lift, 3, None)));
        run(&mut s, &mut scene, &mut r, 9.0);
        assert!(crate::jobs::of(&s).rider_view(&s).is_some_and(|v| v.state == RiderState::Seated), "{:?}", crate::jobs::of(&s).rider_view(&s));
        crate::jobs::with(&mut s, |j, s| j.job_cancel(s));
        // scrap and hay put a load on the roof
        for kind in [JobKind::Scrap, JobKind::Hay] {
            if crate::jobs::with(&mut s, |j, s| j.job_start(s, kind, 1, None)) {
                if let Some(j) = crate::jobs::mine(&mut s).active.as_mut() {
                    j.load = vec![PropKind::Fridge, PropKind::Washer, PropKind::Cooker, PropKind::Bale];
                    j.car = Some(id);
                    j.carrying = true;
                }
                run(&mut s, &mut scene, &mut r, 0.3);
                crate::jobs::with(&mut s, |j, s| j.job_cancel(s));
                run(&mut s, &mut scene, &mut r, 0.1);
            }
        }
    }

    /// V9 (harness/tasks/visual/patrol-gpu1.md): from under a vehicle its underside is closed: rays straight up
    /// from the ground between and just beyond the wheels first meet a face turned down (the
    /// client draws the vehicles' atlases from both sides, but a face turned away would show the
    /// inside). What the patrol's low view (0.4 m up) saw in a van was the cab from inside: the
    /// van's floor is 0.35 m up, under the camera.
    #[test]
    fn every_car_is_closed_from_below() {
        for kind in [CarKind::Sedan, CarKind::Sports, CarKind::Van, CarKind::Police, CarKind::Swat, CarKind::Hatch, CarKind::Mini, CarKind::Jeep, CarKind::Bus] {
            let s = cars::car_surf(kind);
            let mut tris: Vec<[V3; 3]> = vec![];
            for (m, at) in [&s.body].into_iter().chain(&s.paint).map(|m| (m, V3::zeros())).chain(s.doors.iter().chain([&s.leaf]).flatten().map(|d| (&d.mesh, d.pivot))) {
                tris.extend(m.t.iter().map(|t| t.0.map(|i| m.v[i as usize].position + at)));
            }
            let hubs: Vec<V3> = s.wheels.iter().map(|w| w.1).collect();
            let (x0, x1) = hubs.iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(h.x), a.1.max(h.x)));
            let track = hubs.iter().fold(0.0f32, |a, h| a.max(h.z.abs()));
            let (mut open, mut all) = (vec![], 0);
            let mut x = x0 - s.wheel_r * 0.5;
            while x <= x1 + s.wheel_r * 0.5 {
                let mut z = -(track - 0.25);
                while z <= track - 0.25 {
                    all += 1;
                    let o = v3(x, 0.02, z);
                    // the nearest face straight above, and which way it faces
                    let mut best: Option<(f32, f32)> = None;
                    for t in &tris {
                        let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
                        let p = V3::y().cross(&e2);
                        let det = e1.dot(&p);
                        if det.abs() < 1e-9 {
                            continue;
                        }
                        let q = o - t[0];
                        let u = q.dot(&p) / det;
                        let w = V3::y().dot(&q.cross(&e1)) / det;
                        let d = e2.dot(&q.cross(&e1)) / det;
                        if u < 0.0 || w < 0.0 || u + w > 1.0 || d <= 0.0 {
                            continue;
                        }
                        if best.is_none_or(|b| d < b.0) {
                            best = Some((d, e1.cross(&e2).y));
                        }
                    }
                    if best.is_none_or(|b| b.1 > 0.0) {
                        open.push((x, z, best.map(|b| b.0)));
                    }
                    z += 0.1;
                }
                x += 0.1;
            }
            assert!(open.is_empty(), "{kind:?}: {} of {all} rays from below see through the underside, e.g. {:?}", open.len(), &open[..open.len().min(12)]);
        }
    }

    /// Every vehicle that can be given a load, with one to six lots of every mix: each lot drawn
    /// lies inside the deck (or, a lot longer than the deck, centred on it), rests on the deck or
    /// on another lot, and goes through no other; earlier lots stay where they were as more go on.
    #[test]
    fn loads_fit_their_vehicle() {
        use PropKind::{Bale, Cooker, Fridge, Washer};
        let mixes: [&[PropKind]; 7] = [&[Fridge], &[Washer], &[Cooker], &[Bale], &[Fridge, Washer, Cooker], &[Washer, Fridge, Fridge, Cooker], &[Cooker, Washer, Bale, Fridge]];
        let kinds = [CarKind::Hatch, CarKind::Mini, CarKind::Sedan, CarKind::Sports, CarKind::Jeep, CarKind::Van, CarKind::Trap];
        for kind in kinds {
            let roof = if kind == CarKind::Trap { 0.0 } else { meshgen::car_info(kind as usize).map_or(1.4, |n| n.height) };
            let deck = Render::load_deck(kind, roof);
            assert!(deck.x1 - deck.x0 > 0.6 && deck.half > 0.4, "{kind:?}: deck {deck:?}");
            for mix in mixes {
                let mut before: Vec<Option<(V3, UnitQuaternion<f32>)>> = vec![];
                for n in 1..=6 {
                    let items: Vec<PropKind> = (0..n).map(|k| mix[k % mix.len()]).collect();
                    let at = Render::pack_load(&deck, &items, 3);
                    assert_eq!(at.len(), n);
                    assert!(at[0].is_some(), "{kind:?} {items:?}: the first lot is not drawn");
                    let mut boxes: Vec<(V3, V3)> = vec![];
                    for (k, (it, a)) in items.iter().zip(&at).enumerate() {
                        let Some((pos, rot)) = a else { continue };
                        let (lo, hi) = prop_bounds(load_model(*it));
                        let (mut blo, mut bhi) = (v3(f32::MAX, f32::MAX, f32::MAX), v3(f32::MIN, f32::MIN, f32::MIN));
                        for c in 0..8 {
                            let q = v3(if c & 1 == 0 { lo.x } else { hi.x }, if c & 2 == 0 { lo.y } else { hi.y }, if c & 4 == 0 { lo.z } else { hi.z });
                            let w = pos + rot * (q * deck.scale);
                            blo = blo.inf(&w);
                            bhi = bhi.sup(&w);
                        }
                        let what = format!("{kind:?} {items:?} lot {k}: {blo:?}..{bhi:?} on {deck:?}");
                        // across: inside (the twist adds a few centimetres)
                        assert!(blo.z >= -deck.half - 0.06 && bhi.z <= deck.half + 0.06, "over the side: {what}");
                        // along: inside, or centred when it is longer than the deck
                        if bhi.x - blo.x <= deck.x1 - deck.x0 {
                            assert!(blo.x >= deck.x0 - 0.06 && bhi.x <= deck.x1 + 0.06, "off an end: {what}");
                        } else {
                            assert!(((blo.x + bhi.x) * 0.5 - (deck.x0 + deck.x1) * 0.5).abs() < 0.1, "not centred: {what}");
                        }
                        assert!(blo.y >= deck.y - 0.01, "under the deck: {what}");
                        // resting on the deck or on a lot under it, not in the air
                        let on_deck = (blo.y - deck.y).abs() < 0.02;
                        let on_lot = boxes.iter().any(|b| (b.1.y - blo.y).abs() < 0.03 && b.0.x < bhi.x && b.1.x > blo.x && b.0.z < bhi.z && b.1.z > blo.z);
                        assert!(on_deck || on_lot, "in the air: {what}");
                        for b in &boxes {
                            let m = 0.06;
                            let cross = b.0.x < bhi.x - m && b.1.x > blo.x + m && b.0.z < bhi.z - m && b.1.z > blo.z + m && b.0.y < bhi.y - m && b.1.y > blo.y + m;
                            assert!(!cross, "through another lot {b:?}: {what}");
                        }
                        boxes.push((blo, bhi));
                    }
                    // the lots already on stay on (and drawn)
                    for (k, b) in before.iter().enumerate() {
                        assert_eq!(b.is_some(), at[k].is_some(), "{kind:?} {items:?} lot {k} came or went");
                    }
                    before = at;
                }
            }
        }
    }
}
