//! The named places: each place's site and its builder (`build_site`), and the places that stand
//! at a point without a site of their own (`build_spot`).
use super::*;

/// The landmark on a named place's site: the lattice town's builders, on a square of its own.
pub(super) fn build_site(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    g.rng = Rng(hash(n.place_key(k), 91, 6));
    // the site's frame: its front, at local z = -half, looks along `face` (square to the map for
    // the kinds whose builders want that, at any angle for the rest: `PlaceKind::square`)
    let at = At::new(n, k);
    let kind = place_kind(&pl.kind);
    SiteKit::paved(g, pl, kind.unpaved, |g| match kind.build {
        Some(build) => build(g, n, &at),
        None => old_site(g, n, &at),
    });
}

/// The builders not yet in the table of kinds (`places::KINDS`).
fn old_site(g: &mut Gen, n: &Net, at: &At) {
    let (pl, f, rot) = (at.pl, at.f, at.rot);
    let (cx, cz) = (pl.x, pl.z);
    match (pl.kind.as_str(), crate::plan::kind_of(&pl.kind)) {
        ("supermarket", _) => supermarket(g, &f, &pl.name),
        ("power", _) => {
            g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
            super::works::power_station(g, cx, cz, pl.face);
        }
        ("gasworks", _) => {
            g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
            super::works::gas_works(g, cx, cz, pl.face);
        }
        ("warehouse", _) => {
            g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
            g.shed(&F::new(cx - 24.0, cz - 20.0, rot), 4, 26.0, true);
            for (a, b) in [((-30.0, -30.0), (30.0, -30.0)), ((30.0, -30.0), (30.0, 30.0)), ((-30.0, 30.0), (-30.0, -30.0))] {
                g.railing(&F::new(cx, cz, 0), a, b, 2.2, true);
            }
        }
        // the gatehouse forward of the perimeter wall, its arch and gates to the road
        ("prison", _) => super::gatehouse::gatehouse(g, &f),
        ("station", _) => station::station(g, n, pl),
        (_, Some(kind)) => places::build(g, &Landmark { kind, ci: g.ci, cj: g.cj, rot, name: pl.name.clone() }, &f),
        _ => {}
    }
    if pl.kind == "school" {
        // guard railing outside the gate (`places::school` leaves it open at local x -21..-15)
        let (gx, gz) = f.p(-18.0, -31.0);
        super::furniture::school(g, n, [gx, gz]);
    }
}

/// The paving of a named place's site, in its frame (`F::facing` its point and face, the front
/// at local z = -half), before its builder lays anything on it: the convex pieces it is paved
/// in and the kerbs round them. The whole square and its four sides where it is clear of every
/// road; where a street laid out round it still crosses its edge (it could be moved nowhere
/// clear, `layout::resite`), the part of it off every road and its pavement, cut along the back
/// of the pavement (`sitepave`), kerbed only where it meets the land.
pub(crate) fn site_paving(n: &'static Net, pl: &roads::layout::Place) -> (Vec<Vec<(f32, f32)>>, Vec<((f32, f32), (f32, f32))>) {
    let sc = super::sitepave::SiteClip::new(n, pl);
    (sc.paving(), sc.kerbs())
}

/// How far a site's paving may come onto the back of a pavement (`site_paving`).
pub(crate) const SITE_SLACK: f32 = 0.3;

/// Is a named place's site left as the land it is on (and walked at ground level), not paved?
pub(super) fn site_unpaved(kind: &str) -> bool {
    place_kind(kind).unpaved
}

/// Things that stand at a named point without taking a site: the wagon on the green, the mast,
/// the fair, horses, the coursing.
pub(super) fn build_spot(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    g.rng = Rng(hash(n.place_key(k), 92, 6));
    match place_kind(&pl.kind).build {
        Some(build) => build(g, n, &At::new(n, k)),
        None => old_spot(g, n, k),
    }
}

/// The builders not yet in the table of kinds (`places::KINDS`).
fn old_spot(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    let (x, z) = (pl.x, pl.z);
    match pl.kind.as_str() {
        "camp" => {
            g.vardo(x - 20.0, z - 16.0);
            g.horse(HorseSpot { x: x + 19.0, z: z - 20.0, yaw: 4.1, coat: 2, marks: crate::coats::Marks::NONE, scale: 0.94, roam: 0.0, home: false, mare: true });
        }
        "mast" => places::moor_top(g, Kind::Mast, x, z),
        "trig" => places::moor_top(g, Kind::Trig, x, z),
        "enginehouse" => places::moor_top(g, Kind::EngineHouse, x, z),
        "fair" => places::fair(g, x, z),
        "horses" => {
            for k in 0..3 {
                let a = k as f32 * 2.1 + 0.4;
                g.loose_horse(x + a.cos() * 12.0, z + a.sin() * 12.0, 9.0);
            }
        }
        "coursing" => {
            g.c.coursing.push(CourseSpot { x, z: z + 24.0, yaw: PI, len: 54.0, half: 24.0 });
            for (dx, dz) in crate::animals::COURSE_MEN {
                let (mx, mz) = (x + dx, z + 24.0 + dz);
                g.c.colliders.push(Collider { min_x: mx - 0.3, max_x: mx + 0.3, min_z: mz - 0.3, max_z: mz + 0.3, h: ground_y(mx, mz) + 1.8, los: false });
            }
        }
        "green" => {
            if hash(n.place_key(k), 4, 93) % 2 == 0 {
                g.tethered(x + 6.0, z - 4.0);
            }
        }
        // the farmstead round the yard, whose open side looks at the farm's road
        // (`layout::farm_yard`): `town/farm.rs`
        "farm" => super::farm::farm(g, n, k),
        "harbour" => {
            // the cobles drawn up on the quay, keels on the setts, with their pots stacked by
            for k in 0..3 {
                let (cx, cz) = (x - 14.0 + k as f32 * 9.0, z + 4.0 + (k % 2) as f32 * 2.0);
                let (sheer, hull) = [(0x2f6b8a, 0xd8d2c0), (0xb83a2a, 0x2f4f6a), (0x3a7a4a, 0xe0d8c4)][k];
                water::beached(g, cx, cz, 1.2 + k as f32 * 0.15, 0.06, sheer, hull);
                water::pots(g, cx + 3.0, cz - 3.5, 3 + k);
            }
        }
        "hide" => super::camp::camp(g, n, k),
        "phonebox" => phone_kiosk(g, x, z, pl.face),
        "gate" => gateposts(g, n, x, z, pl.face),
        "folly" => places::folly(g, x, z, folly_face(n, x, z)),
        "prison" => {
            // the gate lodge on the road side of its wall
            let f = F::new(x - 44.0, z - 16.0, 2);
            g.boxw(&f, T_PRISON_STONE, 0.0, 0.0, 32.0, 8.0, 0.0, 7.0);
            g.slab(&f, T_FELT, 0.0, 0.0, 32.0, 8.0, 7.0);
            g.cbox(&f, 0x2c3a44, 13.0, -0.1, 19.0, 0.2, 0.0, 4.2);
            g.gcoll(&f, 0.0, 0.0, 32.0, 8.0, 7.0, true);
        }
        _ => {}
    }
}

