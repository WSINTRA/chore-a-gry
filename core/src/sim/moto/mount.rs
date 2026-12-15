//! Getting on and off a scrambler (`Board::moto`). The way on is chosen by where he stands when
//! he presses F (or the pad's X): from in front he vaults the bars, hands on the number board, a
//! hop, knees tucked over the board and the bars, a half turn in the air and down astride the
//! seat; from either side (from behind: the side he is nearer) a hand on the near grip, the near
//! foot up on its peg, up on it and the far leg swung back over the seat. Off is that swing run
//! backwards, or a quicker hop off while it still rolls at walking pace. Where his hips go and
//! which way he faces is said here (`hips`), for the simulation to move him by and the renderer to
//! pose him on (`render/motos.rs`, `mount_gait`). The bike is held upright off its side stand from
//! the moment he takes hold (over the bars: from when he lands) until he is off (`Car::held_up`),
//! and never moves under him. The controls are his only once he is sat; a hurt, the police or a
//! story cut ends it where it is (whoever ends it sets `Player::board` to nothing).
use super::super::*;

/// How he gets on or off a bike.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// A leg swung over the seat from beside it (on or off).
    Side,
    /// Over the bars from in front (on only).
    Front,
    /// Off in a hurry while it rolls at walking pace.
    Hop,
}

/// Where he stands to swing a leg over, as (metres out to his side, metres ahead of the bike's
/// middle): beside the back of the tank, just behind the peg, turned in towards it.
pub(crate) const SIDE_SPOT: (f32, f32) = (0.52, -0.22);
/// Where the run-up to the bars ends: in front of the front wheel.
pub(crate) const FRONT_SPOT: f32 = 1.7;
/// Faster than this (m/s) he hops off rather than climbing off; faster than 4 he throws himself
/// off as from any vehicle.
pub(crate) const HOP_FROM: f32 = 1.2;

impl Way {
    /// The hand to the bike (bars, board), then the rest of it; off, the leg over and then
    /// stepping clear. Seconds.
    pub(crate) fn reach_t(self) -> f32 {
        match self {
            Way::Front => 0.2,
            _ => 0.18,
        }
    }
    pub(crate) fn in_t(self) -> f32 {
        match self {
            Way::Front => 0.75,
            _ => 0.62,
        }
    }
    pub(crate) fn out_t(self) -> f32 {
        match self {
            Way::Hop => 0.36,
            _ => 0.55,
        }
    }
    pub(crate) fn clear_t(self) -> f32 {
        match self {
            Way::Hop => 0.12,
            _ => 0.15,
        }
    }
    /// The harness's name for it (`moto_mount`).
    pub fn key(self, leaving: bool, side: f32) -> &'static str {
        match (self, leaving, side > 0.0) {
            (Way::Front, ..) => "front",
            (Way::Hop, _, false) => "hop-left",
            (Way::Hop, _, true) => "hop-right",
            (_, false, false) => "left",
            (_, false, true) => "right",
            (_, true, false) => "off-left",
            (_, true, true) => "off-right",
        }
    }
}

/// A smooth curve through keys (time, values): Catmull-Rom tangents, flat at the ends; held at
/// the first and last keys outside them.
pub(crate) fn track<const N: usize>(u: f32, keys: &[(f32, [f32; N])]) -> [f32; N] {
    let n = keys.len();
    if u <= keys[0].0 {
        return keys[0].1;
    }
    if u >= keys[n - 1].0 {
        return keys[n - 1].1;
    }
    let i = keys.iter().rposition(|k| k.0 <= u).unwrap_or(0).min(n - 2);
    let ((t0, p0), (t1, p1)) = (keys[i], keys[i + 1]);
    let h = t1 - t0;
    let s = (u - t0) / h;
    let tan = |j: usize, c: usize| if j == 0 || j == n - 1 { 0.0 } else { (keys[j + 1].1[c] - keys[j - 1].1[c]) / (keys[j + 1].0 - keys[j - 1].0) };
    let (s2, s3) = (s * s, s * s * s);
    let mut out = [0.0; N];
    for c in 0..N {
        out[c] = (2.0 * s3 - 3.0 * s2 + 1.0) * p0[c] + (s3 - 2.0 * s2 + s) * h * tan(i, c) + (-2.0 * s3 + 3.0 * s2) * p1[c] + (s3 - s2) * h * tan(i + 1, c);
    }
    out
}

