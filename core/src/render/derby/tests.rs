//! What the derby's posing makes of a given `Show`: the arena's pieces on The Green, the flag,
//! each banger's marks and dents, the bits that came off. The posing is handed the state
//! directly (`DerbyGfx::pose`), not through the feature, so how the feature hands it over is
//! none of these tests' business.
use super::*;
use crate::derby::arena::{self as ring, HALF, MID};
use crate::derby::tally::on_green;
use crate::derby::{Banger, Bit};
use crate::footing::{self, Asker, Hint};
use crate::meshgen::Vertex;
use crate::world::ground_y;

const DT: f32 = 1.0 / 60.0;

fn is(v: &Vertex, hex: u32) -> bool {
    let c = meshgen::pal_uv(hex);
    (v.tex_coord.x - c.0).abs() < 1e-6 && (v.tex_coord.y - c.1).abs() < 1e-6
}

fn of(g: &Geo, hex: u32) -> Vec<V3> {
    g.v.iter().filter(|v| is(v, hex)).map(|v| v.position).collect()
}

/// How many vertices one `slab` has (a stroke of a number is one).
fn slab_verts() -> usize {
    let mut g = Geo::default();
    slab(&mut g, V3::zeros(), V3::x(), V3::y(), V3::z(), v3(1.0, 1.0, 1.0));
    g.v.len()
}

/// The strokes of a number's figures.
fn strokes(n: u8) -> usize {
    n.to_string().chars().map(|c| STROKES[c.to_digit(10).unwrap() as usize].count_ones() as usize).sum()
}

/// The Green with nobody else about, him on it (as `derby/tests.rs` has it).
fn sim() -> Sim {
    let mut s = Sim::new(7);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s.rig().him.x = -30.0;
    s.rig().him.z = -45.0;
    s.rig().him.y = ground_y(-30.0, -45.0);
    s.step(&Input::default(), DT);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s
}

fn show(vans: Vec<Banger>, bits: Vec<Bit>, flag: Flag) -> Show {
    Show { arena: true, vans, bits, flag: (flag, 0.0), marshal: ring::marshal() }
}

fn banger(id: u32, num: u8, dents: [f32; 3]) -> Banger {
    Banger { id, num, roof: 0xf2d21a, dents, out: false, burnt: false }
}

/// The arena stands on The Green: every piece of it (the tyres, the bales, the rope and its
/// posts and pennants, the PA's pole and horns) is over The Green and on the ground there, none
/// sunk into it nor more than the PA's pole high. The tyres go all the way round, a stack at
/// every `TYRE_GAP` of the oval.
#[test]
fn the_arena_stands_on_the_green() {
    let p = arena();
    let g = &p.solid;
    assert!(!g.v.is_empty());
    for v in &g.v {
        let q = v.position;
        assert!(on_green(q.x, q.z), "a piece of the arena off The Green at {q:?}");
        let y = footing::at(q.x, q.z, Asker::Walker, Hint::NONE).y;
        assert!(q.y > y - 0.15 && q.y < y + 4.0, "a piece of the arena at {:.2} m against the ground at {y:.2}: {q:?}", q.y);
    }
    for (what, hex) in [("tyres", TYRE), ("their holes", TYRE_HOLE), ("bales", STRAW), ("twine", TWINE), ("the rope", ROPE), ("posts", POST)].into_iter().chain(PENNANTS.iter().map(|c| ("a pennant", *c))) {
        assert!(!of(g, hex).is_empty(), "no {what}");
    }
    // a hole on top of each stack: as many stacks as the oval's length holds at TYRE_GAP
    let mut one = Geo::default();
    one.prism(&Matrix4::identity(), TYRE_R * 0.55, TYRE_R * 0.55, 0.004, 12, true);
    let stacks = of(g, TYRE_HOLE).len() / one.v.len();
    let (a, b) = HALF;
    let round = PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt());
    let want = round / TYRE_GAP;
    assert!((stacks as f32 - want).abs() < want * 0.05, "{stacks} stacks of tyres round an oval of {round:.0} m");
    // each on the tyres' line
    for q in of(g, TYRE_HOLE) {
        let n = ring::out(q.x, q.z, 0.0);
        assert!((n - 1.0).abs() < 0.05, "a stack off the line: {q:?} ({n})");
    }
}