/// Which way a folly's front (its doorway) looks: down its hill, away from the summit.
pub(in crate::town) fn folly_face(n: &Net, x: f32, z: f32) -> P {
    n.layout.hills.iter().min_by(|a, b| a.polar([x, z]).0.total_cmp(&b.polar([x, z]).0)).map_or([-1.0, 0.0], |h| unit(sub([x, z], h.c)))
}

/// A red telephone kiosk at the back of the pavement, its door to the road (`face`), lit inside
/// after dark.
pub(super) fn phone_kiosk(g: &mut Gen, x: f32, z: f32, face: P) {
    let base = ground_y(x, z) + PAVE_Y;
    let yaw = face[0].atan2(face[1]);
    g.lifted(base, |g| {
        // the model has real glass and a ceiling lamp of its own; the light it throws:
        g.model0(PropModel::PhoneBox, x, z, yaw);
        g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Spill, pos: v3(x, 2.0, z), dir: v3(face[0], -0.4, face[1]), color: 0xfff0d0, power: 0.35 });
        g.c.colliders.push(Collider { min_x: x - 0.48, max_x: x + 0.48, min_z: z - 0.48, max_z: z + 0.48, h: 2.5, los: false });
    });
}

/// Half the distance between the gateposts of a lane: its carriageway and a little.
pub(in crate::town) fn gate_half(n: &Net, x: f32, z: f32) -> f32 {
    n.nearest(x, z, 6.0).map_or(2.0, |h| n.edges[h.edge as usize].class.half() + 0.9)
}

/// The gateposts where a lane leaves the road: two stone pillars either side of it and a few
/// yards of dry-stone wall running off each along the road (the place's point is on the lane,
/// `face` the way on).
pub(super) fn gateposts(g: &mut Gen, n: &Net, x: f32, z: f32, face: P) {
    let half = gate_half(n, x, z);
    let l = left(face);
    let turn = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), -face[1].atan2(face[0])).to_homogeneous();
    for side in [-1.0f32, 1.0] {
        let (px, pz) = (x + l[0] * side * half, z + l[1] * side * half);
        let gy = ground_y(px, pz);
        g.p.col(0x77736a).cuboid_m(&(tr(px, gy + 0.75, pz) * turn), v3(0.5, 1.5, 0.5), (1.0, 1.0, 1.0));
        g.p.col(0x8a857a).cuboid_m(&(tr(px, gy + 1.55, pz) * turn), v3(0.62, 0.12, 0.62), (1.0, 1.0, 1.0));
        g.c.obbs.push(Obb { cx: px, cz: pz, ax: face[0], az: face[1], hx: 0.26, hz: 0.26, h: gy + 1.6, los: false });
        // the wall off it, along the road
        let o = add([px, pz], mul(l, side * 0.3));
        let f = F::free(o[0], o[1], l[0] * side, l[1] * side);
        g.boundary(&f, 5, 0.0, 0.0, 7.0, 0.0, true);
    }
}

/// Cobs tethered on the verges of the country lanes, here and there: where each stands and the
/// way to the lane from it.
pub fn verge_horses() -> &'static Vec<(P, P)> {
    static V: std::sync::OnceLock<Vec<(P, P)>> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let n = roads::net();
        let mut v = vec![];
        for (e, ed) in n.edges.iter().enumerate() {
            let h = hash(n.ekey(e as u32), 7, 65);
            if ed.class != Class::Lane || ed.len < 120.0 || h % 6 != 0 {
                continue;
            }
            let side = if (h >> 8) % 2 == 0 { 1.0 } else { -1.0 };
            let sp = roads::spots::Spot { e: e as u32, s: ed.len * 0.5, side };
            let p = n.out(sp, ed.class.half() + ed.class.verge().max(1.2) + 0.9);
            if n.layout.land(p) != Use2::Country {
                continue;
            }
            v.push((p, unit(sub(n.out(sp, 0.0), p))));
        }
        v
    })
}