/// Getting on from its left side (x to the bike's left, the height of his hips, ahead; then the
/// way he faces, to the left of its heading): stood behind the peg turned in to it, a dip as his
/// hand takes the grip and his foot goes up to the peg, up on it, over, and down onto the seat.
/// The last key is the seat; the one before it (a little below it: he lands into the seat)
/// says where he lands relative to it.
const SIDE_KEYS: [(f32, [f32; 4]); 7] = [
    (0.00, [SIDE_SPOT.0, 0.82, SIDE_SPOT.1, -0.35]),
    (0.12, [0.53, 0.79, -0.22, -0.35]),
    (0.28, [0.45, 0.86, -0.18, -0.30]),
    (0.48, [0.32, 1.10, -0.14, -0.15]),
    (0.64, [0.14, 1.17, -0.17, -0.05]),
    (0.80, [0.02, -0.035, 0.0, 0.0]),
    (1.00, [0.0, 0.0, 0.0, 0.0]),
];

/// Over the bars from in front (facing back down the bike; the half turn is `FRONT_SPIN`): the
/// run-up's last step, crouched with his hands on the number board, the hop, over the board and
/// the bars, down onto the seat.
const FRONT_KEYS: [(f32, [f32; 3]); 9] = [
    (0.00, [0.0, 0.82, FRONT_SPOT]),
    (0.10, [0.0, 0.80, 1.45]),
    (0.21, [0.0, 0.70, 1.27]),
    (0.30, [0.0, 0.95, 1.08]),
    (0.45, [0.0, 1.42, 0.62]),
    (0.56, [0.0, 1.52, 0.32]),
    (0.70, [0.0, 1.32, 0.0]),
    (0.82, [0.0, -0.045, 0.01]),
    (1.00, [0.0, 0.0, 0.0]),
];
/// When the half turn over the bars starts and is done.
pub(crate) const FRONT_SPIN: (f32, f32) = (0.5, 0.84);

/// Where his hips are, in the bike's frame (x to its left, height, ahead: the hip point of
/// `seat` is where he sits), and which way he faces (radians to the left of its heading), `u` of
/// the way through getting on, or (`leaving`) off. `side`: as `Board::side` (1 its right, -1 its
/// left; over the bars, which way he turns in the air).
pub fn hips(m: Way, leaving: bool, side: f32, seat: [f32; 3], u: f32) -> ([f32; 3], f32) {
    let u = u.clamp(0.0, 1.0);
    match m {
        Way::Front => {
            // (the last two keys are about the seat)
            let mut keys = FRONT_KEYS;
            for k in keys.iter_mut().skip(FRONT_KEYS.len() - 2) {
                for c in 0..3 {
                    k.1[c] += seat[c];
                }
            }
            let spin = smooth01((u - FRONT_SPIN.0) / (FRONT_SPIN.1 - FRONT_SPIN.0));
            (track(u, &keys), PI - side.signum() * PI * spin)
        }
        Way::Side | Way::Hop => {
            let on = if leaving { 1.0 - u } else { u };
            // (the side he stands on, its left +x: the keys are for its left)
            let sl = if side > 0.0 { -1.0 } else { 1.0 };
            let mut keys = SIDE_KEYS;
            for k in keys.iter_mut() {
                k.1[0] *= sl;
                k.1[3] *= sl;
            }
            for k in keys.iter_mut().skip(SIDE_KEYS.len() - 2) {
                for c in 0..3 {
                    k.1[c] += seat[c];
                }
            }
            let k = track(on, &keys);
            ([k[0], k[1], k[2]], k[3])
        }
    }
}

impl Board {
    /// How far through getting on or off a bike, 0..1, past the walk round to it.
    pub(crate) fn mount_u(&self, m: Way) -> f32 {
        if self.leaving {
            (self.t / (m.out_t() + m.clear_t())).clamp(0.0, 1.0)
        } else {
            ((self.t - self.walk_t()) / (m.reach_t() + m.in_t())).clamp(0.0, 1.0)
        }
    }
}

