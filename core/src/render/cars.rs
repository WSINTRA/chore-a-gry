//! The cars' figures: their surfaces (glass, doors, lamps, beams, a lower detail far off), the car
//! built from them, who sits at the wheel of a car in traffic, and the loads packed on a deck.
//! Moved out of `render.rs` as it was (AGILE.md 10.2).
use super::*;

/// One front door of a car: the panel with its trim, its paint and its glass, hinged at `pivot`.
pub(super) struct DoorSurf {
    pub(super) mesh: Mesh,
    pub(super) paint: Option<Mesh>,
    pub(super) glass: Option<Mesh>,
    pub(super) pivot: V3,
}

/// The meshes of one kind of car (assets/CARS.md), shared by every car of that kind. They are in
/// the model's frame: +x ahead, +z the driver's side.
pub(super) struct CarSurf {
    pub(super) tex: usize,
    pub(super) body: Mesh,
    pub(super) paint: Option<Mesh>,
    pub(super) glass: Option<Mesh>,
    /// [nearside, driver's]
    pub(super) doors: [Option<DoorSurf>; 2],
    /// the bus's entrance folds in two: its rear leaf (`door_fl2`), which turns the other way
    /// from the front one (`door_fl`)
    pub(super) leaf: Option<DoorSurf>,
    /// mesh, hub, and whether it steers
    pub(super) wheels: Vec<(Mesh, V3, bool)>,
    /// roof-light lenses of the police kinds: the lens, the same lens lit, where it is
    pub(super) lights: Vec<(Mesh, Mesh, V3)>,
    /// the van's roof rack
    pub(super) rack: Option<(Mesh, V3)>,
    /// Any other part of the model, by its name (`render/farmgfx.rs` poses and shows them: a
    /// steering wheel, handlebars, the `opt_` parts a vehicle has or has not): the mesh, where
    /// it is, and whether it is painted the vehicle's colour (`<name>_paint`).
    pub(super) extras: Vec<(String, Mesh, V3, bool)>,
    /// head and tail lamps as glowing discs, in the car's own frame
    pub(super) lamps: Option<Mesh>,
    /// the middle of the headlamps and of the tail lamps, in the car's own frame
    pub(super) beams: Option<(V3, V3)>,
    pub(super) wheel_r: f32,
    pub(super) door_open: f32,
    /// height of the roof, for what is carried on it
    pub(super) roof: f32,
    /// The whole car as three coarsened meshes (everything unpainted, the paint, the glass) with
    /// its doors shut and wheels straight: how it is drawn from a distance, where nothing on it
    /// moves.
    pub(super) far: (Mesh, Option<Mesh>, Option<Mesh>),
}