/// A banger's marks follow its number: a stroke of black paint for each stroke of each figure
/// on each side, and the same in white on the two faces of the roof board; read the right way
/// from outside on either side (the first figure towards the van's tail on its driver's side,
/// +z, and towards its nose on the other); its roof in its grade's colour.
#[test]
fn a_bangers_marks_follow_its_number() {
    let d = van_dims();
    let per = slab_verts();
    for n in [7u8, 13, 4, 88, 99, 3, 66] {
        let p = marks(d, n, 0xf2d21a, 5, false);
        let black = of(&p.solid, NUMBER);
        assert_eq!(black.len(), 2 * strokes(n) * per, "No. {n}: a stroke a stroke, each side");
        // (the white on the board: above the roof)
        let board = of(&p.solid, ROUNDEL).into_iter().filter(|q| q.y > d.roof + 0.1).count();
        assert_eq!(board, 2 * strokes(n) * per, "No. {n} on the roof board");
        assert!(of(&p.solid, 0xf2d21a).iter().all(|q| (q.y - d.roof).abs() < 0.02), "the roof painted");
        assert!(!of(&p.solid, 0xf2d21a).is_empty());
    }
    // "17": the 1 is two strokes, the 7 three
    let p = marks(d, 17, 0xf2d21a, 5, false);
    let black = of(&p.solid, NUMBER);
    for side in [1.0f32, -1.0] {
        let these: Vec<V3> = black.iter().copied().filter(|q| q.z * side > 0.0).collect();
        assert_eq!(these.len(), 5 * per);
        let mean = |q: &[V3]| q.iter().map(|q| q.x).sum::<f32>() / q.len() as f32;
        let (one, seven) = (mean(&these[..2 * per]), mean(&these[2 * per..]));
        assert!((seven - one) * side > 0.1, "side {side}: the 1 at {one:.2}, the 7 at {seven:.2}");
    }
}

/// A burnt-out shell keeps its marks where they were, every one, but charred: nothing of the
/// white roundels, the roof's paint or the rust is left as it was (the black was black already),
/// and nothing on it is lighter than a dark grey.
#[test]
fn a_wrecks_marks_are_charred() {
    let d = van_dims();
    let (fresh, burnt) = (marks(d, 13, 0xf2d21a, 5, false), marks(d, 13, 0xf2d21a, 5, true));
    assert_eq!(fresh.solid.v.len(), burnt.solid.v.len(), "the same marks");
    for c in [ROUNDEL, RUST, 0xf2d21a] {
        assert!(of(&burnt.solid, c).is_empty(), "{c:06x} charred");
    }
    let light = |c: u32| ((c >> 16) & 0xff).max((c >> 8) & 0xff).max(c & 0xff);
    assert!(light(charred(ROUNDEL)) < 0x60 && light(charred(0xf2d21a)) < 0x60);
    assert!(light(charred(ROUNDEL)) > light(charred(NUMBER)), "the numbers just made out");
}

/// One van on The Green and the renderer's own figure of it, built by a frame of `sync`; its id.
fn a_van(s: &mut Sim, scene: &mut Scene, r: &mut Render, kind: CarKind, x: f32) -> u32 {
    let id = s.bring_car(kind, x, -40.0, 0.0, 0x8b8f87).id();
    r.sync(scene, s, DT);
    assert!(r.cars.contains_key(&id), "the renderer has built it");
    id
}

fn pose(r: &mut Render, scene: &mut Scene, s: &Sim, show: &Show, t: f32) {
    let Render { derby, cars, mats, .. } = r;
    derby.pose(scene, mats, cars, s, show, t);
}

/// Each van of the field gets its marks, hung on its figure's frame; a car that is not a
/// panel van gets none; a van gone from what is drawn has its marks taken off.
#[test]
fn the_marks_hang_on_the_vans_in_the_field() {
    let mut s = sim();
    let mut scene = Scene::new();
    let mut r = Render::new(&mut scene);
    let van = a_van(&mut s, &mut scene, &mut r, CarKind::Van, -34.0);
    let car = a_van(&mut s, &mut scene, &mut r, CarKind::Sedan, -26.0);
    let sh = show(vec![banger(van, 13, [0.0; 3]), banger(car, 22, [0.0; 3])], vec![], Flag::Red);
    pose(&mut r, &mut scene, &s, &sh, 0.0);
    let (frame, h, _) = r.derby.marks[&van];
    assert_eq!(frame, r.cars[&van].frame);
    assert_eq!(scene.get(h).and_then(|n| n.parent), Some(frame), "on the van's frame");
    assert!(!scene.get(h).unwrap().surfs.is_empty());
    assert!(!r.derby.marks.contains_key(&car), "a car is no banger");
    // posed again: the same marks
    pose(&mut r, &mut scene, &s, &sh, 0.1);
    assert_eq!(r.derby.marks[&van].1, h);
    // gone from the show: gone
    pose(&mut r, &mut scene, &s, &show(vec![], vec![], Flag::Red), 0.2);
    assert!(r.derby.marks.is_empty() && scene.get(h).is_none());
}