/// The way round to a spot beside a vehicle (in its frame, metres right and ahead) from where he
/// stands, never through it: round the nearer end when he is on the other side of it, out to
/// the line of the spot first when he is in close (`Sim::try_enter`).
pub(crate) fn path_to(from: (f32, f32), to: (f32, f32), side: f32, clear: f32, end: f32, half: f32) -> ([(f32, f32); 4], usize, f32) {
    let (r0, f0) = from;
    let mut path = [from; 4];
    let mut n = 1;
    if r0 * side < clear - 0.1 {
        let e = if f0 >= 0.0 { 1.0 } else { -1.0 };
        if r0 * side < 0.0 {
            if f0.abs() < end - 0.1 {
                // beside it on the wrong side: round the nearer end
                path[n] = (-side * clear, e * end);
                n += 1;
            }
            path[n] = (side * clear, e * end);
        } else if f0.abs() < half {
            // on the right side but in close: out to the line of the spot first, then along it
            path[n] = (side * clear, f0);
        } else {
            // off an end on the right side: out round the corner, then along the side
            path[n] = (side * clear, e * end);
        }
        n += 1;
    }
    path[n] = to;
    n += 1;
    let len = (1..n).map(|k| (path[k].0 - path[k - 1].0).hypot(path[k].1 - path[k - 1].1)).sum();
    (path, n, len)
}

