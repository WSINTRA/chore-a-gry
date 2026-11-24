//! Maps simulation state onto the nodes of a `gfx::Scene`, which each client mirrors into its
//! engine. Everything that moves is posed here, so both clients animate identically.
use crate::beasts::{animate_dog, animate_hare, animate_horse, build_horse, build_rig, harness_surfs, rig_surf, DogMood, HorseAnim, HorseGfx, HorsePoints, Rig, RigSurf};
use crate::animals::CoursePhase;
use crate::gfx::{Light, LightKind, Mat, Mats};
use crate::jobs::{LoadView, RiderState};
use crate::meshgen::{self, Bone, Geo, Model, Parts, PropModel};
use crate::math::{V3, v3};
use crate::models::{weapon_fore_hand, weapon_geo, windbreak_parts, ELBOW, FOOT, HAND, HIP_X, HIP_Y, KNEE, NECK, SHOULDER_X, SHOULDER_Y, WEAPON_SHAPES};
use crate::ragdoll::{self, Ragdoll};
use crate::sim::*;
use crate::tex::{sun_dir, tile_m, T_SKY, T_WATER};
use crate::world::{ground_y, surface_y, PropKind};
use crate::gfx::{Caps, Mesh, Scene};
use crate::gesture::Perform;
pub(crate) use crate::gfx::{Surf, Surfs, H};
use nalgebra::{Matrix3, Matrix4, Rotation3, UnitQuaternion, Vector3};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::f32::consts::PI;

// BOXING HOOK, GANG HOOK, PREJUDICE HOOK: the ring, Mallone's boards, the Gazette's billboards
pub mod fightgfx;
/// MOVES: the player's body for the sprint, jumps and rolls (`render/moves.rs`).
mod moves;
mod stealthgfx;
mod people;
pub(crate) use people::*;

use crate::math::{rot_x, rot_y, rot_z, smooth};
use crate::math::wrap_angle_euclid;

pub(crate) fn mesh_node(scene: &mut Scene, surfaces: Surfs, shadows: bool) -> H {
    scene.mesh(surfaces, shadows)
}