pub(super) fn car_surf(kind: CarKind) -> CarSurf {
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
    let (body, glass, _) = split("body").unwrap_or_else(|| panic!("{} has no body", meshgen::car_name(i)));
    let far = {
        let (mut plain, mut paint, mut pane) = (Geo::default(), Geo::default(), Geo::default());
        for m in models.iter().filter(|m| m.name != "rack" && !m.name.starts_with("light_") && !m.name.starts_with("opt_")) {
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
            // (the dumper steers with its back pair: `farmgfx::steers_behind`)
            wheels.push((m, p, front != farmgfx::steers_behind(kind)));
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
    let known = |n: &str| matches!(n, "body" | "body_paint" | "rack" | "wheel_fl" | "wheel_fr" | "wheel_rl" | "wheel_rr") || n.starts_with("door_") || n.starts_with("light_");
    let extras = models.iter().filter(|m| !known(&m.name)).map(|m| (m.name.clone(), m.geo.clone().build(), m.pivot, m.name.ends_with("_paint"))).collect();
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
        leaf: door("door_fl2"),
        wheels,
        lights,
        rack: whole("rack"),
        extras,
        lamps,
        beams,
        wheel_r: info.map_or(0.3, |n| n.wheel_radius),
        door_open: info.map_or(1.08, |n| n.door_open),
        roof,
        far,
    }
}

/// Where a car stands and how it is turned: on the slope of the carriageway under its middle,
/// lifted and tipped by the kerbs under its tyres (`Car::lift`: two up on the flags, a wheel
/// up a verge's kerb; a wreck at the kerb down on its rims). One left at the kerb and one
/// driven stand by the same rule: it does not move when somebody starts it.
pub(crate) fn car_frame(c: &Car) -> (V3, UnitQuaternion<f32>) {
    car_frame_lifted(c, c.lift())
}

/// `car_frame` with the kerbs' `lift` given (as drawn on its springs: `render/kerbspring.rs`).
pub(super) fn car_frame_lifted(c: &Car, lift: crate::sim::parking::Rest) -> (V3, UnitQuaternion<f32>) {
    let f = c.footing();
    let tilt = UnitQuaternion::rotation_between(&Vector3::y(), &f.normal()).unwrap_or_else(UnitQuaternion::identity);
    if lift == Default::default() {
        return (v3(c.x, f.road(), c.z), tilt * rot_y(c.h) * rot_z(c.roll));
    }
    (v3(c.x, f.road() + lift.up, c.z), tilt * rot_y(c.h) * rot_z(c.roll + lift.roll) * rot_x(-lift.pitch))
}

/// The model's place under `car_frame`: a quarter turn (its +x ahead), and a wreck that has been
/// moved down on its flat tyres and not quite level (one still at the kerb is posed on its rims
/// by `Car::rest`); one whose tyres a stinger has holed sat down on them as far as they have
/// gone, lower on the side that is further down (`sim/tyres.rs`).
pub(crate) fn model_set(c: &Car, wheel_r: f32) -> (V3, UnitQuaternion<f32>) {
    let quarter = rot_y(-PI / 2.0);
    if c.wreck && c.rest.is_none() {
        let k = (c.id % 7) as f32 / 6.0 - 0.5;
        (v3(0.0, -0.3 * wheel_r, 0.0), quarter * rot_x(0.05 * k) * rot_z(0.025 - 0.03 * k))
    } else if c.tyres.flat() > 0.0 {
        // (the model's +z is its right: the left side lower tips it down on the left; the front
        // lower, its nose down)
        let d = c.tyres.down;
        let nose = (d[0] + d[1] - d[2] - d[3]) * 0.5;
        (v3(0.0, -0.34 * wheel_r * c.tyres.flat(), 0.0), quarter * rot_x(-0.07 * c.tyres.lean()) * rot_z(-0.03 * nose))
    } else {
        (V3::zeros(), quarter)
    }
}

pub(super) struct CarGfx {
    pub(super) root: H,
    /// the model's frame under `root`: a quarter turn, and sunk on its tyres when burnt out
    pub(super) frame: H,
    pub(super) wheels: Vec<(H, bool)>,
    /// [nearside, driver's], hinged at their front edges
    pub(super) doors: [Option<H>; 2],
    /// the second leaf of a folding door (`CarSurf::leaf`), posed with the nearside door
    pub(super) leaf: Option<H>,
    /// the lit copies of the roof-light lenses
    pub(super) lights: Vec<H>,
    pub(super) lamps: Option<H>,
    pub(super) rack: Option<H>,
    /// the model's other parts (`CarSurf::extras`, by their place in it)
    pub(super) extras: Vec<(usize, H)>,
    /// each wheel's radius, where they are not all one size (the tractor's); else empty
    pub(super) radii: Vec<f32>,
    /// what a job has put on the roof
    pub(super) load: Vec<H>,
    /// an NPC at the wheel, drawn only when the car is near the camera
    pub(super) driver: Option<HumanGfx>,
    pub(super) wreck: bool,
    /// built stripped (`Car::stripped`, a banger: its glass out, in its derby paint)
    pub(super) stripped: bool,
    /// built as it was left at the kerb (`Car::rest`): a wreck sits differently once moved
    pub(super) rested: bool,
    /// built in full, with wheels and doors that move; a car a long way off is three meshes
    pub(super) detail: bool,
    pub(super) wheel_r: f32,
    /// how far down its tyres were when its frame was last set (`model_set`)
    pub(super) sag: f32,
    pub(super) door_open: f32,
    pub(super) roof: f32,
    /// what the wheels and doors were last set to, so they are only touched when they move
    pub(super) steer: f32,
    pub(super) posed: (f32, f32),
    pub(super) door: [f32; 2],
    /// Put in its place while it sleeps at the kerb (`Car::asleep`): not posed again until it wakes.
    pub(super) placed: bool,
}

/// NPC drivers are drawn within this distance of the camera.
pub(super) const DRIVER_VIEW: f32 = 45.0;

/// Cars are built in full (wheels that roll and steer, doors that open) within this distance of
/// the camera, and go back to the simple form a little further out.
pub(super) const DETAIL_VIEW: f32 = 55.0;

/// Size of the cubes the far form of a car is coarsened to (`meshgen::coarse`), metres.
pub(super) const FAR_CELL: f32 = 0.11;

/// Which townsperson drives a vehicle.
pub(super) fn driver_look(id: u32) -> Look {
    crate::sim::trap_driver_look(id)
}

/// The surfaces of one of the Blender-built props: its parts as they stand, the `_paint` part (the
/// wheelie bin's tub) multiplied by `color`.
/// Where a vehicle carries a load (`Render::load_deck`), in its own frame: from `x0` (back) to
/// `x1` along it, `half` either side of the middle, standing on `y`; lots on it are drawn at
/// `scale`, at most `layers` high.
#[derive(Clone, Copy, Debug)]
pub(super) struct LoadDeck {
    pub(super) x0: f32,
    pub(super) x1: f32,
    pub(super) half: f32,
    pub(super) y: f32,
    pub(super) scale: f32,
    pub(super) layers: usize,
}

/// The model a lot of a job's load is drawn with.
pub(super) fn load_model(kind: PropKind) -> PropModel {
    match kind {
        PropKind::Fridge => PropModel::Fridge,
        PropKind::Cooker => PropModel::Cooker,
        PropKind::Bale => PropModel::Bale,
        _ => PropModel::Washer,
    }
}

/// The box round a prop model, in its own frame.
pub(super) fn prop_bounds(m: PropModel) -> (V3, V3) {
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

/// The bricks a wreck with its wheels taken stands on (`Car::bricks`): under each hub of
/// `wheels` (the model's frame, its origin on the ground), a stack of house bricks laid
/// crosswise course on course up to the hub, each a little askew, in two reds.
fn brick_stacks(wheels: &[(Mesh, V3, bool)], seed: u32) -> Surfs {
    let (mut a, mut b) = (Geo::default(), Geo::default());
    a.uv_fix = Some(crate::meshgen::pal_uv(0x8a3e2a));
    b.uv_fix = Some(crate::meshgen::pal_uv(0xa0563a));
    for (k, (_, hub, _)) in wheels.iter().enumerate() {
        // in from the wheel's middle a little, under the drum
        let (x, z) = (hub.x, hub.z - hub.z.signum() * 0.1);
        let courses = ((hub.y - 0.04) / 0.068).floor().max(1.0) as usize;
        for c in 0..courses {
            let r = |n: u32| (crate::math::hash(seed as i32, (k * 16 + c) as i32, 90 + n) % 1000) as f32 / 1000.0 - 0.5;
            let y = c as f32 * 0.068 + 0.033;
            let along = c % 2 == 0;
            let g = if (k + c) % 3 == 0 { &mut b } else { &mut a };
            // two bricks side by side in a course, at right angles to the course under
            for s in [-1.0f32, 1.0] {
                let (ox, oz) = if along { (0.0, s * 0.054) } else { (s * 0.054, 0.0) };
                let size = if along { v3(0.215, 0.065, 0.1025) } else { v3(0.1025, 0.065, 0.215) };
                g.cuboid(v3(x + ox + r(1) * 0.03, y, z + oz + r(2) * 0.03), size);
            }
        }
    }
    vec![(a.build(), Mat::Solid), (b.build(), Mat::Solid)]
}

impl Render {
    pub(super) fn build_car(&mut self, scene: &mut Scene, c: &Car, detail: bool) -> CarGfx {
        let s = self.car_surf.entry(c.kind).or_insert_with(|| Rc::new(car_surf(c.kind))).clone();
        let t = s.tex;
        // a wreck is burnt out all over (soot, rust, primer: `Mat::Burnt`), with no glass or
        // lamps left in it
        let (plain, paint) = if c.wreck { (Mat::Burnt(t), Mat::Burnt(t)) } else { (Mat::Tex(t), Mat::Tint(t, c.color)) };
        let root = pivot(scene);
        let frame = pivot(scene);
        scene.link(frame, root);
        let (at, turn) = model_set(c, s.wheel_r);
        scene.node(frame).set_position(at).set_rotation(turn);
        // a door off another car, or in primer (`Car::panel`)
        let door_paint = if c.panel != 0 && !c.wreck { Mat::Tint(t, c.panel) } else { paint };
        let panel_of = |mesh: &Mesh, paint_mesh: &Option<Mesh>, glass: &Option<Mesh>, paint: Mat| {
            let mut surfs = vec![(mesh.clone(), plain)];
            if let Some(p) = paint_mesh {
                surfs.push((p.clone(), paint));
            }
            // (a stripped car, `Car::stripped`, has had its glass taken out as a wreck's is gone)
            if let (Some(g), false) = (glass, c.wreck || c.stripped.is_some()) {
                surfs.push((g.clone(), Mat::Glass(t)));
            }
            surfs
        };
        let panel = |mesh: &Mesh, paint_mesh: &Option<Mesh>, glass: &Option<Mesh>| panel_of(mesh, paint_mesh, glass, paint);
        let body = mesh_node(scene, if detail { panel(&s.body, &s.paint, &s.glass) } else { panel(&s.far.0, &s.far.1, &s.far.2) }, true);
        scene.link(body, frame);
        let child = |scene: &mut Scene, surfs: Surfs, at: V3| {
            let h = mesh_node(scene, surfs, false);
            scene.node(h).set_position(at);
            scene.link(h, frame);
            h
        };
        let wheels = if !detail {
            vec![]
        } else if c.wreck && c.bricks {
            // the wheels taken, and the hubs left on stacks of bricks (once it has been shoved off
            // them, down on its sills: the bricks stay where they were, which nobody will look for)
            if c.rest.is_some() {
                let h = mesh_node(scene, brick_stacks(&s.wheels, crate::math::hash((c.x * 2.0).round() as i32, (c.z * 2.0).round() as i32, 91)), true);
                scene.link(h, frame);
            }
            vec![]
        } else {
            s.wheels.iter().map(|(m, p, front)| (child(scene, vec![(m.clone(), plain)], *p), *front)).collect()
        };
        let mut doors = [None, None];
        for (k, d) in s.doors.iter().enumerate() {
            let (Some(d), true) = (d, detail) else { continue };
            let h = child(scene, panel_of(&d.mesh, &d.paint, &d.glass, door_paint), d.pivot);
            if c.wreck && (c.id + k as u32) % 3 == 0 {
                // left hanging open
                scene.node(h).set_rotation(rot_y(if k == 1 { 0.5 } else { -0.35 }));
            }
            doors[k] = Some(h);
        }
        let leaf = s.leaf.as_ref().filter(|_| detail).map(|d| child(scene, panel_of(&d.mesh, &d.paint, &d.glass, door_paint), d.pivot));
        let mut lights = vec![];
        if !c.wreck {
            for (lens, lit, at) in &s.lights {
                child(scene, vec![(lens.clone(), plain)], *at);
                let h = child(scene, vec![(lit.clone(), Mat::Glow)], *at);
                scene.node(h).set_scale(v3(1.04, 1.04, 1.04)).set_visibility(false);
                lights.push(h);
            }
        }
        // (FARM HOOK: the parts only some models have; which are shown: `render/farmgfx.rs`)
        let extras: Vec<(usize, H)> = if detail {
            s.extras
                .iter()
                .enumerate()
                .map(|(k, (name, m, at, painted))| {
                    let h = child(scene, vec![(m.clone(), if *painted { paint } else { plain })], *at);
                    scene.node(h).set_visibility(farmgfx::part_shown(c, name));
                    (k, h)
                })
                .collect()
        } else {
            vec![]
        };
        let radii = if s.wheels.iter().any(|w| (w.1.y - s.wheel_r).abs() > 0.03) { s.wheels.iter().map(|w| w.1.y).collect() } else { vec![] };
        let rack = s.rack.as_ref().map(|(m, at)| {
            let h = child(scene, vec![(m.clone(), plain)], *at);
            scene.node(h).set_visibility(c.id % 3 == 0);
            h
        });
        let lamps = s.lamps.as_ref().filter(|_| !c.wreck && c.stripped.is_none()).map(|m| {
            let h = mesh_node(scene, vec![(m.clone(), Mat::CarLamp)], false);
            scene.node(h).set_visibility(false);
            scene.link(h, root);
            h
        });
        CarGfx { root, frame, wheels, doors, leaf, lights, lamps, rack, extras, radii, load: vec![], driver: None, wreck: c.wreck, stripped: c.stripped.is_some(), rested: c.rest.is_some(), detail, wheel_r: s.wheel_r, sag: 0.0, door_open: s.door_open, roof: s.roof, steer: 0.0, posed: (f32::MAX, 0.0), door: [0.0; 2], placed: false }
    }

    /// What a job has put on a vehicle: lots of scrap roped on the roof (the van's rack comes out
    /// for it) or behind the seat of a trap, hay bales stacked the same way.
    pub(super) fn sync_load(&mut self, scene: &mut Scene, c: &Car, load: &LoadView) {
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
    pub(super) fn load_deck(kind: CarKind, roof: f32) -> LoadDeck {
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
    pub(super) fn load_pose(kind: PropKind, deck: &LoadDeck) -> (UnitQuaternion<f32>, V3, V3) {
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
    pub(super) fn pack_load(deck: &LoadDeck, items: &[PropKind], seed: usize) -> Vec<Option<(V3, UnitQuaternion<f32>)>> {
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
}

/// Where the player sits, as the cars step of `Render::sync` found him: on a trap's box (the hip,
/// the heading, the trap), beside a driver, or at the wheel (the car's frame, kind and steering).
pub(super) struct Seats {
    pub(super) seat: Option<(V3, f32, u32)>,
    pub(super) in_car: Option<((V3, UnitQuaternion<f32>), CarKind, f32)>,
    pub(super) passenger: Option<((V3, UnitQuaternion<f32>), CarKind)>,
    /// Sat beside the driver of a trap (not `Mount::Driving` it): his hip point and the cart's
    /// heading.
    pub(super) ride: Option<(V3, f32)>,
}

impl Render {
    /// The cars and the traps: built, rebuilt or dropped, placed, their wheels, doors and lights, and
    /// the drivers in traffic. Says where the player sits, if he is in one.
    pub(super) fn sync_cars(&mut self, scene: &mut Scene, sim: &Sim, lamps_on: bool, board: Option<BoardView>, rider: &Option<crate::jobs::RiderView>, load: &LoadView, dt: f32) -> Seats {
        // cars
        let mut seen: HashSet<u32> = HashSet::with_capacity(sim.posing().vehicles.len());
        let flash = (self.time * 6.0) as i32 % 2 == 0;
        let mut seat: Option<(V3, f32, u32)> = None;
        // what he is on: at the wheel or the reins of it, or sat beside whoever is
        let mount = sim.mount();
        // the car the player is sat in: its place, attitude, kind and steering
        let mut in_car: Option<((V3, UnitQuaternion<f32>), CarKind, f32)> = None;
        let mut passenger: Option<((V3, UnitQuaternion<f32>), CarKind)> = None;
        let mut ride: Option<(V3, f32)> = None;
        // doors that somebody is using: the player's, and a passenger's
        let open = doors_in_use(sim, &board, rider);
        let lit = Lights { sim, flash, lamps_on };
        let cam = sim.shot().pos;
        for c in sim.posing().vehicles {
            // (the bikes are posed by `render/motos.rs`)
            if c.kind == CarKind::Moto {
                continue;
            }
            seen.insert(c.id);
            if c.kind == CarKind::Trap {
                // (what its driver does on the box, if anything: `sim::BoxActs`)
                if let Some(g) = self.traps.get_mut(&c.id) {
                    g.drive.cued = sim.parts().get::<BoxActs>().and_then(|b| b.by.iter().find(|a| a.id == c.id)).map_or((0, 0.0), |a| (a.gesture, a.t));
                }
                let (hip, h, rider) = self.sync_trap(scene, c, self.time, dt, crate::ride::view(sim, c.id));
                if mount == Mount::Driving(c.id) {
                    seat = Some((hip, h, c.id));
                } else if mount.seated() == Some(c.id) {
                    // sat beside somebody else driving it
                    ride = Some((rider, h));
                }
                self.sync_load(scene, c, &load);
                continue;
            }
            let near = (c.x - cam.x).hypot(c.z - cam.z);
            let was = self.cars.get(&c.id).map(|g| g.detail);
            let detail = near < if was == Some(true) { DETAIL_VIEW + 12.0 } else { DETAIL_VIEW } || farmgfx::whole_always(c.kind) || c.driver == Driver::Player || sim.posing().him.car == Some(c.id) || open.iter().any(|o| o.0 == c.id);
            self.rebuild_car(scene, c, detail);
            // asleep at the kerb and already in its place: nothing on it moves
            let still = c.asleep && self.show.is_none() && !open.iter().any(|o| o.0 == c.id);
            if still && self.cars[&c.id].placed {
                continue;
            }
            // (TURNROLL: the tractor, the quad and the scooter rolled out of a turn: `render/turnroll.rs`)
            let frame = self.turnroll.frame(c, self.kerbs.frame(c, dt), dt);
            self.traffic_driver(scene, c, near);
            let show = self.show.filter(|_| c.driver == Driver::None);
            let time = self.time;
            let g = self.cars.get_mut(&c.id).unwrap();
            set(scene, g.root, frame.0, frame.1);
            g.placed = still;
            if mount == Mount::Driving(c.id) {
                in_car = Some((frame, c.kind, g.steer));
            } else if mount.seated() == Some(c.id) {
                // DRIVEN HOOK: sat beside whoever is driving
                passenger = Some((frame, c.kind));
            }
            if !g.wreck {
                // sat down on tyres a stinger has holed (`model_set`), as they go
                let sag = c.tyres.flat();
                if (sag - g.sag).abs() > 0.004 {
                    g.sag = sag;
                    let (at, turn) = model_set(c, g.wheel_r);
                    scene.node(g.frame).set_position(at).set_rotation(turn);
                }
                roll_wheels(scene, g, c, show, dt);
                if let Some(s) = self.car_surf.get(&c.kind).filter(|_| super::turnroll::feel(c.kind).is_some()) {
                    super::turnroll::keep_wheels(scene, g, s, self.turnroll.roll(c.id));
                }
                if !g.extras.is_empty() {
                    if let Some(s) = self.car_surf.get(&c.kind) {
                        farmgfx::pose_parts(scene, g, s, c);
                    }
                }
                swing_doors(scene, g, c, show, &open);
                lit.pose(scene, g, c, frame, near, self.car_surf.get(&c.kind).and_then(|s| s.beams));
                if let Some(d) = g.driver.as_mut() {
                    let mut gait = seated_gait(seat_local(c.kind), Some(g.steer), frame, time + c.id as f32);
                    gait.look = (g.steer * 0.5, 0.0);
                    gait.grip = [crate::gesture::H_REINS; 2];
                    gait.near = near < crate::face::NEAR;
                    // (DRIVEN HOOK: the story's driver speaks as she drives)
                    if let Some(dv) = c.driven.as_ref() {
                        gait.perf = crate::gesture::Perform { gesture: 0, pose: 0, hands: [0; 2], ..dv.perf };
                    }
                    pose_human(scene, d, &gait, dt);
                }
            }
            self.sync_load(scene, c, &load);
        }
        self.drop_gone(scene, &seen);
        self.turnroll.keep(&seen);
        self.kerbs.keep(&seen);
        Seats { seat, in_car, passenger, ride }
    }

    /// Builds the car's figure again when it is not the one the car needs now: wrecked, come
    /// near or gone far (`detail`), a wreck moved from where it was left, stripped; or builds
    /// its first.
    fn rebuild_car(&mut self, scene: &mut Scene, c: &Car, detail: bool) {
        let rebuild = match self.cars.get(&c.id) {
            Some(g) => g.wreck != c.wreck || g.detail != detail || (c.wreck && g.rested != c.rest.is_some()) || g.stripped != c.stripped.is_some(),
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
    }

    /// Somebody at the wheel of a car in traffic, when it is close enough to see them: built as
    /// it comes near, dropped as it goes.
    fn traffic_driver(&mut self, scene: &mut Scene, c: &Car, near: f32) {
        let want_driver = c.driver == Driver::Ai && !c.wreck && near < if self.cars[&c.id].driver.is_some() { DRIVER_VIEW + 8.0 } else { DRIVER_VIEW };
        if want_driver != self.cars[&c.id].driver.is_some() {
            let d = if want_driver {
                // (DRIVEN HOOK: the story's driver when somebody is taking the player somewhere)
                let look = c.driven.as_ref().map_or(driver_look(c.id), |d| d.look);
                // (the police by the car's number; stooped, all of them, as the townsperson would be)
                let (hs, size) = self.look_surf(match c.kind {
                    CarKind::Swat => Look::Armed(c.id),
                    k if k.is_cop() => Look::Bobby(c.id),
                    _ => look,
                });
                Some(build_human(scene, &hs, size).with_hunch(look.hunch()))
            } else {
                None
            };
            if let Some(old) = std::mem::replace(&mut self.cars.get_mut(&c.id).unwrap().driver, d) {
                scene.remove(old.root);
            }
        }
    }

    /// Drops the figures of the cars and traps that are gone (`seen`: those still there).
    fn drop_gone(&mut self, scene: &mut Scene, seen: &HashSet<u32>) {
        let gone: Vec<u32> = self.cars.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.cars.remove(&k) {
                scene.remove(g.root);
                if let Some(d) = g.driver {
                    scene.remove(d.root);
                }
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
    }
}

/// The doors that somebody is using, the player's and a passenger's: the car, which door
/// (0 nearside, 1 the driver's) and how far open.
fn doors_in_use(sim: &Sim, board: &Option<BoardView>, rider: &Option<crate::jobs::RiderView>) -> Vec<(u32, usize, f32)> {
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
    // (STORY HOOK: a cut scene's bus at a stop)
    for c in sim.posing().vehicles.iter().filter(|c| c.door > 0.0) {
        open.push((c.id, 0, c.door));
    }
    open
}

/// The wheels roll with the ground covered; the front pair steer (`show`: the showroom's door
/// and steering, for a car nobody is in).
pub(super) fn roll_wheels(scene: &mut Scene, g: &mut CarGfx, c: &Car, show: Option<(f32, f32)>, dt: f32) {
    let lock = show.map_or(c.steer, |s| s.1).clamp(-1.0, 1.0) * 0.52;
    g.steer += (lock - g.steer) * (dt * 9.0).min(1.0);
    if (g.steer - g.posed.1).abs() > 2e-3 || (c.odo - g.posed.0).abs() > 1e-4 {
        g.posed = (c.odo, g.steer);
        // (the model's wheels turn forward with a negative angle about their axle)
        let turn = |r: f32| rot_z(-(c.odo / r).rem_euclid(2.0 * PI));
        let roll = turn(g.wheel_r);
        for (k, (h, front)) in g.wheels.iter().enumerate() {
            let roll = g.radii.get(k).map_or(roll, |r| turn(*r));
            let lock = if farmgfx::steers_behind(c.kind) { -g.steer } else { g.steer };
            scene.node(*h).set_rotation(if *front { rot_y(lock) * roll } else { roll });
        }
    }
}

/// The two front doors, as far open as whoever is using them (`open`) or the showroom has them.
fn swing_doors(scene: &mut Scene, g: &mut CarGfx, c: &Car, show: Option<(f32, f32)>, open: &[(u32, usize, f32)]) {
    for k in 0..2 {
        let Some(h) = g.doors[k] else { continue };
        let want = open.iter().find(|o| o.0 == c.id && o.1 == k).map(|o| o.2).or(show.map(|s| if k == 1 { s.0 } else { s.0 * 0.55 })).unwrap_or(0.0);
        if (want - g.door[k]).abs() > 1e-3 {
            g.door[k] = want;
            // the driver's door opens with a positive turn about the hinge, the nearside one negative
            scene.node(h).set_rotation(rot_y(if k == 1 { g.door_open } else { -g.door_open } * want));
            if let (0, Some(l)) = (k, g.leaf) {
                scene.node(l).set_rotation(rot_y(g.door_open * want));
            }
        }
    }
}

/// What the cars' lights go by this frame: the police lights' flash, and lamps lit for the dark.
#[derive(Clone, Copy)]
struct Lights<'a> {
    sim: &'a Sim,
    flash: bool,
    lamps_on: bool,
}

impl Lights<'_> {
    /// One car's lights: the police kinds' roof lights flashing, and the head and tail lamps
    /// with their beams (`beams`: where the lamps are, if the model says) when it is near.
    fn pose(self, scene: &mut Scene, g: &CarGfx, c: &Car, frame: (V3, UnitQuaternion<f32>), near: f32, beams: Option<(V3, V3)>) {
        let Lights { sim, flash, lamps_on } = self;
        if !g.lights.is_empty() {
            let on = c.driver == Driver::Ai || (c.driver == Driver::Player && sim.heat.level > 0) || c.blues;
            for (k, h) in g.lights.iter().enumerate() {
                let lit = on && (flash == (k % 2 == 0));
                if scene.get(*h).is_some_and(|n| n.visible != lit) {
                    scene.node(*h).set_visibility(lit);
                }
            }
        }
        if !g.lights.is_empty() && (c.driver == Driver::Ai || (c.driver == Driver::Player && sim.heat.level > 0) || c.blues) {
            roof_light(scene, frame, g.roof, flash);
        }
        if let Some(h) = g.lamps {
            let lit = lamps_on && c.driver != Driver::None;
            if scene.get(h).is_some_and(|n| n.visible != lit) {
                scene.node(h).set_visibility(lit);
            }
            if let (true, Some((head, tail))) = (lit && near < LIGHT_VIEW, beams) {
                beam_lights(scene, frame, head, tail, c.driver == Driver::Player);
            }
        }
    }
}