/// Dents: the figure shortened more for a knocked nose than for a knocked tail, lowered, and
/// narrowed and leant over for its sides; nothing at all under a trace; a front wheel knocked
/// out of true once the nose is well bent (0.55), and a back one for the tail.
#[test]
fn dents_bend_the_van_at_the_end_that_took_them() {
    let mut s = sim();
    let mut scene = Scene::new();
    let mut r = Render::new(&mut scene);
    let id = a_van(&mut s, &mut scene, &mut r, CarKind::Van, -30.0);
    let frame = r.cars[&id].frame;
    let wheels: Vec<H> = r.cars[&id].wheels.iter().map(|w| w.0).collect();
    assert!(wheels.len() >= 3);
    let rest = |scene: &Scene| (scene.get(frame).unwrap().scale, scene.get(frame).unwrap().rot, wheels.iter().map(|w| scene.get(*w).unwrap().rot).collect::<Vec<_>>());
    let (scale0, rot0, wheels0) = rest(&scene);
    // a trace: nothing
    pose(&mut r, &mut scene, &s, &show(vec![banger(id, 4, [0.005, 0.005, 0.005])], vec![], Flag::Green), 0.0);
    assert_eq!(rest(&scene).0, scale0);
    let bent = |dents: [f32; 3], r: &mut Render, scene: &mut Scene| {
        pose(r, scene, &s, &show(vec![banger(id, 4, dents)], vec![], Flag::Green), 0.0);
        let n = scene.get(frame).unwrap();
        (n.scale, n.rot, n.pos.y, wheels.iter().map(|w| scene.get(*w).unwrap().rot).collect::<Vec<_>>())
    };
    let (nose, _, nose_y, nose_wheels) = bent([0.5, 0.0, 0.0], &mut r, &mut scene);
    let (tail, _, tail_y, _) = bent([0.0, 0.5, 0.0], &mut r, &mut scene);
    assert!(nose.x < tail.x && tail.x < 1.0, "shorter for the nose than the tail: {} {}", nose.x, tail.x);
    assert!(nose_y < 0.0 && tail_y < 0.0, "lowered");
    assert!(nose_wheels.iter().zip(&wheels0).all(|(a, b)| a.angle_to(b) < 1e-4), "no wheel out of true at 0.5");
    let (side, side_rot, _, _) = bent([0.0, 0.0, 0.8], &mut r, &mut scene);
    assert!(side.z < 1.0 && side.y < 1.0 && (side.x - 1.0).abs() < 1e-6, "narrowed for its sides: {side:?}");
    assert!(side_rot.angle_to(&rot0) > 0.02, "leant over");
    let (_, _, _, front) = bent([0.6, 0.0, 0.0], &mut r, &mut scene);
    assert!(front[0].angle_to(&wheels0[0]) > 0.2, "a front wheel out of true");
    assert!(front[2].angle_to(&wheels0[2]) < 1e-4);
    let (_, _, _, back) = bent([0.6, 0.6, 0.0], &mut r, &mut scene);
    assert!(back[2].angle_to(&wheels0[2]) > 0.2, "and then a back one");
}