pub(crate) fn parts_surfaces(mats: &Mats, p: Parts) -> Surfs {
    let mut s = vec![];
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
    for (id, g) in p.tex.into_iter().chain((!mid.is_empty()).then(|| (crate::tex::T_TREES, mid))) {
        if !g.is_empty() {
            s.push((g.build(), mats.tex[id].clone()));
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
/// Width of the cross-fade between two levels.
const TREE_FADE: f32 = 10.0;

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

/// One front door of a car: the panel with its trim, its paint and its glass, hinged at `pivot`.
struct DoorSurf {
    mesh: Mesh,
    paint: Option<Mesh>,
    glass: Option<Mesh>,
    pivot: V3,
}

/// The meshes of one kind of car (assets/CARS.md), shared by every car of that kind. They are in
/// the model's frame: +x ahead, +z the driver's side.
struct CarSurf {
    tex: usize,
    body: Mesh,
    paint: Option<Mesh>,
    glass: Option<Mesh>,
    /// [nearside, driver's]
    doors: [Option<DoorSurf>; 2],
    /// mesh, hub, and whether it steers
    wheels: Vec<(Mesh, V3, bool)>,
    /// roof-light lenses of the police kinds: the lens, the same lens lit, where it is
    lights: Vec<(Mesh, Mesh, V3)>,
    /// the van's roof rack
    rack: Option<(Mesh, V3)>,
    /// head and tail lamps as glowing discs, in the car's own frame
    lamps: Option<Mesh>,
    /// the middle of the headlamps and of the tail lamps, in the car's own frame
    beams: Option<(V3, V3)>,
    wheel_r: f32,
    door_open: f32,
    /// height of the roof, for what is carried on it
    roof: f32,
    /// The whole car as three coarsened meshes (everything unpainted, the paint, the glass) with
    /// its doors shut and wheels straight: how it is drawn from a distance, where nothing on it
    /// moves.
    far: (Mesh, Option<Mesh>, Option<Mesh>),
}

fn car_surf(kind: CarKind) -> CarSurf {
    let i = kind as usize;
    let models = meshgen::car_models(i);
    let find = |name: &str| models.iter().find(|m| m.name == name);
    let whole = |name: &str| find(name).map(|m| (m.geo.clone().build(), m.pivot));
    // the parts that have windows, each without its glass, and the glass
    let panes: Vec<(&str, Geo, Geo)> = models
        .iter()
        .filter(|m| m.name == "body" || (m.name.starts_with("door_") && !m.name.ends_with("_paint")))
        .map(|m| {
            let (rest, glass) = meshgen::split_glass(&m.geo, m.pivot);
            (m.name.as_str(), rest, glass)
        })
        .collect();
    let split = |name: &str| {
        let m = find(name)?;
        let (_, rest, glass) = panes.iter().find(|p| p.0 == name)?;
        Some((rest.clone().build(), (!glass.is_empty()).then(|| glass.clone().build()), m.pivot))
    };
    let (body, glass, _) = split("body").unwrap_or_else(|| panic!("{} has no body", meshgen::MODEL_FILES[7 + i]));
    let far = {
        let (mut plain, mut paint, mut pane) = (Geo::default(), Geo::default(), Geo::default());
        for m in models.iter().filter(|m| m.name != "rack" && !m.name.starts_with("light_")) {
            let at = Matrix4::new_translation(&m.pivot);
            if m.name.ends_with("_paint") {
                paint.append(&m.geo, &at);
            } else if let Some((_, rest, glass)) = panes.iter().find(|p| p.0 == m.name) {
                plain.append(rest, &at);
                pane.append(glass, &at);
            } else {
                plain.append(&m.geo, &at);
            }
        }
        // coarsened: at the distance this is drawn from, 11 cm is a pixel or two, and a street
        // of cars is a quarter of the triangles
        let mut place = HashMap::new();
        let (plain, paint, pane) = (meshgen::coarse(&plain, FAR_CELL, 1.0 / 24.0, &mut place), meshgen::coarse(&paint, FAR_CELL, 1.0 / 8.0, &mut place), meshgen::coarse(&pane, FAR_CELL, 1.0, &mut place));
        (plain.build(), (!paint.is_empty()).then(|| paint.build()), (!pane.is_empty()).then(|| pane.build()))
    };
    let door = |name: &str| split(name).map(|(mesh, glass, pivot)| DoorSurf { mesh, paint: whole(&format!("{name}_paint")).map(|p| p.0), glass, pivot });
    let mut wheels = vec![];
    for (name, front) in [("wheel_fl", true), ("wheel_fr", true), ("wheel_rl", false), ("wheel_rr", false)] {
        if let Some((m, p)) = whole(name) {
            wheels.push((m, p, front));
        }
    }
    let mut lights = vec![];
    for m in models.iter().filter(|m| m.name.starts_with("light_")) {
        let mut lit = m.geo.clone();
        let uv = meshgen::pal_uv(0x2f7bff);
        for v in &mut lit.v {
            v.tex_coord = nalgebra::Vector2::new(uv.0, uv.1);
        }
        lights.push((m.geo.clone().build(), lit.build(), m.pivot));
    }
    let info = meshgen::car_info(i);
    let lamps = info.filter(|n| !n.headlamps.is_empty() || !n.taillamps.is_empty()).map(|n| {
        let mut g = Geo::default();
        for (pts, col, face) in [(&n.headlamps, 0xfff3d0, 1.0f32), (&n.taillamps, 0xff2a1a, -1.0)] {
            g.uv_fix = Some(meshgen::pal_uv(col));
            for p in pts.iter() {
                // a disc just proud of the lens, facing out along the car
                let m = Matrix4::new_translation(&v3(p.x, p.y, p.z + face * 0.012)) * rot_x(face * PI / 2.0).to_homogeneous();
                g.prism(&m, 0.075, 0.075, 0.012, 10, true);
            }
        }
        g.build()
    });
    let mean = |pts: &[V3]| pts.iter().fold(V3::zeros(), |a, p| a + p) / pts.len().max(1) as f32;
    let beams = info.filter(|n| !n.headlamps.is_empty() && !n.taillamps.is_empty()).map(|n| (mean(&n.headlamps), mean(&n.taillamps)));
    let top = |name: &str| find(name).map(|m| m.geo.v.iter().fold(0.0f32, |a, v| a.max(v.position.y)) + m.pivot.y);
    let roof = info.map(|n| n.height).or_else(|| top("body_paint")).unwrap_or(1.4);
    CarSurf {
        tex: meshgen::car_tex(i),
        body,
        paint: whole("body_paint").map(|p| p.0),
        glass,
        doors: [door("door_fl"), door("door_fr")],
        wheels,
        lights,
        rack: whole("rack"),
        lamps,
        beams,
        wheel_r: info.map_or(0.3, |n| n.wheel_radius),
        door_open: info.map_or(1.08, |n| n.door_open),
        roof,
        far,
    }
}

struct CarGfx {
    root: H,
    /// the model's frame under `root`: a quarter turn, and sunk on its tyres when burnt out
    frame: H,
    wheels: Vec<(H, bool)>,
    /// [nearside, driver's], hinged at their front edges
    doors: [Option<H>; 2],
    /// the lit copies of the roof-light lenses
    lights: Vec<H>,
    lamps: Option<H>,
    rack: Option<H>,
    /// what a job has put on the roof
    load: Vec<H>,
    /// an NPC at the wheel, drawn only when the car is near the camera
    driver: Option<HumanGfx>,
    wreck: bool,
    /// built in full, with wheels and doors that move; a car a long way off is three meshes
    detail: bool,
    wheel_r: f32,
    door_open: f32,
    roof: f32,
    /// what the wheels and doors were last set to, so they are only touched when they move
    steer: f32,
    posed: (f32, f32),
    door: [f32; 2],
}

/// Light sources further from the camera than this (along x or z) are not passed to the client.
const LIGHT_VIEW: f32 = 260.0;
/// NPC drivers are drawn within this distance of the camera.
const DRIVER_VIEW: f32 = 45.0;
/// Cars are built in full (wheels that roll and steer, doors that open) within this distance of
/// the camera, and go back to the simple form a little further out.
const DETAIL_VIEW: f32 = 55.0;
/// Size of the cubes the far form of a car is coarsened to (`meshgen::coarse`), metres.
const FAR_CELL: f32 = 0.11;

/// A horse and trap: the cart and its wheels, the cob in the shafts, whoever is driving, and the
/// reins from their hands through the terrets to the bit.
struct TrapGfx {
    root: H,
    body: H,
    wheels: [H; 2],
    horse: HorseGfx,
    driver: Option<HumanGfx>,
    /// what a job has put behind the seat
    load: Vec<H>,
    reins: [H; 4],
    /// the cart's own heading: it follows the horse round a corner a little late
    cart_h: f32,
    lead: f32,
    horse_points: HorsePoints,
    /// BOXING HOOK: built charred (burnt by Mallone's lads, `story` `burn`).
    charred: bool,
}

/// A coursing field: dog, hare, the three men and the slip lead.
struct CourseGfx {
    dog: Rig,
    hare: Rig,
    men: Vec<HumanGfx>,
    lead: H,
}

/// Which townsperson drives a vehicle.
fn driver_look(id: u32) -> u32 {
    id.wrapping_mul(2654435761) >> 8
}

/// Stretches a unit box node from `a` to `b`, `w` thick.
fn stretch(scene: &mut Scene, h: H, a: V3, b: V3, w: f32) {
    let d = b - a;
    let len = d.norm();
    if len < 1e-3 {
        return;
    }
    let up = if (d.y / len).abs() > 0.98 { Vector3::x() } else { Vector3::y() };
    let q = UnitQuaternion::face_towards(&d, &up);
    scene.node(h).set_position((a + b) * 0.5).set_rotation(q).set_scale(v3(w, w, len));
}

/// Close enough to the camera for a face and fingers to be worth moving.
fn near_cam(cam: V3, p: V3) -> bool {
    (p.x - cam.x).hypot(p.z - cam.z) < crate::face::NEAR
}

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
    /// unit box in dark leather: reins and slip leads
    line_surf: Mesh,
    cells: HashMap<(i32, i32), H>,
    /// the light sources of the loaded cells (street lamps, shop fronts, windows)
    cell_lights: HashMap<(i32, i32), Vec<Light>>,
    cars: HashMap<u32, CarGfx>,
    car_surf: HashMap<CarKind, Rc<CarSurf>>,
    /// by character model: 0.. the townspeople and police (`meshgen::person_models`)
    human_surf: HashMap<usize, HumanSurf>,
    /// the weapons, by shape (`models::weapon_geo`)
    gun_surf: Vec<Mesh>,
    /// whoever is being given a lift
    rider: Option<(u32, HumanGfx)>,
    /// the bale in the player's arms
    bale: H,
    /// job markers: the whole thing and the beacon that turns in it
    markers: HashMap<u32, (H, H)>,
    beacon_surf: Mesh,
    beam_surf: Mesh,
    /// what the client draws (`gfx::Caps`)
    caps: Caps,
    /// Hour of the day, 0-24: set by the app before `sync`.
    pub hour: f32,
    /// Harness: hold every parked car's doors this far open (0..1) and its wheels at this lock
    /// (-1..1), for looking at them.
    pub show: Option<(f32, f32)>,
    /// STORY HOOK: a cut scene or a conversation: Ladjo's hands are empty.
    pub story_unarmed: bool,
    /// BOXING HOOK: the ring, Mallone's boards, the Gazette's billboards (`render/fightgfx.rs`).
    pub extra: fightgfx::Extra,
    /// MOVES: what the moves' posing carries from frame to frame.
    moves_gfx: moves::MovesGfx,
    /// STEALTH: the warehouse's door, the kennel's gate, the guard dogs (`render/stealthgfx.rs`).
    stealth: stealthgfx::StealthGfx,
    /// The painted sky dome, for clients that have no sky of their own.
    sky: Option<H>,
    humans: HashMap<u32, HumanGfx>,
    player: HumanGfx,
    props: HashMap<u32, H>,
    prop_surf: HashMap<(PropKind, u32), Surfs>,
    load_surf: HashMap<PropKind, Surfs>,
    pickups: HashMap<u32, H>,
    pick_surf: [Mesh; 4],
    rockets: HashMap<u32, H>,
    rocket_surf: Mesh,
    heli: H,
    heli_rotor: H,
    heli_tail: H,
    /// fire, smoke, sparks and the rest (`fx.rs`); its settings are `gfx fx_<name>`
    pub fx: crate::fx::Effects,
    tracers: Vec<(H, f32)>,
    tracers_cop: Vec<(H, f32)>,
    tr_next: usize,
    trc_next: usize,
    time: f32,
}

/// The surfaces of one of the Blender-built props: its parts as they stand, the `_paint` part (the
/// wheelie bin's tub) multiplied by `color`.
/// Where a vehicle carries a load (`Render::load_deck`), in its own frame: from `x0` (back) to
/// `x1` along it, `half` either side of the middle, standing on `y`; lots on it are drawn at
/// `scale`, at most `layers` high.
#[derive(Clone, Copy, Debug)]
struct LoadDeck {
    x0: f32,
    x1: f32,
    half: f32,
    y: f32,
    scale: f32,
    layers: usize,
}

/// The model a lot of a job's load is drawn with.
fn load_model(kind: PropKind) -> PropModel {
    match kind {
        PropKind::Fridge => PropModel::Fridge,
        PropKind::Cooker => PropModel::Cooker,
        PropKind::Bale => PropModel::Bale,
        _ => PropModel::Washer,
    }
}

/// The box round a prop model, in its own frame.
fn prop_bounds(m: PropModel) -> (V3, V3) {
    let (mut lo, mut hi) = (v3(f32::MAX, f32::MAX, f32::MAX), v3(f32::MIN, f32::MIN, f32::MIN));
    for part in meshgen::prop_models(m) {
        for v in &part.geo.v {
            let p = v.position + part.pivot;
            lo = lo.inf(&p);
            hi = hi.sup(&p);
        }
    }
    if lo.x > hi.x {
        return (v3(-0.3, 0.0, -0.3), v3(0.3, 0.9, 0.3));
    }
    (lo, hi)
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

fn glow_surface(color: u32, f: impl FnOnce(&mut Geo)) -> Mesh {
    let mut g = Geo::default();
    g.uv_fix = Some(crate::meshgen::pal_uv(color));
    f(&mut g);
    g.build()
}

/// Horses further off than this are not drawn (they are heavy models).
const HORSE_VIEW: f32 = 210.0;
const HARE_SCALE: f32 = 1.3;

/// The distant map is rebuilt when the player crosses into another tile of this many cells...
const FAR_TILE: i32 = 4;
/// ...and reaches this many cells each way from the middle of the tile (the camera sees 2.4 km).
const FAR_R: i32 = 24;
/// Cells this near the middle of the tile have their trees and hedges in a mesh of their own,
/// rebuilt whenever cells load or drop, so that stand-ins never show among the real things.
const FAR_NEAR: i32 = 8;
/// How far under the true ground the distant land lies, so loaded cells always cover it.
const FAR_SINK: f32 = 1.6;

/// The map beyond the loaded cells, at low detail but from the same plan and rules: land in
/// its own textures with the roads between the blocks, buildings as boxes, woods and hedges.
#[derive(Default)]
struct Far {
    tile: Option<(i32, i32)>,
    /// Ground; buildings; distant trees and hedges; near trees and hedges; after dark, the lit
    /// windows, the distant lamps and the near lamps of cells that are not loaded.
    nodes: [Option<H>; 7],
    /// Are the night's specks shown?
    lit: bool,
    cells: HashMap<(i32, i32), crate::town::FarCell>,
    /// Loaded cells changed since the near vegetation was last built.
    stale: bool,
}

/// The low-detail ground of one cell: the carriageways on its four sides and the block between
/// them split in four, every corner at the true height less `FAR_SINK`.
fn far_ground(p: &mut Parts, ci: i32, cj: i32, _inner: usize) {
    crate::town::far_ground_graph(p, ci, cj, FAR_SINK);
}

impl Far {
    /// Brings the distant map up to date with where the player is and which cells are loaded.
    /// `moved`: cells were loaded or dropped this frame.
    fn sync(&mut self, scene: &mut Scene, mats: &Mats, sim: &Sim, moved: bool, lamps_on: bool) {
        let pc = crate::grid::cell_of(sim.player.x, sim.player.z);
        let tile = (pc.0.div_euclid(FAR_TILE), pc.1.div_euclid(FAR_TILE));
        let mid = (tile.0 * FAR_TILE + FAR_TILE / 2, tile.1 * FAR_TILE + FAR_TILE / 2);
        let near = |k: (i32, i32)| (k.0 - mid.0).abs() <= FAR_NEAR && (k.1 - mid.1).abs() <= FAR_NEAR;
        self.stale |= moved;
        let fresh = self.tile != Some(tile);
        if fresh {
            self.tile = Some(tile);
            self.cells.retain(|k, _| (k.0 - mid.0).abs() <= FAR_R + FAR_TILE && (k.1 - mid.1).abs() <= FAR_R + FAR_TILE);
            let mut ground = Parts::default();
            let (mut hard, mut soft, mut lit, mut lit_soft) = (Geo::default(), Geo::default(), Geo::default(), Geo::default());
            let id = Matrix4::identity();
            for cj in mid.1 - FAR_R..mid.1 + FAR_R {
                for ci in mid.0 - FAR_R..mid.0 + FAR_R {
                    let c = self.cells.entry((ci, cj)).or_insert_with(|| crate::town::far_cell(ci, cj));
                    far_ground(&mut ground, ci, cj, c.inner);
                    hard.append(&c.hard, &id);
                    lit.append(&c.lit, &id);
                    if !near((ci, cj)) {
                        soft.append(&c.soft, &id);
                        lit_soft.append(&c.lit_soft, &id);
                    }
                }
            }
            for g in [&mut hard, &mut soft, &mut lit, &mut lit_soft] {
                g.uv_fix = None;
            }
            for (k, node) in [(0, parts_node(scene, mats, ground, false)), (1, mesh_node(scene, vec![(hard.build(), mats.solid.clone())], false)), (2, mesh_node(scene, vec![(soft.build(), mats.solid.clone())], false)), (4, mesh_node(scene, vec![(lit.build(), mats.lamp.clone())], false)), (5, mesh_node(scene, vec![(lit_soft.build(), mats.lamp.clone())], false))] {
                if let Some(old) = self.nodes[k].replace(node) {
                    scene.remove(old);
                }
            }
            for k in [4, 5] {
                if let Some(h) = self.nodes[k] {
                    scene.node(h).set_visibility(lamps_on);
                }
            }
        }
        // trees and hedges close by: only where the real cell is not there to show its own
        if fresh || (self.stale && !moved) {
            self.stale = false;
            let (mut soft, mut lit_soft) = (Geo::default(), Geo::default());
            let id = Matrix4::identity();
            for (_, c) in self.cells.iter().filter(|(k, _)| near(**k) && !sim.world.cells.contains_key(*k)) {
                soft.append(&c.soft, &id);
                lit_soft.append(&c.lit_soft, &id);
            }
            soft.uv_fix = None;
            lit_soft.uv_fix = None;
            let node = (!soft.is_empty()).then(|| mesh_node(scene, vec![(soft.build(), mats.solid.clone())], false));
            if let Some(old) = std::mem::replace(&mut self.nodes[3], node) {
                scene.remove(old);
            }
            let node = (!lit_soft.is_empty()).then(|| mesh_node(scene, vec![(lit_soft.build(), mats.lamp.clone())], false));
            if let Some(h) = node {
                scene.node(h).set_visibility(lamps_on);
            }
            if let Some(old) = std::mem::replace(&mut self.nodes[6], node) {
                scene.remove(old);
            }
        }
        if self.lit != lamps_on {
            self.lit = lamps_on;
            for h in [self.nodes[4], self.nodes[5], self.nodes[6]].into_iter().flatten() {
                scene.node(h).set_visibility(lamps_on);
            }
        }
    }
}

impl Render {
    /// `caps`: what the client draws (`gfx::Caps`); with `sky_dome` the painted sky (texture
    /// `T_SKY`) is built on a dome that follows the camera.
    pub fn new(scene: &mut Scene, caps: Caps) -> Self {
        let mats = Mats::new();
        let sd = sun_dir();
        let dir = -v3(sd[0], sd[1], sd[2]);

        // sky dome: follows the camera
        let mut sg = Geo::default();
        let (seg, stacks, rad) = (40usize, 12usize, 2000.0f32);
        let pt = |az: f32, el: f32| v3(az.sin() * el.cos(), el.sin(), az.cos() * el.cos()) * rad;
        for j in 0..stacks {
            let (v0, v1) = (j as f32 / stacks as f32, (j + 1) as f32 / stacks as f32);
            let (e0, e1) = ((1.0 - v0 * 1.08) * PI / 2.0, (1.0 - v1 * 1.08) * PI / 2.0);
            for i in 0..seg {
                let (u0, u1) = (i as f32 / seg as f32, (i + 1) as f32 / seg as f32);
                let (a0, a1) = (u0 * 2.0 * PI, u1 * 2.0 * PI);
                // wound to face inwards; normals point away from the sun so the dome takes no direct light
                sg.quad_n([pt(a1, e1), pt(a0, e1), pt(a0, e0), pt(a1, e0)], [(u1, v1), (u0, v1), (u0, v0), (u1, v0)], [dir; 4]);
            }
        }
        let sky = caps.sky_dome.then(|| mesh_node(scene, vec![(sg.build(), mats.tex[T_SKY].clone())], false));

        // endless ground beyond the generated cells: bare tarmac inland, sand and the North Sea.
        // Tiled so no triangle is huge.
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

        let harness_surf = harness_surfs(&mats);
        let line_surf = {
            let mut g = Geo::default();
            g.uv_fix = Some(crate::meshgen::pal_uv(0x1c140d));
            g.cuboid(v3(0.0, 0.0, 0.0), v3(1.0, 1.0, 1.0));
            g.build()
        };
        let gun_surf: Vec<Mesh> = (0..WEAPON_SHAPES).map(|w| weapon_geo(w).build()).collect();
        let ps = person_surf(meshgen::player_models(), meshgen::player_bones(), mats.tex[crate::tex::T_PLAYER], gun_surf.iter().enumerate().map(|(w, m)| (w, (m.clone(), mats.solid))).collect());
        let player = build_human(scene, &ps, 1.0);
        let bale = mesh_node(scene, model_surfs(PropModel::Bale, 0), true);
        scene.node(bale).set_position(v3(0.0, 1.13, 0.37)).set_rotation(rot_x(0.12)).set_scale(v3(0.86, 0.86, 0.86)).set_visibility(false);
        scene.link(bale, player.body);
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

        // helicopter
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

        let pick_surf = [
            glow_surface(0xff4d6d, |g| diamond(g, 0.6)),
            glow_surface(0x29b6f6, |g| diamond(g, 0.6)),
            glow_surface(0xffd23f, |g| diamond(g, 0.6)),
            glow_surface(0x4dff88, |g| g.cuboid(v3(0.0, 0.0, 0.0), v3(0.5, 0.2, 0.3))),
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
            line_surf,
            cells: HashMap::new(),
            cell_lights: HashMap::new(),
            cars: HashMap::new(),
            car_surf: HashMap::new(),
            human_surf: HashMap::new(),
            gun_surf,
            rider: None,
            bale,
            markers: HashMap::new(),
            beacon_surf,
            beam_surf,
            caps,
            hour: crate::sun::DEFAULT_HOUR,
            show: None,
            story_unarmed: false,
            extra: Default::default(),
            moves_gfx: Default::default(),
            stealth: Default::default(),
            sky,
            humans: HashMap::new(),
            cam: V3::zeros(),
            player,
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
            fx: crate::fx::Effects::new(caps.sprites, caps.lights),
            tracers,
            tracers_cop,
            tr_next: 0,
            trc_next: 0,
            time: 0.0,
        }
    }

    fn build_car(&mut self, scene: &mut Scene, c: &Car, detail: bool) -> CarGfx {
        let s = self.car_surf.entry(c.kind).or_insert_with(|| Rc::new(car_surf(c.kind))).clone();
        let t = s.tex;
        // a wreck is burnt black all over, with no glass or lamps left in it
        let (plain, paint) = if c.wreck { (Mat::Burnt(t), Mat::Burnt(t)) } else { (Mat::Tex(t), Mat::Tint(t, c.color)) };
        let root = pivot(scene);
        let frame = pivot(scene);
        scene.link(frame, root);
        let quarter = rot_y(-PI / 2.0);
        if c.wreck {
            // down on its flat tyres, and not quite level
            let k = (c.id % 7) as f32 / 6.0 - 0.5;
            scene.node(frame).set_position(v3(0.0, -0.3 * s.wheel_r, 0.0)).set_rotation(quarter * rot_x(0.05 * k) * rot_z(0.025 - 0.03 * k));
        } else {
            scene.node(frame).set_rotation(quarter);
        }
        let panel = |mesh: &Mesh, paint_mesh: &Option<Mesh>, glass: &Option<Mesh>| {
            let mut surfs = vec![(mesh.clone(), plain)];
            if let Some(p) = paint_mesh {
                surfs.push((p.clone(), paint));
            }
            if let (Some(g), false) = (glass, c.wreck) {
                surfs.push((g.clone(), Mat::Glass(t)));
            }
            surfs
        };
        let body = mesh_node(scene, if detail { panel(&s.body, &s.paint, &s.glass) } else { panel(&s.far.0, &s.far.1, &s.far.2) }, true);
        scene.link(body, frame);
        let child = |scene: &mut Scene, surfs: Surfs, at: V3| {
            let h = mesh_node(scene, surfs, false);
            scene.node(h).set_position(at);
            scene.link(h, frame);
            h
        };
        let wheels = if detail { s.wheels.iter().map(|(m, p, front)| (child(scene, vec![(m.clone(), plain)], *p), *front)).collect() } else { vec![] };
        let mut doors = [None, None];
        for (k, d) in s.doors.iter().enumerate() {
            let (Some(d), true) = (d, detail) else { continue };
            let h = child(scene, panel(&d.mesh, &d.paint, &d.glass), d.pivot);
            if c.wreck && (c.id + k as u32) % 3 == 0 {
                // left hanging open
                scene.node(h).set_rotation(rot_y(if k == 1 { 0.5 } else { -0.35 }));
            }
            doors[k] = Some(h);
        }
        let mut lights = vec![];
        if !c.wreck {
            for (lens, lit, at) in &s.lights {
                child(scene, vec![(lens.clone(), plain)], *at);
                let h = child(scene, vec![(lit.clone(), Mat::Glow)], *at);
                scene.node(h).set_scale(v3(1.04, 1.04, 1.04)).set_visibility(false);
                lights.push(h);
            }
        }
        let rack = s.rack.as_ref().map(|(m, at)| {
            let h = child(scene, vec![(m.clone(), plain)], *at);
            scene.node(h).set_visibility(c.id % 3 == 0);
            h
        });
        let lamps = s.lamps.as_ref().filter(|_| !c.wreck).map(|m| {
            let h = mesh_node(scene, vec![(m.clone(), Mat::CarLamp)], false);
            scene.node(h).set_visibility(false);
            scene.link(h, root);
            h
        });
        CarGfx { root, frame, wheels, doors, lights, lamps, rack, load: vec![], driver: None, wreck: c.wreck, detail, wheel_r: s.wheel_r, door_open: s.door_open, roof: s.roof, steer: 0.0, posed: (f32::MAX, 0.0), door: [0.0; 2] }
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
            })
            .clone()
    }

    /// A job marker: the beacon on the ground, a ring round the place to stop in (lying on the
    /// ground whatever its slope), a thin bright pole and a tall soft column of light that can be
    /// seen down a street.
    fn build_marker(&mut self, scene: &mut Scene, x: f32, z: f32, r: f32) -> (H, H) {
        let root = pivot(scene);
        let y0 = surface_y(x, z);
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
                v3(px, surface_y(x + px, z + pz) - y0 + 0.07, pz)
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

    fn build_trap(&mut self, scene: &mut Scene, c: &Car) -> TrapGfx {
        // (BOXING HOOK: a trap burnt out by Mallone's lads is charred, and the cob led away)
        let mat = if c.wreck { Mat::Burnt(crate::tex::T_CART) } else { self.mats.tex[crate::tex::T_CART].clone() };
        let rig = build_rig(scene, &mat, &self.cart_surf, true);
        let coat = crate::tex::HORSE_COATS[(c.color as usize).min(3)];
        let horse = build_horse(scene, &self.mats.tex[coat], &self.horse_surf, 1.0, c.id as f32 * 3.7, Some(&self.harness_surf));
        let mut rein = || {
            let h = mesh_node(scene, vec![(self.line_surf.clone(), self.mats.solid.clone())], false);
            scene.node(h).set_visibility(false);
            h
        };
        let reins = [rein(), rein(), rein(), rein()];
        let z = v3(0.0, 0.0, 0.0);
        if c.wreck {
            scene.node(horse.rig.root).set_visibility(false);
        }
        TrapGfx { root: rig.root, body: rig.parts["body"], wheels: [rig.parts["wheel_l"], rig.parts["wheel_r"]], horse, driver: None, load: vec![], reins, cart_h: c.h, lead: 0.0, horse_points: HorsePoints { bit: [z, z], terret: [z, z] }, charred: c.wreck }
    }

    /// Draws a horse and trap: the cart on its axle, the horse between the shafts a little ahead
    /// of the cart into a turn, wheels turning with the ground covered, and the driver if it has
    /// one of its own (the player on the seat is posed by the caller).
    /// Returns where the driver's hip point is and the cart's heading.
    fn sync_trap(&mut self, scene: &mut Scene, c: &Car, time: f32, dt: f32) -> (V3, f32) {
        if self.traps.get(&c.id).is_some_and(|g| g.charred != c.wreck) {
            // burnt out since it was built: built again, charred
            if let Some(g) = self.traps.remove(&c.id) {
                scene.remove(g.root);
                scene.remove(g.horse.rig.root);
                for r in g.reins {
                    scene.remove(r);
                }
                if let Some(d) = g.driver {
                    scene.remove(d.root);
                }
            }
        }
        if !self.traps.contains_key(&c.id) {
            let g = self.build_trap(scene, c);
            self.traps.insert(c.id, g);
        }
        // an NPC driver appears and goes with the reins
        let want_driver = c.driver == Driver::Ai;
        if want_driver != self.traps[&c.id].driver.is_some() {
            let d = if want_driver {
                let (hs, size) = self.ped_surf(driver_look(c.id));
                Some(build_human(scene, &hs, size).with_hunch(look_hunch(driver_look(c.id))))
            } else {
                None
            };
            let g = self.traps.get_mut(&c.id).unwrap();
            if let Some(old) = std::mem::replace(&mut g.driver, d) {
                scene.remove(old.root);
            }
        }
        let cam = self.cam;
        let g = self.traps.get_mut(&c.id).unwrap();
        // the horse turns first and the cart follows it round
        let k = (dt * 6.0).min(1.0);
        g.lead += ((c.yaw_rate * 0.22).clamp(-0.2, 0.2) - g.lead) * k;
        g.cart_h = c.h - g.lead * 0.55;
        let horse_h = c.h + g.lead;
        let (ax, az) = c.local(0.0, -TRAP_AXLE_BACK);
        let (hx, hz) = (ax + g.cart_h.sin() * 2.05, az + g.cart_h.cos() * 2.05);
        let (ay, hy) = (ground_y(ax, az), ground_y(hx, hz));
        // shafts follow the lie of the land between axle and horse
        let pitch = ((hy - ay) / 2.05).atan();
        let broken = c.broken();
        let cart_q = rot_y(g.cart_h - PI / 2.0) * rot_z(pitch) * rot_x(if broken { 0.17 } else { 0.0 });
        set(scene, g.root, v3(ax, ay, az), cart_q);
        let roll = -c.odo / 0.62;
        for (i, w) in g.wheels.iter().enumerate() {
            let side = if i == 0 { -1.0 } else { 1.0 };
            if broken && i == 1 {
                // the off wheel lies in the road beside it
                scene.node(*w).set_position(v3(-0.5, 0.2, 1.35)).set_rotation(rot_x(PI / 2.0 - 0.12));
            } else {
                scene.node(*w).set_position(v3(0.0, 0.62, side * 0.78)).set_rotation(rot_z(roll - side * (c.h - g.cart_h) * 0.3));
            }
        }
        let anim = HorseAnim { x: hx, z: hz, heading: horse_h, speed: c.fwd().abs(), stride: c.stride, t: time, harness: true, turn: c.yaw_rate };
        let pts = animate_horse(scene, &mut g.horse, &anim, dt);
        g.horse_points = pts.clone();
        // the seat, on the right of the box
        let seat = seat_local(CarKind::Trap);
        let (fs, fc) = (g.cart_h.sin(), g.cart_h.cos());
        let sx = ax + fs * 0.08 - fc * seat.0;
        let sz = az + fc * 0.08 + fs * seat.0;
        let hip = v3(sx, ay, sz);
        let mut hands: Option<[V3; 2]> = None;
        if let Some(d) = g.driver.as_mut() {
            let mut gait = Gait::on_foot(sx, ay, sz, g.cart_h, 0.0, 0.0);
            gait.sit = [1.0, 1.0];
            gait.seat = seat.2;
            gait.duck = 0.06;
            gait.t = time;
            let h = rein_hands(time + c.id as f32);
            gait.hands = Some(h);
            gait.grip = [crate::gesture::H_REINS; 2];
            gait.near = near_cam(cam, hip);
            pose_human(scene, d, &gait, dt);
            hands = Some(hand_world(&gait, &h.0));
        }
        self.sync_reins(scene, c.id, hands, &pts);
        (hip, self.traps[&c.id].cart_h)
    }

    /// What a job has put on a vehicle: lots of scrap roped on the roof (the van's rack comes out
    /// for it) or behind the seat of a trap, hay bales stacked the same way.
    fn sync_load(&mut self, scene: &mut Scene, c: &Car, load: &LoadView) {
        let items: &[PropKind] = if load.car == Some(c.id) && !c.wreck { &load.load } else { &[] };
        let trap = c.kind == CarKind::Trap;
        let (root, have) = match (trap, self.cars.get(&c.id), self.traps.get(&c.id)) {
            (false, Some(g), _) => (g.frame, g.load.len()),
            (true, _, Some(g)) => (g.root, g.load.len()),
            _ => return,
        };
        if have == items.len() {
            return;
        }
        let mut nodes = vec![];
        let deck = Self::load_deck(c.kind, if trap { 0.0 } else { self.cars[&c.id].roof });
        let placed = Self::pack_load(&deck, items, c.id as usize);
        for (kind, at) in items.iter().zip(placed) {
            let surf = self.load_surf.entry(*kind).or_insert_with(|| model_surfs(load_model(*kind), 0)).clone();
            let h = mesh_node(scene, surf, !trap);
            match at {
                Some((pos, rot)) => {
                    scene.node(h).set_position(pos).set_rotation(rot).set_scale(v3(deck.scale, deck.scale, deck.scale));
                }
                // more than the deck holds, even stacked: carried, but not drawn
                None => {
                    scene.node(h).set_visibility(false);
                }
            }
            scene.link(h, root);
            nodes.push(h);
        }
        let old = if trap {
            std::mem::replace(&mut self.traps.get_mut(&c.id).unwrap().load, nodes)
        } else {
            let g = self.cars.get_mut(&c.id).unwrap();
            if let Some(r) = g.rack {
                scene.node(r).set_visibility(c.id % 3 == 0 || !items.is_empty());
            }
            std::mem::replace(&mut g.load, nodes)
        };
        for h in old {
            scene.remove(h);
        }
    }

    /// Where a vehicle carries a load, in its own frame (+x ahead, +z to the right): the van's
    /// rack, the flat of a car's roof (the vertices of the body within 10 cm of the roof
    /// height `roof`, so that an aerial does not count), the bed behind a trap's seat.
    fn load_deck(kind: CarKind, roof: f32) -> LoadDeck {
        if kind == CarKind::Trap {
            return LoadDeck { x0: -0.78, x1: -0.08, half: 0.6, y: 0.98, scale: 0.8, layers: 3 };
        }
        let models = meshgen::car_models(kind as usize);
        let bounds = |pick: &dyn Fn(&V3) -> bool, names: &[&str]| {
            let (mut lo, mut hi) = (v3(f32::MAX, f32::MAX, f32::MAX), v3(f32::MIN, f32::MIN, f32::MIN));
            for m in models.iter().filter(|m| names.contains(&m.name.as_str())) {
                for v in &m.geo.v {
                    let p = v.position + m.pivot;
                    if pick(&p) {
                        lo = lo.inf(&p);
                        hi = hi.sup(&p);
                    }
                }
            }
            (lo.x < hi.x).then_some((lo, hi))
        };
        if let Some((lo, hi)) = bounds(&|_| true, &["rack"]) {
            // inside the rails, on the bars
            return LoadDeck { x0: lo.x + 0.05, x1: hi.x - 0.05, half: (-lo.z).min(hi.z) - 0.05, y: roof + 0.13, scale: 1.0, layers: 3 };
        }
        match bounds(&|p| p.y > roof - 0.1 && p.y < roof + 0.01, &["body", "body_paint"]) {
            Some((lo, hi)) => LoadDeck { x0: lo.x, x1: hi.x, half: (-lo.z).min(hi.z), y: roof + 0.02, scale: 1.0, layers: 3 },
            None => LoadDeck { x0: -0.9, x1: 0.4, half: 0.55, y: roof + 0.02, scale: 1.0, layers: 3 },
        }
    }

    /// How a lot lies on a deck: its turn, the middle of its model's box (in the model's frame),
    /// and the size of the box it then takes up in the vehicle's frame (x along, y up, z
    /// across), all unscaled.
    fn load_pose(kind: PropKind, deck: &LoadDeck) -> (UnitQuaternion<f32>, V3, V3) {
        let (lo, hi) = prop_bounds(load_model(kind));
        let mid = (lo + hi) * 0.5;
        let turn = |r: UnitQuaternion<f32>| {
            let d = r * (hi - lo);
            (r, mid, v3(d.x.abs(), d.y.abs(), d.z.abs()))
        };
        // a fridge goes on its back anywhere it fits along; on a roof everything does, which keeps
        // the stack low (behind a trap's seat the washers and cookers stand)
        let flat = (kind == PropKind::Fridge || deck.scale == 1.0) && (hi.y - lo.y) * deck.scale <= deck.x1 - deck.x0 + 0.1;
        match kind {
            // across the roof, end to end
            PropKind::Bale => turn(rot_y(PI / 2.0)),
            // on its back with its top ahead
            _ if flat => turn(rot_y(-PI / 2.0) * rot_x(-PI / 2.0)),
            // stood up, door to the side
            _ => turn(rot_y(PI / 2.0)),
        }
    }

    /// Lays out the lots on a deck in the order they were put on (an earlier lot never moves
    /// for a later one, except to stay centred in its row): side by side across the deck while
    /// they fit, row behind row while the rows fit along it, then a second layer on top of the
    /// first, and so on up to the deck's number of layers; what is left over is not drawn.
    /// Each lot is turned about its own middle and set down on what is under it. Returns the
    /// position and turn of each lot's node (the scale is the deck's), `None` for one not drawn.
    fn pack_load(deck: &LoadDeck, items: &[PropKind], seed: usize) -> Vec<Option<(V3, UnitQuaternion<f32>)>> {
        const GAP: f32 = 0.04;
        let (len, wide) = (deck.x1 - deck.x0, deck.half * 2.0);
        let s = deck.scale;
        // first which layer and row each lot goes in
        struct Row {
            layer: usize,
            along: f32,
            across: f32,
            lots: Vec<usize>,
        }
        let mut rows: Vec<Row> = vec![];
        let mut slot: Vec<Option<usize>> = vec![None; items.len()];
        let (mut layer, mut used) = (0usize, 0.0f32);
        for (k, kind) in items.iter().enumerate() {
            let (_, _, size) = Self::load_pose(*kind, deck);
            let (al, ac) = (size.x * s + GAP, size.z * s + GAP);
            // beside the others in a row of this layer it is no longer than
            if let Some(r) = rows.iter().position(|r| r.layer == layer && r.across + ac <= wide + GAP && al <= r.along + 0.05) {
                rows[r].across += ac;
                rows[r].lots.push(k);
                slot[k] = Some(r);
                continue;
            }
            // a new row behind (a lot longer than the deck has a row of its own)
            let room = |used: f32| used == 0.0 || used + al <= len + GAP;
            if !room(used) {
                layer += 1;
                used = 0.0;
            }
            if layer >= deck.layers {
                continue;
            }
            rows.push(Row { layer, along: al, across: ac, lots: vec![k] });
            used += al;
            slot[k] = Some(rows.len() - 1);
        }
        // then where: each layer's rows centred along the deck, each row's lots across it, each
        // lot set down on the deck or on the highest of the lots under it
        let mut out: Vec<Option<(V3, UnitQuaternion<f32>)>> = vec![None; items.len()];
        let mut boxes: Vec<(V3, V3)> = vec![];
        for l in 0..deck.layers {
            let mine: Vec<usize> = (0..rows.len()).filter(|r| rows[*r].layer == l).collect();
            let total: f32 = mine.iter().map(|r| rows[*r].along).sum();
            let mut x = (deck.x0 + deck.x1) * 0.5 + total * 0.5;
            let mut placed = vec![];
            for r in mine {
                let row = &rows[r];
                let cx = x - row.along * 0.5;
                x -= row.along;
                let mut z = -row.across * 0.5;
                for &k in &row.lots {
                    let (turn, mid, size) = Self::load_pose(items[k], deck);
                    let half = size * s * 0.5;
                    let cz = z + half.z + GAP * 0.5;
                    z += size.z * s + GAP;
                    let lo = v3(cx - half.x, 0.0, cz - half.z);
                    let hi = v3(cx + half.x, 0.0, cz + half.z);
                    // what it rests on
                    let base = boxes.iter().filter(|b| b.0.x < hi.x - 0.02 && b.1.x > lo.x + 0.02 && b.0.z < hi.z - 0.02 && b.1.z > lo.z + 0.02).fold(deck.y, |a, b| a.max(b.1.y));
                    // a slight twist, the same each time for this lot on this vehicle
                    let jig = ((seed + k * 7) % 5) as f32 * 0.02 - 0.04;
                    let rot = rot_y(jig) * turn;
                    let centre = v3(cx, base + half.y, cz);
                    out[k] = Some((centre - rot * (mid * s), rot));
                    placed.push((v3(lo.x, base, lo.z), v3(hi.x, base + size.y * s, hi.z)));
                }
            }
            boxes.extend(placed);
        }
        out
    }

    /// Reins: hand to the terret on the pad, terret to the bit, each side.
    fn sync_reins(&mut self, scene: &mut Scene, id: u32, hands: Option<[V3; 2]>, pts: &HorsePoints) {
        let Some(g) = self.traps.get(&id) else { return };
        for r in g.reins {
            scene.node(r).set_visibility(hands.is_some());
        }
        if let Some(h) = hands {
            for k in 0..2 {
                // hands are [left, right]; the horse's points are [left, right] too
                stretch(scene, g.reins[k * 2], h[k], pts.terret[k], 0.014);
                stretch(scene, g.reins[k * 2 + 1], pts.terret[k], pts.bit[k], 0.014);
            }
        }
    }

    /// Horses on greens and in fields, and the coursing: nodes come and go with the simulation's
    /// lists, and anything a long way off is not drawn.
    fn sync_animals(&mut self, scene: &mut Scene, sim: &Sim, dt: f32) {
        let (px, pz) = (sim.cam.pos.x, sim.cam.pos.z);
        let mut seen: HashSet<u32> = HashSet::new();
        for h in &sim.horses {
            seen.insert(h.id);
            let near = (h.x - px).hypot(h.z - pz) < HORSE_VIEW && !h.away;
            if !near {
                if let Some(g) = self.horses.get(&h.id) {
                    scene.node(g.rig.root).set_visibility(false);
                }
                continue;
            }
            if !self.horses.contains_key(&h.id) {
                let coat = crate::tex::HORSE_COATS[(h.spot.coat as usize).min(3)];
                let g = build_horse(scene, &self.mats.tex[coat], &self.horse_surf, h.spot.scale, h.spot.x * 0.37 + h.spot.z * 0.11, None);
                self.horses.insert(h.id, g);
            }
            let g = self.horses.get_mut(&h.id).unwrap();
            scene.node(g.rig.root).set_visibility(true);
            let anim = HorseAnim { x: h.x, z: h.z, heading: h.h, speed: h.speed, stride: h.stride, t: self.time, harness: false, turn: 0.0 };
            animate_horse(scene, g, &anim, dt);
        }
        let gone: Vec<u32> = self.horses.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.horses.remove(&k) {
                scene.remove(g.rig.root);
            }
        }

        seen.clear();
        for c in &sim.courses {
            seen.insert(c.id);
            if !self.courses.contains_key(&c.id) {
                let dog = build_rig(scene, &self.mats.tex[crate::tex::T_HOUND], &self.hound_surf, true);
                let hare = build_rig(scene, &self.mats.tex[crate::tex::T_HARE], &self.hare_surf, true);
                let mut men = vec![];
                for k in 0..3u32 {
                    // men of the town: not the two women's models
                    let look = [0u32, 1, 2, 3, 4, 7, 8, 9][((c.id.wrapping_mul(7919) + k * 13) >> 2) as usize % 8] + 10 * (c.id + k);
                    let (hs, size) = self.ped_surf(look);
                    men.push(build_human(scene, &hs, size).with_hunch(look_hunch(look)));
                }
                let lead = mesh_node(scene, vec![(self.line_surf.clone(), self.mats.solid.clone())], false);
                self.courses.insert(c.id, CourseGfx { dog, hare, men, lead });
            }
            let cam = self.cam;
            let g = self.courses.get_mut(&c.id).unwrap();
            let held = matches!(c.phase, CoursePhase::Wait | CoursePhase::Law);
            let mood = match c.phase {
                CoursePhase::Wait => DogMood::Held,
                CoursePhase::Law => DogMood::Straining,
                CoursePhase::Check => DogMood::Casting,
                _ => DogMood::Loose,
            };
            animate_dog(scene, &g.dog, c.dog.x, c.dog.z, c.dog.h, c.dog.speed, c.dog.stride, mood, self.time);
            scene.node(g.hare.root).set_visibility(c.hare_out);
            if c.hare_out {
                animate_hare(scene, &g.hare, c.hare.x, c.hare.z, c.hare.h, c.hare.speed, c.hare.stride, HARE_SCALE);
            }
            // the men: one bends to the dog's collar while it is on the slip, the others watch
            let men = c.men();
            let mut hand = v3(0.0, 0.0, 0.0);
            for (k, m) in men.iter().enumerate() {
                let y = ground_y(m.0, m.1);
                let mut gait = Gait::on_foot(m.0, y, m.1, m.2, 0.0, 0.0);
                gait.t = self.time + k as f32 * 3.0;
                gait.near = near_cam(cam, v3(m.0, y, m.1));
                if k == 0 && held {
                    // the dog stands at his left knee
                    let q = rot_y(-m.2);
                    let collar = q * (v3(c.dog.x + c.dog.h.sin() * 0.45, y + 0.86, c.dog.z + c.dog.h.cos() * 0.45) - v3(m.0, y, m.1));
                    let target = v3(collar.x.clamp(0.1, 0.6), collar.y.max(0.8), collar.z.clamp(-0.1, 0.5));
                    gait.duck = 0.3;
                    gait.hands = Some(([target, target], [1.0, 0.0]));
                    hand = v3(m.0, y, m.1) + rot_y(m.2) * target;
                }
                pose_human(scene, &mut g.men[k], &gait, dt);
            }
            scene.node(g.lead).set_visibility(held);
            if held {
                let collar = v3(c.dog.x + c.dog.h.sin() * 0.47, ground_y(c.dog.x, c.dog.z) + 0.82, c.dog.z + c.dog.h.cos() * 0.47);
                stretch(scene, g.lead, hand, collar, 0.02);
            }
        }
        let gone: Vec<u32> = self.courses.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.courses.remove(&k) {
                scene.remove(g.dog.root);
                scene.remove(g.hare.root);
                scene.remove(g.lead);
                for m in g.men {
                    scene.remove(m.root);
                }
            }
        }
    }

    fn apply_fx(&mut self, scene: &mut Scene, fx: &Fx) {
        match fx {
            Fx::Explosion { .. } | Fx::Smoke { .. } | Fx::Fire { .. } | Fx::Spark { .. } | Fx::Water { .. } | Fx::Blood { .. } => self.fx.event(fx),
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

    fn cam_near(&self, p: V3) -> bool {
        near_cam(self.cam, p)
    }

    pub fn sync(&mut self, scene: &mut Scene, sim: &mut Sim, dt: f32) {
        self.time += dt;
        self.cam = sim.cam.pos;
        // map cells
        let moved = !sim.world.new_geo.is_empty() || !sim.world.dropped.is_empty();
        for (k, mut parts) in std::mem::take(&mut sim.world.new_geo) {
            if parts.is_empty() {
                continue;
            }
            self.cell_lights.insert(k, std::mem::take(&mut parts.lights));
            // a client with levels of detail gets the cell's trees three times over, each drawn
            // over its own range of distances; the other gets the middle form with the rest
            let trees = if self.caps.lod { std::mem::take(&mut parts.trees) } else { Default::default() };
            let h = parts_node(scene, &self.mats, parts, true);
            let ranges = [(0.0, TREE_LOD[0]), (TREE_LOD[0], TREE_LOD[1]), (TREE_LOD[1], f32::MAX)];
            for (g, range) in trees.into_iter().zip(ranges).filter(|(g, _)| !g.is_empty()) {
                let c = mesh_node(scene, vec![(g.build(), self.mats.tex[crate::tex::T_TREES])], true);
                scene.node(c).range = Some(range);
                scene.link(c, h);
            }
            if let Some(old) = self.cells.insert(k, h) {
                scene.remove(old);
            }
        }
        for k in std::mem::take(&mut sim.world.dropped) {
            self.cell_lights.remove(&k);
            if let Some(h) = self.cells.remove(&k) {
                scene.remove(h);
            }
        }
        scene.lights.clear();
        if self.caps.lights {
            let cam = sim.cam.pos;
            // (STEALTH HOOK: the warehouse floor's strips go out with the fuse; the office lamp,
            // a strip of power under 1, does not)
            let off = sim.stealth.lights_off;
            for l in self.cell_lights.values().flatten().filter(|l| (l.pos.x - cam.x).abs() < LIGHT_VIEW && (l.pos.z - cam.z).abs() < LIGHT_VIEW) {
                if off && l.kind == LightKind::Strip && l.power >= 0.9 {
                    continue;
                }
                scene.lights.push(*l);
            }
            stealthgfx::StealthGfx::lights(sim, scene, self.time);
        }
        // how far indoors the camera is: a client takes the sky's light down under a roof
        scene.indoor = crate::docks::indoor(sim.cam.pos.x, sim.cam.pos.z);
        self.sync_animals(scene, sim, dt);
        let hound_mat = self.mats.tex[crate::tex::T_HOUND].clone();
        self.stealth.sync(scene, sim, &self.mats, &self.hound_surf, &hound_mat, self.time, dt);

        // the sky follows the camera (the client places its own camera from `App::camera`,
        // which is `sim.cam`)
        let cam = &sim.cam;
        if let Some(sky) = self.sky {
            scene.node(sky).set_position(v3(cam.pos.x, cam.pos.y - 25.0, cam.pos.z));
        }
        // lamps are on from dusk to dawn, on a client that has a dusk
        let lamps_on = self.caps.time_of_day && !(5.2..20.2).contains(&self.hour);
        self.far.sync(scene, &self.mats, sim, moved, lamps_on);
        // BOXING HOOK, GANG HOOK, PREJUDICE HOOK
        self.extra.sync(scene, &self.mats, sim);

        // cars
        let mut seen: HashSet<u32> = HashSet::with_capacity(sim.cars.len());
        let flash = (self.time * 6.0) as i32 % 2 == 0;
        let mut seat: Option<(V3, f32, u32)> = None;
        // the car the player is sat in: its place, attitude, kind and steering
        let mut in_car: Option<((V3, UnitQuaternion<f32>), CarKind, f32)> = None;
        let mut passenger: Option<((V3, UnitQuaternion<f32>), CarKind)> = None;
        // doors that somebody is using: the player's, and a passenger's
        let board = sim.board_view();
        let rider = sim.rider_view();
        let load = sim.load_view();
        let mut open: Vec<(u32, usize, f32)> = vec![];
        if let Some(b) = board.as_ref().filter(|b| !b.trap) {
            open.push((b.car, if b.side > 0.0 { 1 } else { 0 }, sim.door_open(b.car)));
        }
        if let Some((car, r)) = rider.as_ref().and_then(|r| r.car.map(|c| (c, r))) {
            let k = match r.state {
                RiderState::Reach => smooth(r.k, 0.0, 1.0),
                RiderState::In => 1.0 - smooth(r.k, 0.75, 1.0),
                _ => 0.0,
            };
            open.push((car, 0, k));
        }
        let cam = sim.cam.pos;
        for c in &sim.cars {
            seen.insert(c.id);
            if c.kind == CarKind::Trap {
                let (hip, h) = self.sync_trap(scene, c, self.time, dt);
                if c.driver == Driver::Player {
                    seat = Some((hip, h, c.id));
                }
                self.sync_load(scene, c, &load);
                continue;
            }
            let near = (c.x - cam.x).hypot(c.z - cam.z);
            let was = self.cars.get(&c.id).map(|g| g.detail);
            let detail = near < if was == Some(true) { DETAIL_VIEW + 12.0 } else { DETAIL_VIEW } || c.driver == Driver::Player || sim.player.car == Some(c.id) || open.iter().any(|o| o.0 == c.id);
            let rebuild = match self.cars.get(&c.id) {
                Some(g) => g.wreck != c.wreck || g.detail != detail,
                None => true,
            };
            if rebuild {
                if let Some(old) = self.cars.remove(&c.id) {
                    scene.remove(old.root);
                    if let Some(d) = old.driver {
                        scene.remove(d.root);
                    }
                }
                let g = self.build_car(scene, c, detail);
                self.cars.insert(c.id, g);
            }
            // sit the car on the slope
            let tilt = UnitQuaternion::rotation_between(&Vector3::y(), &crate::world::road_normal(c.x, c.z, c.upper)).unwrap_or_else(UnitQuaternion::identity);
            let frame = (v3(c.x, crate::world::road_y(c.x, c.z, c.upper), c.z), tilt * rot_y(c.h) * rot_z(c.roll));
            // somebody at the wheel of a car in traffic, when it is close enough to see them
            let want_driver = c.driver == Driver::Ai && !c.wreck && near < if self.cars[&c.id].driver.is_some() { DRIVER_VIEW + 8.0 } else { DRIVER_VIEW };
            if want_driver != self.cars[&c.id].driver.is_some() {
                let d = if want_driver {
                    // (DRIVEN HOOK: the story's driver when somebody is taking the player somewhere)
                    let look = sim.driven_car().filter(|d| d.0 == c.id).map_or(driver_look(c.id), |d| d.1);
                    let (hs, size) = if c.kind.is_cop() { self.human_surf(if c.kind == CarKind::Swat { HKind::Swat } else { HKind::Cop }, c.id) } else { self.ped_surf(look) };
                    Some(build_human(scene, &hs, size).with_hunch(look_hunch(look)))
                } else {
                    None
                };
                if let Some(old) = std::mem::replace(&mut self.cars.get_mut(&c.id).unwrap().driver, d) {
                    scene.remove(old.root);
                }
            }
            let show = self.show.filter(|_| c.driver == Driver::None);
            let time = self.time;
            let g = self.cars.get_mut(&c.id).unwrap();
            set(scene, g.root, frame.0, frame.1);
            if c.driver == Driver::Player {
                in_car = Some((frame, c.kind, g.steer));
            } else if sim.player.car == Some(c.id) {
                // DRIVEN HOOK: sat beside whoever is driving
                passenger = Some((frame, c.kind));
            }
            if !g.wreck {
                // wheels roll with the ground covered; the front pair steer
                let lock = show.map_or(c.steer, |s| s.1).clamp(-1.0, 1.0) * 0.52;
                g.steer += (lock - g.steer) * (dt * 9.0).min(1.0);
                if (g.steer - g.posed.1).abs() > 2e-3 || (c.odo - g.posed.0).abs() > 1e-4 {
                    g.posed = (c.odo, g.steer);
                    // (the model's wheels turn forward with a negative angle about their axle)
                    let roll = rot_z(-(c.odo / g.wheel_r).rem_euclid(2.0 * PI));
                    for (h, front) in &g.wheels {
                        scene.node(*h).set_rotation(if *front { rot_y(g.steer) * roll } else { roll });
                    }
                }
                for k in 0..2 {
                    let Some(h) = g.doors[k] else { continue };
                    let want = open.iter().find(|o| o.0 == c.id && o.1 == k).map(|o| o.2).or(show.map(|s| if k == 1 { s.0 } else { s.0 * 0.55 })).unwrap_or(0.0);
                    if (want - g.door[k]).abs() > 1e-3 {
                        g.door[k] = want;
                        // the driver's door opens with a positive turn about the hinge, the nearside one negative
                        scene.node(h).set_rotation(rot_y(if k == 1 { g.door_open } else { -g.door_open } * want));
                    }
                }
                if !g.lights.is_empty() {
                    let on = c.driver == Driver::Ai || (c.driver == Driver::Player && sim.heat.level > 0);
                    for (k, h) in g.lights.iter().enumerate() {
                        let lit = on && (flash == (k % 2 == 0));
                        if scene.get(*h).is_some_and(|n| n.visible != lit) {
                            scene.node(*h).set_visibility(lit);
                        }
                    }
                }
                if !g.lights.is_empty() && self.caps.lights && (c.driver == Driver::Ai || (c.driver == Driver::Player && sim.heat.level > 0)) {
                    // the roof light that is lit this instant, as a light on the street
                    let side = if flash { 0.45 } else { -0.45 };
                    scene.lights.push(Light { kind: LightKind::Blue, pos: frame.0 + frame.1 * v3(side, g.roof + 0.35, 0.0), dir: v3(0.0, -1.0, 0.0), color: 0x2a6bff, power: 1.0 });
                }
                if let Some(h) = g.lamps {
                    let lit = lamps_on && c.driver != Driver::None;
                    if scene.get(h).is_some_and(|n| n.visible != lit) {
                        scene.node(h).set_visibility(lit);
                    }
                    if let (true, Some((head, tail))) = (lit && near < LIGHT_VIEW, self.car_surf.get(&c.kind).and_then(|s| s.beams)) {
                        let ahead = frame.1 * v3(0.0, -0.07, 1.0).normalize();
                        scene.lights.push(Light { kind: LightKind::Head, pos: frame.0 + frame.1 * (head + v3(0.0, 0.0, 0.12)), dir: ahead, color: 0xfff0cc, power: if c.driver == Driver::Player { 1.3 } else { 1.0 } });
                        scene.lights.push(Light { kind: LightKind::Tail, pos: frame.0 + frame.1 * (tail + v3(0.0, 0.0, -0.3)), dir: -ahead, color: 0xff2a1a, power: 1.0 });
                    }
                }
                if let Some(d) = g.driver.as_mut() {
                    let mut gait = seated_gait(c.kind, seat_local(c.kind).0, Some(g.steer), frame, time + c.id as f32);
                    gait.look = (g.steer * 0.5, 0.0);
                    gait.grip = [crate::gesture::H_REINS; 2];
                    gait.near = near < crate::face::NEAR;
                    pose_human(scene, d, &gait, dt);
                }
            }
            self.sync_load(scene, c, &load);
        }
        let gone: Vec<u32> = self.cars.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.cars.remove(&k) {
                scene.remove(g.root);
                if let Some(d) = g.driver {
                    scene.remove(d.root);
                }
            }
        }        let gone: Vec<u32> = self.cars.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.cars.remove(&k) {
                scene.remove(g.root);
            }
        }
        let gone: Vec<u32> = self.traps.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.traps.remove(&k) {
                scene.remove(g.root);
                scene.remove(g.horse.rig.root);
                for r in g.reins {
                    scene.remove(r);
                }
                if let Some(d) = g.driver {
                    scene.remove(d.root);
                }
            }
        }

        // humans
        seen.clear();
        for h in &sim.humans {
            seen.insert(h.id);
            if !self.humans.contains_key(&h.id) {
                let (hs, size) = self.human_surf(h.kind, h.look);
                let g = build_human(scene, &hs, size).with_hunch(look_hunch(h.look));
                self.humans.insert(h.id, g);
            }
            let g = self.humans.get_mut(&h.id).unwrap();
            match h.rag.as_ref() {
                Some(rd) => pose_ragdoll(scene, g, rd, false),
                None => {
                    let mut gait = Gait::on_foot(h.x, h.y.max(surface_y(h.x, h.z)), h.z, h.heading, h.phase, h.speed);
                    gait.aiming = h.aiming;
                    gait.armed = h.armed && h.kind != HKind::Ped;
                    gait.t = self.time + h.id as f32;
                    gait.dead = h.dead;
                    gait.near = (h.x - cam.x).hypot(h.z - cam.z) < crate::face::NEAR;
                    stay_pose(&mut gait, h);
                    // BOXING HOOK: squared up, punching, hit, getting up; a lookout on his phone
                    if let Some(b) = crate::fight::human_pose(h, gait.t).filter(|_| !h.dead) {
                        gait.boxing = Some(b);
                        gait.grip = [crate::gesture::H_FIST; 2];
                        gait.hands = Some((b.hands, b.w));
                    } else if gait.near && gait.perf.look.is_none() && !h.actor && !h.dead && h.speed < 2.0 && sim.player.car.is_none() {
                        // somebody in the street looks at the player as he comes close
                        let d = (sim.player.x - h.x).hypot(sim.player.z - h.z);
                        if d < 4.5 && (h.id % 3 != 0 || d < 2.5) {
                            gait.perf.look = Some([sim.player.x, sim.player.y + 1.62, sim.player.z]);
                        }
                    }
                    pose_human(scene, g, &gait, dt)
                }
            }
        }
        let gone: Vec<u32> = self.humans.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.humans.remove(&k) {
                scene.remove(g.root);
            }
        }

        // whoever is being given a lift: waiting, walking round, getting in at the nearside door, sat
        match rider {
            Some(r) => {
                if self.rider.as_ref().is_some_and(|g| g.0 != r.look) {
                    if let Some((_, old)) = self.rider.take() {
                        scene.remove(old.root);
                    }
                }
                if self.rider.is_none() {
                    let (hs, size) = self.ped_surf(r.look);
                    self.rider = Some((r.look, build_human(scene, &hs, size).with_hunch(look_hunch(r.look))));
                }
                let car = r.car.and_then(|id| sim.cars.iter().find(|c| c.id == id));
                let g = &mut self.rider.as_mut().unwrap().1;
                let mut gait = Gait::on_foot(r.x, surface_y(r.x, r.z), r.z, r.heading, r.phase, r.speed);
                gait.t = self.time + 5.0;
                gait.near = (r.x - cam.x).hypot(r.z - cam.z) < crate::face::NEAR;
                match (r.state, car) {
                    (RiderState::Seated, Some(c)) if c.kind != CarKind::Trap => {
                        let tilt = UnitQuaternion::rotation_between(&Vector3::y(), &crate::world::road_normal(c.x, c.z, c.upper)).unwrap_or_else(UnitQuaternion::identity);
                        let frame = (v3(c.x, crate::world::road_y(c.x, c.z, c.upper), c.z), tilt * rot_y(c.h) * rot_z(c.roll));
                        gait = seated_gait(c.kind, -seat_local(c.kind).0, None, frame, self.time);
                    }
                    (RiderState::Seated, Some(c)) => {
                        // on the box of a trap, beside the driver
                        gait.sit = [1.0, 1.0];
                        gait.seat = seat_local(c.kind).2;
                        gait.hands = Some(([v3(0.1, HIP_Y + 0.12, 0.2), v3(-0.1, HIP_Y + 0.12, 0.2)], [1.0, 1.0]));
                    }
                    (RiderState::Reach | RiderState::In, Some(c)) => {
                        let stage = if r.state == RiderState::Reach { BoardStage::Reach } else { BoardStage::In };
                        board_pose(&mut gait, &BoardView { car: c.id, stage, k: r.k, trap: c.kind == CarKind::Trap, side: -1.0, seat_y: seat_local(c.kind).2 });
                    }
                    _ => {}
                }
                pose_human(scene, g, &gait, dt);
            }
            None => {
                if let Some((_, old)) = self.rider.take() {
                    scene.remove(old.root);
                }
            }
        }

        // player: on foot, getting in or out of something, sat on the trap, or at the wheel of a car
        let p = &sim.player;
        let mut player_hands: Option<(u32, [V3; 2])> = None;
        let carrying = load.carrying && p.car.is_none() && p.rag.is_none() && board.is_none();
        if scene.get(self.bale).is_some_and(|n| n.visible != carrying) {
            scene.node(self.bale).set_visibility(carrying);
        }
        if let Some((hip, h, id)) = seat {
            // driving the trap: sat on the box with the reins, looking where the camera looks
            let mut gait = Gait::on_foot(hip.x, hip.y, hip.z, h, 0.0, 0.0);
            gait.sit = [1.0, 1.0];
            gait.seat = seat_local(CarKind::Trap).2;
            gait.duck = 0.06;
            gait.t = self.time;
            gait.look = (wrap_angle_euclid(sim.cam.yaw - h), 0.0);
            let hands = rein_hands(self.time);
            gait.hands = Some(hands);
            gait.grip = [crate::gesture::H_REINS; 2];
            gait.perf = Perform { gesture: 0, pose: 0, ..sim.player.perf };
            gait.near = self.cam_near(hip);
            pose_human(scene, &mut self.player, &gait, dt);
            player_hands = Some((id, hand_world(&gait, &hands.0)));
        } else if let Some((frame, kind)) = passenger {
            // DRIVEN HOOK: in the passenger seat, hands in his lap, looking where the camera looks
            let mut gait = seated_gait(kind, -seat_local(kind).0, None, frame, self.time);
            let heading = sim.cars.iter().find(|c| Some(c.id) == p.car).map_or(p.heading, |c| c.h);
            gait.look = (wrap_angle_euclid(sim.cam.yaw - heading).clamp(-1.2, 1.2), 0.0);
            pose_human(scene, &mut self.player, &gait, dt);
        } else if let Some((frame, kind, steer)) = in_car {
            // at the wheel: in the seat, hands on the wheel, glancing where the camera looks
            let mut gait = seated_gait(kind, seat_local(kind).0, Some(steer), frame, self.time);
            let heading = sim.cars.iter().find(|c| Some(c.id) == p.car).map_or(p.heading, |c| c.h);
            gait.look = (wrap_angle_euclid(sim.cam.yaw - heading).clamp(-1.2, 1.2), 0.0);
            gait.grip = [crate::gesture::H_REINS; 2];
            gait.perf = Perform { gesture: 0, pose: 0, ..sim.player.perf };
            gait.near = self.cam_near(frame.0);
            pose_human(scene, &mut self.player, &gait, dt);
        } else if p.car.is_none() {
            match p.rag.as_ref() {
                Some(rd) => pose_ragdoll(scene, &self.player, rd, true),
                None => {
                    // the camera looks down on the player, so the line of fire drops by its pitch
                    let elev = (0.04 - sim.cam.pitch).clamp(-1.0, 0.6);
                    let mut gait = Gait::on_foot(p.x, p.y.max(surface_y(p.x, p.z)), p.z, p.heading, p.phase, p.speed);
                    gait.aiming = p.aim_t > 0.0 && board.is_none() && !carrying;
                    gait.elev = elev;
                    // (a man in the middle of a gesture or sat down has put the gun away; BOXING HOOK:
                    // nothing in his hands unless he has drawn a gun)
                    gait.armed = board.is_none() && !carrying && !self.story_unarmed && !sim.boxing.fists && (p.perf.gesture == 0 && p.perf.pose == 0 || p.aim_t > 0.0);
                    gait.weapon = p.weapon;
                    gait.dead = p.dead;
                    // STEALTH HOOK: crouched (not while swimming: then he is low in the water)
                    gait.sneak = if p.moves.crouch && !p.moves.swim { 1.0 } else { 0.0 };
                    gait.look = (wrap_angle_euclid(sim.cam.yaw - p.heading), elev);
                    gait.t = self.time;
                    gait.near = self.cam_near(v3(p.x, p.y, p.z));
                    // STORY HOOK: how a scene has Ladjo act (`gesture.rs`)
                    gait.perf = p.perf;
                    if board.is_none() && p.speed < 0.1 {
                        seat_pose(&mut gait, p.perf.pose);
                    } else {
                        gait.perf.gesture = 0;
                    }
                    if let Some(b) = board {
                        board_pose(&mut gait, &b);
                        gait.grip = [crate::gesture::H_OPEN; 2];
                    }
                    if carrying {
                        // both arms round the bale against his chest
                        gait.hands = Some(([v3(0.33, 1.06, 0.36), v3(-0.33, 1.06, 0.36)], [1.0, 1.0]));
                        gait.duck = -0.06;
                        gait.grip = [crate::gesture::H_OPEN; 2];
                        gait.perf.gesture = 0;
                    } else if let Some(b) = crate::boxing::pose(&sim.boxing.me, self.time).filter(|_| board.is_none() && !p.dead && sim.boxing.fists) {
                        // BOXING HOOK: his hands up, the punch he is throwing, a slip, a hit
                        gait.boxing = Some(b);
                        gait.grip = [crate::gesture::H_FIST; 2];
                        gait.hands = Some((b.hands, b.w));
                        gait.armed = false;
                        gait.aiming = false;
                    }
                    pose_human(scene, &mut self.player, &gait, dt);
                    // MOVES HOOK: sprint, jump and rolls over the walk (render/moves.rs)
                    if board.is_none() && !p.dead {
                        moves::pose(scene, &mut self.player, &mut self.moves_gfx, p, (gait.x, gait.y, gait.z, gait.heading), dt);
                    }
                }
            }
        }
        if let Some((id, hands)) = player_hands {
            // (the horse was posed with the trap above; its points are recomputed cheaply here)
            if let Some(g) = self.traps.get(&id) {
                let pts = g.horse_points.clone();
                self.sync_reins(scene, id, Some(hands), &pts);
            }
        }

        // street props (only the ones near the player get scene nodes)
        seen.clear();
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
            let y = if pr.state == 0 { surface_y(pr.x, pr.z) } else { pr.y + lift };
            set(scene, self.props[&pr.id], v3(pr.x, y, pr.z), rot_y(pr.yaw) * rot_x(pr.tumble));
        }
        let gone: Vec<u32> = self.props.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(h) = self.props.remove(&k) {
                scene.remove(h);
            }
        }

        // pickups, and the markers that are kept in the same list: job destinations (tag 1) and
        // work boards (tag 2)
        seen.clear();
        for pk in &sim.pickups {
            seen.insert(pk.id);
            if pk.tag == 1 {
                if !self.markers.contains_key(&pk.id) {
                    let m = self.build_marker(scene, pk.x, pk.z, pk.amount as f32 / 10.0);
                    self.markers.insert(pk.id, m);
                }
                let (root, beacon) = self.markers[&pk.id];
                // (a marker over a vehicle moves with it)
                scene.node(root).set_position(v3(pk.x, surface_y(pk.x, pk.z), pk.z));
                let pulse = 1.0 + 0.07 * (self.time * 3.2).sin();
                scene.node(beacon).set_rotation(rot_y(self.time * 0.6)).set_scale(v3(pulse, 1.0 + 0.5 * (pulse - 1.0), pulse));
                continue;
            }
            if !self.pickups.contains_key(&pk.id) {
                let i = match pk.kind {
                    PickKind::Health => 0,
                    PickKind::Armor => 1,
                    PickKind::Ammo => 2,
                    PickKind::Cash => 3,
                };
                let h = mesh_node(scene, vec![(self.pick_surf[i].clone(), self.mats.glow.clone())], false);
                if pk.tag == 2 {
                    scene.node(h).set_scale(v3(0.45, 0.45, 0.45));
                }
                self.pickups.insert(pk.id, h);
            }
            let bob = (self.time * 2.5 + pk.id as f32).sin() * 0.15;
            // a board's marker floats over its little roof
            let y = surface_y(pk.x, pk.z) + if pk.tag == 2 { 2.75 } else if pk.kind == PickKind::Cash { 0.5 } else { 1.1 } + bob;
            set(scene, self.pickups[&pk.id], v3(pk.x, y, pk.z), rot_y(self.time * 2.0 + pk.id as f32));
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

        // rockets
        seen.clear();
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

        // helicopter
        let hl = &sim.heli;
        scene.node(self.heli).set_visibility(hl.active);
        if hl.active {
            let tilt = if hl.down { 0.5 } else { 0.12 };
            set(scene, self.heli, v3(hl.x, hl.y, hl.z), rot_y(hl.yaw) * rot_x(tilt));
            scene.node(self.heli_rotor).set_rotation(rot_y(hl.spin));
            scene.node(self.heli_tail).set_rotation(rot_x(hl.spin * 1.3));
        }

        // effects
        let fx = std::mem::take(&mut sim.fx);
        for f in &fx {
            self.apply_fx(scene, f);
        }
        sim.fx = fx;
        let cam = sim.cam.pos;
        self.fx.update(scene, &sim.cars, cam, dt);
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
        all.extend((0..meshgen::PERSON_COUNT).map(|i| (meshgen::person_models(i), meshgen::person_bones(i))));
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
        let joints = [("thigh_l", "body"), ("thigh_r", "body"), ("spine", "body"), ("spine2", "spine"), ("chest", "spine2"), ("chest2", "chest"), ("clav_l", "chest2"), ("clav_r", "chest2"), ("head", "chest2"), ("upper_l", "clav_l"), ("upper_r", "clav_r"), ("shin_l", "thigh_l"), ("foot_l", "shin_l"), ("foot_r", "shin_r"), ("toe_l", "foot_l"), ("toe_r", "foot_r")];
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
        let joints = [("thigh_l", "body"), ("thigh_r", "body"), ("spine", "body"), ("spine2", "spine"), ("chest", "spine2"), ("chest2", "chest"), ("clav_l", "chest2"), ("clav_r", "chest2"), ("head", "chest2"), ("upper_l", "clav_l"), ("upper_r", "clav_r"), ("shin_l", "thigh_l"), ("shin_r", "thigh_r"), ("foot_l", "shin_l"), ("foot_r", "shin_r"), ("toe_l", "foot_l"), ("toe_r", "foot_r")];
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

    /// A cell is a pure function of its coordinates: made twice, it is the same to the last vertex.
    #[test]
    fn a_cell_generated_twice_is_identical() {
        let sum = |p: &Parts| {
            let geos = [&p.solid, &p.glow, &p.gloss, &p.lamp].into_iter().chain(p.tex.iter().map(|t| &t.1)).chain(p.water.iter().map(|t| &t.1));
            geos.map(|g| (g.v.len(), g.t.len(), g.v.iter().map(|v| (v.position.x as f64 + 3.0 * v.position.y as f64 + 7.0 * v.position.z as f64 + 11.0 * v.tex_coord.x as f64).to_bits()).fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b)))).collect::<Vec<_>>()
        };
        // the whole planned heartland, and a few blocks of the procedural land round it
        use crate::plan::{H as PH, I0, J0, W as PW};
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
        let mut r = Render::new(&mut scene, Caps::FULL);
        r.sync(&mut scene, &mut s, 1.0 / 60.0);
        assert!(r.far.nodes[..3].iter().all(|n| n.is_some()), "ground, buildings and far trees are there from the first frame");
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

    /// Everything the renderer builds from the Blender models can be built and posed: every kind
    /// of car whole and burnt out, the people, the props, a lift with its passenger, loads.
    #[test]
    fn the_scene_can_be_posed_through_cars_wrecks_people_and_jobs() {
        let mut s = Sim::new(26);
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene, Caps::FULL);
        r.hour = 22.0;
        r.show = Some((1.0, 0.7));
        let (x, z) = (s.player.x, s.player.z);
        use CarKind::*;
        for (k, kind) in [Hatch, Mini, Sedan, Sports, Jeep, Van, Police, Swat].into_iter().enumerate() {
            s.spawn_car(kind, x - 14.0 + k as f32 * 4.2, z - 9.0, 0.5, CAR_COLORS[k]);
        }
        for k in 0..13 {
            let i = s.spawn_human(if k < 10 { HKind::Ped } else if k < 12 { HKind::Cop } else { HKind::Swat }, x - 6.0 + k as f32, z - 4.0);
            s.humans[i].look = k;
        }
        run(&mut s, &mut scene, &mut r, 0.5);
        let n = scene.len();
        for c in s.cars.iter_mut().filter(|c| !c.is_trap()) {
            c.wreck = true;
        }
        run(&mut s, &mut scene, &mut r, 0.5);
        assert!(scene.len() < n, "wrecks have no glass, lamps or lights");
        // a lift: the passenger walks over and gets in
        let id = s.spawn_car(Sedan, x + 3.0, z + 3.0, 0.0, 0xffffff);
        let c = s.cars.iter_mut().find(|c| c.id == id).unwrap();
        c.driver = Driver::Player;
        s.player.car = Some(id);
        assert!(s.job_start(JobKind::Lift, 3, None));
        run(&mut s, &mut scene, &mut r, 9.0);
        assert!(s.rider_view().is_some_and(|v| v.state == RiderState::Seated), "{:?}", s.rider_view());
        s.job_cancel();
        // scrap and hay put a load on the roof
        for kind in [JobKind::Scrap, JobKind::Hay] {
            if s.job_start(kind, 1, None) {
                if let Some(j) = s.jobs.active.as_mut() {
                    j.load = vec![PropKind::Fridge, PropKind::Washer, PropKind::Cooker, PropKind::Bale];
                    j.car = Some(id);
                    j.carrying = true;
                }
                run(&mut s, &mut scene, &mut r, 0.3);
                s.job_cancel();
                run(&mut s, &mut scene, &mut r, 0.1);
            }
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
