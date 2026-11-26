//! A way round what is solid: from one point to another for something `r` wide, on foot or at
//! the reins, past hedges, fences, walls, racking and benches, through the gaps in them (a
//! field's gate, a doorway). A search over a grid of the ground between them, the grid's cells
//! asked of the world's colliders (`World::blocked`), the result pulled straight where nothing is
//! in the way. The harness's driver asks it (`way`, harness/docs/moves.md) for the stretches of a
//! journey off the road graph and when it is stuck.
use super::Sim;

/// Grid step, metres (fine enough to find a doorway 1.4 m wide for a walker wherever it falls).
const STEP: f32 = 0.5;
/// Room round the two points the search may use, metres.
const ROOM: f32 = 60.0;
/// The most cells it looks at.
const MOST: usize = 400_000;

impl Sim {
    /// The way from `a` to `b` for something `r` wide (as points, `a` first and `b` last), or
    /// None when there is none within `ROOM` m of the straight line or the ground is not built
    /// there. A `b` inside something solid is reached as near as it can be.
    pub fn clear_way(&self, a: (f32, f32), b: (f32, f32), r: f32) -> Option<Vec<(f32, f32)>> {
        let (x0, z0) = (a.0.min(b.0) - ROOM, a.1.min(b.1) - ROOM);
        let (w, h) = (((a.0 - b.0).abs() + 2.0 * ROOM) / STEP, ((a.1 - b.1).abs() + 2.0 * ROOM) / STEP);
        let (w, h) = (w.ceil() as usize + 1, h.ceil() as usize + 1);
        if w * h > MOST || !self.world.cells.contains_key(&crate::grid::cell_of(a.0, a.1)) || !self.world.cells.contains_key(&crate::grid::cell_of(b.0, b.1)) {
            return None;
        }
        let at = |i: usize| (x0 + (i % w) as f32 * STEP, z0 + (i / w) as f32 * STEP);
        let cell = |p: (f32, f32)| ((((p.0 - x0) / STEP).round() as usize).min(w - 1)) + (((p.1 - z0) / STEP).round() as usize).min(h - 1) * w;
        // 0 not asked yet, 1 open, 2 solid
        let mut seen = vec![0u8; w * h];
        // (round where he stands only what he is inside counts: he may be hard up against a wall,
        // but not through it)
        let solid = |x: f32, z: f32| self.world.blocked(x, z, if (x - a.0).hypot(z - a.1) > r + STEP { r } else { 0.12 });
        let open = |i: usize, seen: &mut Vec<u8>| {
            if seen[i] == 0 {
                let (x, z) = at(i);
                seen[i] = if solid(x, z) { 2 } else { 1 };
            }
            seen[i] == 1
        };
        let (s, g) = (cell(a), cell(b));
        let goal = at(g);
        let est = |i: usize| {
            let p = at(i);
            (p.0 - goal.0).hypot(p.1 - goal.1)
        };
        let mut cost = vec![f32::MAX; w * h];
        let mut from = vec![usize::MAX; w * h];
        let mut heap = std::collections::BinaryHeap::new();
        cost[s] = 0.0;
        heap.push((std::cmp::Reverse((est(s) * 64.0) as u32), s));
        // the nearest it got to `b`, for a `b` that cannot be reached
        let mut near = (est(s), s);
        while let Some((_, i)) = heap.pop() {
            if i == g {
                near = (0.0, g);
                break;
            }
            let (ix, iz) = ((i % w) as i64, (i / w) as i64);
            for (dx, dz) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (jx, jz) = (ix + dx, iz + dz);
                if jx < 0 || jz < 0 || jx >= w as i64 || jz >= h as i64 {
                    continue;
                }
                let j = jx as usize + jz as usize * w;
                // (a diagonal step does not cut a corner)
                if !open(j, &mut seen) || (dx != 0 && dz != 0 && (!open(jx as usize + iz as usize * w, &mut seen) || !open(ix as usize + jz as usize * w, &mut seen))) {
                    continue;
                }
                // (nor slips through a wall thinner than the grid: the step is asked along it)
                // (out of the first cell, from where he really stands: its middle may be in a wall)
                let (p, q) = (if i == s { a } else { at(i) }, at(j));
                if [0.2f32, 0.4, 0.6, 0.8].iter().any(|t| solid(p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)) {
                    continue;
                }
                let c = cost[i] + if dx != 0 && dz != 0 { std::f32::consts::SQRT_2 } else { 1.0 } * STEP;
                if c < cost[j] {
                    cost[j] = c;
                    from[j] = i;
                    let e = est(j);
                    if e < near.0 {
                        near = (e, j);
                    }
                    heap.push((std::cmp::Reverse(((c + e) * 64.0) as u32), j));
                }
            }
        }
        // back from the end (`b`, or as near as it got), then pulled straight
        let mut cells = vec![near.1];
        while let Some(&k) = cells.last() {
            if from[k] == usize::MAX {
                break;
            }
            cells.push(from[k]);
        }
        // (nowhere near it: no way)
        if cells.last() != Some(&s) || (near.1 != g && near.0 > 3.0) {
            return None;
        }
        cells.reverse();
        let mut pts: Vec<(f32, f32)> = cells.iter().map(|&i| at(i)).collect();
        pts[0] = a;
        if near.1 == g {
            *pts.last_mut().unwrap() = b;
        }
        let clear = |p: (f32, f32), q: (f32, f32)| {
            let n = ((q.0 - p.0).hypot(q.1 - p.1) / (STEP * 0.4)).ceil().max(1.0) as usize;
            (1..n).all(|k| {
                let t = k as f32 / n as f32;
                !solid(p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)
            })
        };
        let mut out = vec![pts[0]];
        let mut k = 0;
        while k + 1 < pts.len() {
            let mut m = k + 1;
            while m + 1 < pts.len() && clear(pts[k], pts[m + 1]) {
                m += 1;
            }
            out.push(pts[m]);
            k = m;
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Collider;

    /// A wall across the way with a gateway in it: the way goes through the gateway, from the
    /// open or from hard against the wall, and a way with nothing in it is a straight line.
    #[test]
    fn the_way_goes_through_the_gateway_in_the_wall() {
        let mut s = Sim::new(7);
        let (x, z) = (-120.0, 9.5);
        s.world.ensure(x, z, 10_000);
        let straight = s.clear_way((x, z), (x + 0.5, z + 0.5), 0.4).expect("a way");
        assert_eq!(straight.len(), 2, "{straight:?}");
        // a wall 30 m long and 0.2 m thick (thinner than the grid), 6 m north of him, with a 4 m
        // gateway 9 m to the east
        let cell = s.world.cells.get_mut(&crate::grid::cell_of(x, z)).unwrap();
        let hz = z - 6.0;
        let top = crate::world::ground_y(x, z) + 2.5;
        cell.colliders.push(Collider { min_x: x - 15.0, max_x: x + 7.0, min_z: hz - 0.1, max_z: hz + 0.1, h: top, los: true });
        cell.colliders.push(Collider { min_x: x + 11.0, max_x: x + 15.0, min_z: hz - 0.1, max_z: hz + 0.1, h: top, los: true });
        let to = (x, z - 12.0);
        // from out in the open, and from hard up against the wall (as a walker stopped by it is)
        for from in [(x, z), (x, hz + 0.35)] {
        let way = s.clear_way(from, to, 0.8).expect("a way through the gate");
        assert_eq!(*way.last().unwrap(), to);
        let gate = way.iter().any(|p| p.0 > x + 7.0 && p.0 < x + 11.0 && (p.1 - hz).abs() < 3.0) || way.windows(2).any(|w| {
            // a leg that crosses the hedge's line in the gate
            let (p, q) = (w[0], w[1]);
            (p.1 - hz) * (q.1 - hz) < 0.0 && {
                let t = (hz - p.1) / (q.1 - p.1);
                let cx = p.0 + (q.0 - p.0) * t;
                cx > x + 7.0 && cx < x + 11.0
            }
        });
        assert!(gate, "not through the gate: {way:?}");
        for w in way.windows(2) {
            for k in 0..=20 {
                let t = k as f32 / 20.0;
                let (px, pz) = (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t);
                assert!(!s.world.blocked(px, pz, 0.1), "through the wall at ({px:.1}, {pz:.1}): {way:?}");
            }
        }
        }
    }

    /// Beat 10: out of the warehouse's store room by its door (1.4 m wide) and across the
    /// floor, from wherever in the room he stands, the corner by the door included
    /// (harness/tasks/playthrough/town.md P31: he walked into the wall beside it).
    #[test]
    fn out_of_the_store_room_by_its_door() {
        let (ox, oz, _) = crate::docks::origin().expect("the docks");
        let mut s = Sim::new(7);
        s.world.ensure(ox, oz, 10_000);
        let (x0, z0, x1, z1) = crate::docks::store_door();
        let (dx, dz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
        // the room is east of its door, the floor west
        let to = (dx - 9.5, dz + 7.9);
        for from in [(dx + 0.6, dz + 3.4), (dx + 2.8, dz - 0.4), (dx + 3.0, dz - 1.1), (dx + 6.0, dz + 2.0)] {
            let way = s.clear_way(from, to, 0.45).unwrap_or_else(|| panic!("no way out from {from:?}"));
            assert_eq!(*way.last().unwrap(), to);
            let through = way.windows(2).any(|w| {
                let (p, q) = (w[0], w[1]);
                (p.0 - dx) * (q.0 - dx) <= 0.0 && {
                    let t = (dx - p.0) / (q.0 - p.0);
                    let cz = p.1 + (q.1 - p.1) * t;
                    cz > z0.min(z1) && cz < z0.max(z1)
                }
            });
            assert!(through, "from {from:?} not out by the door at ({dx:.1}, {dz:.1}): {way:?}");
        }
    }
}