/// The arena is put up when the show has it and taken down when it does not; the flag is up
/// only with the arena and a flag to show, its cloth made again when the flag changes; the red
/// is held still and the others waved, up over the marshal's head.
#[test]
fn the_arena_and_the_flag_come_and_go_with_the_show() {
    let s = sim();
    let mut scene = Scene::new();
    let mats = Mats::new();
    let mut cars = HashMap::new();
    let mut g = DerbyGfx::default();
    let mut sh = show(vec![], vec![], Flag::None);
    g.pose(&mut scene, &mats, &mut cars, &s, &sh, 0.0);
    let arena = g.arena.expect("the arena up");
    assert!(g.flag.is_none(), "no flag");
    assert!(!scene.get(arena).unwrap().surfs.is_empty());
    sh.flag = (Flag::Red, 0.0);
    g.pose(&mut scene, &mats, &mut cars, &s, &sh, 0.0);
    let (stick, red, _) = g.flag.expect("the red flag up");
    let still = scene.get(stick).unwrap().rot;
    sh.flag.1 = 0.4;
    g.pose(&mut scene, &mats, &mut cars, &s, &sh, 0.4);
    assert!(scene.get(stick).unwrap().rot.angle_to(&still) < 1e-5, "the red held still");
    let m = ring::marshal();
    let at = scene.get(stick).unwrap().pos;
    assert!((at.y - m[1] - 1.65).abs() < 1e-4 && (at.x - m[0]).hypot(at.z - m[2]) < 0.4, "over the marshal's head: {at:?} {m:?}");
    sh.flag = (Flag::Green, 0.0);
    g.pose(&mut scene, &mats, &mut cars, &s, &sh, 1.0);
    let (stick2, green, which) = g.flag.unwrap();
    assert_eq!(which, Flag::Green);
    assert!(scene.get(red).is_none() && scene.get(green).is_some(), "a new cloth");
    let a = scene.get(stick2).unwrap().rot;
    g.pose(&mut scene, &mats, &mut cars, &s, &sh, 1.1);
    assert!(scene.get(stick2).unwrap().rot.angle_to(&a) > 0.05, "the green waved");
    // the arena gone: the flag with it
    sh.arena = false;
    g.pose(&mut scene, &mats, &mut cars, &s, &sh, 1.2);
    assert!(g.arena.is_none() && g.flag.is_none());
    assert!(scene.get(arena).is_none() && scene.get(stick2).is_none());
    // and none of it drawn but the bits of nothing
    assert_eq!(scene.len(), 0);
}

/// The cloths: plain red, green and black, and the chequered six by four in black and white.
#[test]
fn the_chequered_flag_is_chequered() {
    for (flag, hex) in [(Flag::Red, 0xc81e1e), (Flag::Green, 0x2f9a3a), (Flag::Black, 0x121212)] {
        let p = cloth(flag);
        assert_eq!(of(&p.solid, hex).len(), p.solid.v.len(), "{flag:?} all one colour");
    }
    let p = cloth(Flag::Chequered);
    let (white, black) = (of(&p.solid, 0xf4f4f0).len(), of(&p.solid, 0x121212).len());
    assert_eq!(white, black, "as many black squares as white");
    assert_eq!(white + black, p.solid.v.len());
    assert_eq!(p.solid.v.len() / (white / 12), 24, "twenty-four squares");
}

/// The bits that came off: a piece drawn for each, falling from where it came off to lie on
/// the ground there; fewer of them, fewer drawn.
#[test]
fn the_bits_fall_where_they_came_off() {
    let s = sim();
    let mut scene = Scene::new();
    let mats = Mats::new();
    let mut cars = HashMap::new();
    let mut g = DerbyGfx::default();
    let y = footing::at(MID.0, MID.1, Asker::Walker, Hint::NONE).y;
    let bit = |kind: BitKind, fall: f32, dx: f32| Bit { at: [MID.0 + dx, y, MID.1], yaw: 0.3, fall, kind, color: 0x2f5d9e };
    let mut sh = show(vec![], vec![bit(BitKind::Bumper, 0.0, 0.0), bit(BitKind::Panel, 1.0, 2.0), bit(BitKind::Hubcap, 0.5, 4.0)], Flag::Green);
    g.pose(&mut scene, &mats, &mut cars, &s, &sh, 0.0);
    assert_eq!(g.bits.len(), 3);
    let at = |g: &DerbyGfx, k: usize| scene.get(g.bits[k]).unwrap().pos;
    assert!((at(&g, 0).y - (y + 0.75)).abs() < 1e-4, "just off: up where it came off");
    assert!((at(&g, 1).y - (y + 0.05)).abs() < 1e-4, "fallen: on the ground");
    assert!(at(&g, 2).y > at(&g, 1).y && at(&g, 2).y < at(&g, 0).y, "on its way");
    for k in 0..3 {
        assert!((at(&g, k).x - sh.bits[k].at[0]).abs() < 1e-4 && (at(&g, k).z - sh.bits[k].at[2]).abs() < 1e-4, "where it came off");
    }
    let gone = g.bits[2];
    sh.bits.truncate(1);
    g.pose(&mut scene, &mats, &mut cars, &s, &sh, 0.1);
    assert_eq!(g.bits.len(), 1);
    assert!(scene.get(gone).is_none());
}