/// The last time he got on or off a bike: which, where it stood then, and how (`Way::key`):
/// the harness's `moto_mount` and `moto_shift`. This file's own note, kept with the world
/// (`sim::Parts`).
#[derive(Default)]
struct Last(Option<(u32, f32, f32, &'static str)>);

/// The last time he got on or off a bike (`Last`), for the harness's snapshot.
pub(crate) fn last_mount(s: &Sim) -> Option<(u32, f32, f32, &'static str)> {
    s.parts.get::<Last>().and_then(|l| l.0)
}

/// F by a bike: over the bars from in front of it, else a leg over from the side he is on
/// (from behind: the nearer side; the other side if a wall is in the way).
pub(crate) fn board_on(s: &mut Sim, i: usize, r0: f32, f0: f32) {
    let id = s.cars[i].id;
    let sp = CarKind::Moto.spec();
    let free = |s: &Sim, r: f32, f: f32| {
        let (mut wx, mut wz) = s.cars[i].local(r, f);
        let (ox, oz) = (wx, wz);
        s.world.collide_circle(&mut wx, &mut wz, 0.3);
        (wx - ox).hypot(wz - oz) < 0.2
    };
    let front = f0 > sp.len / 2.0 + 0.2 && r0.abs() < f0 * 0.75 && free(s, 0.0, FRONT_SPOT);
    let (m, side, path, n, len) = if front {
        let mut path = [(r0, f0); 4];
        path[1] = (0.0, FRONT_SPOT);
        (Way::Front, if r0 >= 0.0 { 1.0 } else { -1.0 }, path, 2, r0.hypot(f0 - FRONT_SPOT))
    } else {
        let mut side = if r0 > 0.0 { 1.0 } else { -1.0 };
        if !free(s, side * SIDE_SPOT.0, SIDE_SPOT.1) {
            side = -side;
        }
        let spot = (side * SIDE_SPOT.0, SIDE_SPOT.1);
        let (path, n, len) = path_to((r0, f0), spot, side, SIDE_SPOT.0 + 0.12, sp.len / 2.0 + 0.55, sp.len / 2.0);
        (Way::Side, side, path, n, len)
    };
    s.player.board = Some(Board { car: id, leaving: false, t: 0.0, total: 0.0, path, n, len, side, how: How::Bike(m), latch: false, spin: 0.0 });
    s.player.kx = 0.0;
    s.player.kz = 0.0;
    let c = &s.cars[i];
    let at = (id, c.x, c.z, m.key(false, side));
    s.parts.own::<Last>().0 = Some(at);
}

/// F on a bike stood or at walking pace: off on its left (the stand's side; the right if a
/// wall is in the way), a leg swung back over the seat, or rolling, a hop off.
pub(crate) fn board_off(s: &mut Sim, i: usize, speed: f32) {
    let id = s.cars[i].id;
    let m = if speed > HOP_FROM { Way::Hop } else { Way::Side };
    let mut side = -1.0;
    for _ in 0..2 {
        let (mut wx, mut wz) = s.cars[i].local(side * (SIDE_SPOT.0 + 0.1), SIDE_SPOT.1);
        let (ox, oz) = (wx, wz);
        s.world.collide_circle(&mut wx, &mut wz, 0.3);
        if (wx - ox).hypot(wz - oz) < 0.2 {
            break;
        }
        side = -side;
    }
    let seat = seat_local(CarKind::Moto);
    let mut path = [(seat.0, seat.1); 4];
    path[1] = (side * SIDE_SPOT.0, SIDE_SPOT.1);
    let len = (path[1].0 - path[0].0).hypot(path[1].1 - path[0].1);
    s.player.board = Some(Board { car: id, leaving: true, t: 0.0, total: 0.0, path, n: 2, len, side, how: How::Bike(m), latch: false, spin: 0.0 });
    let (x, z) = s.cars[i].local(seat.0, seat.1);
    let p = &mut s.player;
    p.x = x;
    p.z = z;
    p.kx = 0.0;
    p.kz = 0.0;
    p.speed = 0.0;
    let c = &s.cars[i];
    let at = (id, c.x, c.z, m.key(true, side));
    s.parts.own::<Last>().0 = Some(at);
    s.fx.push(Fx::Sound { name: "creak", vol: 0.5 });
}

/// One step of getting on or off a bike, past the walk round to it: where he is and which way
/// he faces (`hips`), the bike held up. Returns his place in its frame (right, ahead) and his
/// heading.
pub(crate) fn board_step(s: &mut Sim, i: usize, b: &mut Board, m: Way, dt: f32) -> ((f32, f32), f32) {
    let u = b.mount_u(m);
    let seat = seat_local(CarKind::Moto);
    let (p, h) = hips(m, b.leaving, b.side, [-seat.0, seat.2, seat.1], u);
    let c = &mut s.cars[i];
    // held upright off its stand from when he takes hold (over the bars: as he lands) until
    // he is off and away; it stays where it is under him (`sim/moto.rs`, `ride`)
    let hold = b.leaving || match m {
        Way::Front => u > 0.72,
        _ => true,
    };
    if hold {
        c.held_up = 1.0;
    }
    c.hb = true;
    c.throttle = 0.0;
    if !b.latch && (if b.leaving { u > 0.3 } else { u > 0.1 }) {
        b.latch = true;
        s.fx.push(Fx::Sound { name: "creak", vol: 0.55 });
    }
    let ch = c.h;
    ((-p[0], p[2]), lerp_angle(s.player.heading, ch + h, (30.0 * dt).min(1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// A quiet world with a bike stood on its stand on The Front (heading south) and the player
    /// `(r, f)` from it (metres to its right, ahead).
    fn bike_and_him(r: f32, f: f32) -> (Sim, u32) {
        let mut s = Sim::new(3);
        let n = crate::roads::net();
        let h = n.nearest_where(166.0, -400.0, 40.0, |k, e| e.class.traffic() && n.name(k) == "The Front").expect("The Front");
        let fwd = n.edges[h.edge as usize].at(h.s).1[1] > 0.0;
        let (p, _) = n.lane(h.edge, h.s, fwd);
        s.player.x = p[0] + 3.0;
        s.player.z = p[1];
        s.world.ensure(p[0], p[1], 10_000);
        s.absorb_fresh_cells();
        s.cars.clear();
        s.humans.clear();
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        let id = s.spawn_car(CarKind::Moto, p[0], p[1], 0.0, 0);
        // (stood a moment: on its stand)
        for _ in 0..60 {
            s.step(&Input::default(), DT);
        }
        let i = s.car_index(id).expect("the bike");
        let (x, z) = s.cars[i].local(r, f);
        s.player.x = x;
        s.player.z = z;
        s.player.heading = (s.cars[i].x - x).atan2(s.cars[i].z - z);
        (s, id)
    }

    /// Steps with nothing pressed while he gets on or off; returns the seconds it took past the
    /// walk round to it, and the most the bike moved meanwhile.
    fn through(s: &mut Sim, id: u32) -> (f32, f32) {
        let at = |s: &Sim| s.cars.iter().find(|c| c.id == id).map(|c| (c.x, c.z)).expect("the bike");
        let (x0, z0) = at(s);
        let (mut t, mut moved) = (0.0, 0.0f32);
        let mut n = 0;
        while s.player.board.is_some() {
            if s.player.board.as_ref().unwrap().stage().0 != BoardStage::Approach {
                t += DT;
            }
            s.step(&Input::default(), DT);
            let (x, z) = at(s);
            moved = moved.max((x - x0).hypot(z - z0));
            n += 1;
            assert!(n < 300, "stuck getting on or off");
        }
        (t, moved)
    }

    /// From in front he goes over the bars; from either side he swings a leg over from that
    /// side; from behind, from the side he is nearer. Each is over in under a second past the
    /// walk round, ends with him sat on it, the bike upright and where it stood; and off again
    /// on its left, the bike back on its stand where it was.
    #[test]
    fn he_gets_on_by_the_way_he_stands_to_it() {
        for (r, f, want) in [(0.1, 2.6, "front"), (-1.3, 0.1, "left"), (1.3, -0.2, "right"), (0.5, -2.8, "right"), (-0.4, -2.6, "left")] {
            let (mut s, id) = bike_and_him(r, f);
            assert!(s.cars[s.car_index(id).unwrap()].lean > super::super::STAND_LEAN * 0.9, "on its stand first");
            s.step(&Input { use_pressed: true, ..Default::default() }, DT);
            let b = s.player.board.clone().expect("getting on");
            assert_eq!(b.how.bike().map(|m| m.key(false, b.side)), Some(want), "from ({r}, {f})");
            let (t, moved) = through(&mut s, id);
            assert_eq!(s.player.car, Some(s.cars[s.car_index(id).unwrap()].id), "{want}: sat on it");
            assert!(t > 0.6 && t < 1.0, "{want}: took {t:.2} s");
            assert!(moved < 0.02, "{want}: the bike moved {moved:.3} m");
            for _ in 0..10 {
                s.step(&Input::default(), DT);
            }
            assert!(s.cars[s.car_index(id).unwrap()].lean.abs() < 0.03, "{want}: leaned {:.1} deg once he is on", s.cars[s.car_index(id).unwrap()].lean.to_degrees());
            // and off again
            let (x0, z0) = (s.cars[s.car_index(id).unwrap()].x, s.cars[s.car_index(id).unwrap()].z);
            s.step(&Input { use_pressed: true, ..Default::default() }, DT);
            let b = s.player.board.clone().expect("getting off");
            assert_eq!(b.how, How::Bike(Way::Side));
            let (t, moved) = through(&mut s, id);
            assert!(t > 0.5 && t < 0.9, "off: took {t:.2} s");
            assert!(moved < 0.02, "off: the bike moved {moved:.3} m");
            let (r, f) = s.cars[s.car_index(id).unwrap()].to_local(s.player.x, s.player.z);
            assert!(r < -0.3 && f.abs() < 1.0, "off at ({r:.2}, {f:.2})");
            for _ in 0..60 {
                s.step(&Input::default(), DT);
            }
            assert!((s.cars[s.car_index(id).unwrap()].lean - super::super::STAND_LEAN).abs() < 0.02 && (s.cars[s.car_index(id).unwrap()].x - x0).hypot(s.cars[s.car_index(id).unwrap()].z - z0) < 0.02, "back on its stand where it was");
        }
    }

    /// Rolling at walking pace he hops off, quicker; a story cut (or a hurt) in the middle of
    /// getting on leaves him stood clear of the bike, the bike where it was and back on its
    /// stand; F again in mid-air does not stop him.
    #[test]
    fn a_hop_off_and_getting_on_broken_off() {
        let (mut s, id) = bike_and_him(-1.3, 0.0);
        s.step(&Input { use_pressed: true, ..Default::default() }, DT);
        through(&mut s, id);
        let c = s.car_mut(id).unwrap();
        c.vx = c.h.sin() * 2.4;
        c.vz = c.h.cos() * 2.4;
        s.step(&Input { fwd: 0.3, ..Default::default() }, DT);
        s.step(&Input { use_pressed: true, ..Default::default() }, DT);
        assert_eq!(s.player.board.as_ref().and_then(|b| b.how.bike()), Some(Way::Hop));
        let (t, _) = through(&mut s, id);
        assert!(t > 0.35 && t < 0.6, "hop: {t:.2} s");
        assert!(s.player.car.is_none());

        let (mut s, id) = bike_and_him(1.3, 0.0);
        let (x0, z0) = (s.cars[s.car_index(id).unwrap()].x, s.cars[s.car_index(id).unwrap()].z);
        s.step(&Input { use_pressed: true, ..Default::default() }, DT);
        let mut n = 0;
        while s.player.board.as_ref().is_some_and(|b| b.stage().0 != BoardStage::In || b.stage().1 < 0.4) {
            s.step(&Input::default(), DT);
            n += 1;
            assert!(n < 200);
        }
        s.step(&Input { use_pressed: true, ..Default::default() }, DT);
        assert!(s.player.board.is_some(), "F in mid-air does not call it off");
        s.player.board = None;
        for _ in 0..60 {
            s.step(&Input::default(), DT);
        }
        let c = &s.cars[s.car_index(id).unwrap()];
        let (r, f) = c.to_local(s.player.x, s.player.z);
        assert!(s.player.car.is_none() && (r.abs() > 0.4 || f.abs() > 1.2), "stood clear: ({r:.2}, {f:.2})");
        assert!((c.x - x0).hypot(c.z - z0) < 0.02 && (c.lean - super::super::STAND_LEAN).abs() < 0.03, "the bike where it was, on its stand");
    }
}
