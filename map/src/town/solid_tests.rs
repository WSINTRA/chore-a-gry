//! What is drawn solid is solid where he walks: no solid thing a builder makes is dropped by
//! every tile (`graph::keep_own`), each against a list of what is known and not yet mended
//! beside this file, which may only shrink.
//!
//! Each list is a line a thing, in order, so that branches that mend different places merge.
//! Re-bless one (when a line goes, or comes and that is meant) with `SOLID_BLESS=1` and the
//! test's name; say in the commit message what moved and why.
use crate::grid::{cell_of, road_x, road_z, CELL};
use crate::town::gen_cell;
use crate::town::graph::tests::town_tiles;
use crate::town::layers::rec::{record, Buf, Record};
use crate::town::layers::Layer;
use crate::world::{Cell, Collider, Obb};
use std::collections::{BTreeMap, BTreeSet};

/// Builds the tiles on all the machine's threads, each with its recording (`layers::rec`).
fn build_recorded(tiles: &[(i32, i32)]) -> Vec<((i32, i32), Cell, Record)> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = tiles.len().div_ceil(threads).max(1);
    std::thread::scope(|s| {
        let hs: Vec<_> = tiles
            .chunks(chunk)
            .map(|ch| {
                s.spawn(move || {
                    ch.iter()
                        .map(|&(i, j)| {
                            let ((c, _), rec) = record(|| gen_cell(i, j));
                            ((i, j), c, rec)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

/// The layer the tile's own builder was drawing in when it made the `k`th of a buffer.
fn layer_of(rec: &Record, b: &Buf, k: usize) -> Layer {
    let mut l = Layer::Ground;
    for m in rec.marks.iter().filter(|m| !m.reach) {
        if m.lens.get(b).map_or(0, |n| n.0) <= k {
            l = m.layer;
        } else {
            break;
        }
    }
    l
}

fn same_collider(a: &Collider, b: &Collider) -> bool {
    (a.min_x - b.min_x).abs() < 1e-3 && (a.max_x - b.max_x).abs() < 1e-3 && (a.min_z - b.min_z).abs() < 1e-3 && (a.max_z - b.max_z).abs() < 1e-3 && (a.h - b.h).abs() < 1e-3
}

fn same_obb(a: &Obb, b: &Obb) -> bool {
    (a.cx - b.cx).abs() < 1e-3 && (a.cz - b.cz).abs() < 1e-3 && (a.hx - b.hx).abs() < 1e-3 && (a.hz - b.hz).abs() < 1e-3 && (a.h - b.h).abs() < 1e-3
}

/// Compares what was found with the list in `file` (beside this one): a line that is new fails,
/// and so does a line of the list no longer found (take it off: the list only shrinks). With
/// `SOLID_BLESS` set, writes the list as found instead.
pub(crate) fn check_list(file: &str, found: &BTreeSet<String>, what: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/town").join(file);
    let known: BTreeSet<String> = std::fs::read_to_string(&path).unwrap_or_default().lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(str::to_string).collect();
    if std::env::var("SOLID_BLESS").is_ok() {
        let head = format!("# {what}\n# one line a thing, made by the test (SOLID_BLESS=1); only ever shrinks\n");
        std::fs::write(&path, head + &found.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();
        println!("{}: {} lines written", path.display(), found.len());
        return;
    }
    let new: Vec<&String> = found.difference(&known).collect();
    let gone: Vec<&String> = known.difference(found).collect();
    println!("{what}: {} found, {} known", found.len(), known.len());
    for l in found {
        println!("  {l}");
    }
    assert!(
        new.is_empty() && gone.is_empty(),
        "{what}, against map/src/town/{file}:\nnew (mend them):\n  {}\nno longer found (take them off the list):\n  {}\n(re-bless, when meant: SOLID_BLESS=1)",
        new.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n  "),
        gone.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n  ")
    );
}

/// Every solid box a tile's builder makes whose middle is over its edge is kept by the tile its
/// middle is in (`keep_own`), which must build it again for that (a place's `reach`, a plot's,
/// the bridges round it): over the tiles of the town and of every named place. A box that no
/// tile keeps is drawn and walked through: the camp at Raven Gill, 4 m inside its tile's west
/// edge, lost its wagons, its log seats, its rail and its wood pile so. Each line: the layer, the
/// tile that built it, where its middle is. The known ones are `solid_edge.txt`.
#[test]
fn no_solid_thing_is_dropped_at_a_tiles_edge() {
    let tiles = town_tiles();
    let built = build_recorded(&tiles);
    // what each tile built over its edge, by the tile it belongs to
    let mut over: Vec<((i32, i32), Layer, (i32, i32), Result<Collider, Obb>)> = vec![];
    for (t, _, rec) in &built {
        let (x0, z0) = (road_x(t.0), road_z(t.1));
        let inside = |x: f32, z: f32| x >= x0 && x < x0 + CELL && z >= z0 && z < z0 + CELL;
        let Some((cs, os)) = &rec.raw[0] else { continue };
        for (k, c) in cs.iter().enumerate() {
            let (x, z) = ((c.min_x + c.max_x) * 0.5, (c.min_z + c.max_z) * 0.5);
            if !inside(x, z) {
                over.push((*t, layer_of(rec, &Buf::Colliders, k), cell_of(x, z), Ok(*c)));
            }
        }
        for (k, o) in os.iter().enumerate() {
            if !inside(o.cx, o.cz) {
                over.push((*t, layer_of(rec, &Buf::Obbs, k), cell_of(o.cx, o.cz), Err(*o)));
            }
        }
    }
    // the tiles they belong to, built (those not built already)
    let have: BTreeSet<(i32, i32)> = tiles.iter().copied().collect();
    let more: Vec<(i32, i32)> = over.iter().map(|o| o.2).filter(|t| !have.contains(t)).collect::<BTreeSet<_>>().into_iter().collect();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let extra: Vec<((i32, i32), Cell)> = std::thread::scope(|s| {
        let hs: Vec<_> = more.chunks(more.len().div_ceil(threads).max(1)).map(|ch| s.spawn(move || ch.iter().map(|&(i, j)| ((i, j), gen_cell(i, j).0)).collect::<Vec<_>>())).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let cells: BTreeMap<(i32, i32), &Cell> = built.iter().map(|(t, c, _)| (*t, c)).chain(extra.iter().map(|(t, c)| (*t, c))).collect();
    let mut found = BTreeSet::new();
    for (t, l, owner, thing) in &over {
        let c = cells[owner];
        let (kept, x, z) = match thing {
            Ok(k) => (c.colliders.iter().any(|o| same_collider(o, k)), (k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5),
            Err(k) => (c.obbs.iter().any(|o| same_obb(o, k)), k.cx, k.cz),
        };
        if !kept {
            found.insert(format!("{} built by {},{}: {} at {x:.1},{z:.1}", l.name(), t.0, t.1, if thing.is_ok() { "box" } else { "turned box" }));
        }
    }
    check_list("solid_edge.txt", &found, "solid things no tile keeps");
}

/// The grid the footprint audit lays over a tile, metres.
const G: f32 = 0.25;
/// What stands up from the ground at least this high must block a walker...
const TALL: f32 = 0.45;
/// ... if it is at least this wide both ways.
const ACROSS: f32 = 0.25;
/// ... by standing in it or within this of it.
const NEAR: f32 = 0.2;

/// The geometries the audit looks at: what stands drawn in the palette or a texture, near or
/// far, not glass, water, light or plants (`Parts::trees`, `veg`: trees stand in their own
/// trunks' boxes, crops are walked through).
fn audited(b: &Buf) -> bool {
    matches!(b, Buf::Solid | Buf::Gloss | Buf::Near | Buf::Tex(_))
}

/// The layers it looks at: not the ground and the roads' surfaces, which are walked on.
fn audited_layer(l: Layer) -> bool {
    !matches!(l, Layer::Ground | Layer::Carriageway | Layer::Pavements)
}

/// A thing drawn standing that nothing solid stands in: its layer, middle, width, depth, height.
type Unblocked = (Layer, f32, f32, f32, f32, f32);

/// Everything a tile draws standing up from the ground (`TALL` and more, from within 0.3 m of
/// it, `ACROSS` and more both ways), by layer, that nothing solid stands in. What is drawn inside
/// a walk-through stretch (`layers::through`) is left out.
fn unblocked(t: (i32, i32), parts: &crate::meshgen::Parts, rec: &Record, world: &crate::world::World) -> Vec<Unblocked> {
    use crate::town::layers::rec::{geos, Lens};
    use crate::world::ground_y;
    let (x0, z0) = (road_x(t.0), road_z(t.1));
    let n = (CELL / G) as usize;
    let marks: Vec<_> = rec.marks.iter().filter(|m| !m.reach).collect();
    let len_at = |l: &Lens, b: &Buf| l.get(b).map_or(0, |x| x.1);
    // the points drawn, by layer: (x, z, y)
    let mut by_layer: BTreeMap<Layer, Vec<(f32, f32, f32)>> = BTreeMap::new();
    for (b, g) in geos(parts).iter().filter(|(b, _)| audited(b)) {
        let through: Vec<(usize, usize)> = rec.through.iter().map(|(s, e)| (len_at(s, b), e.as_ref().map_or(g.t.len(), |e| len_at(e, b)))).collect();
        for (k, m) in marks.iter().enumerate() {
            if !audited_layer(m.layer) {
                continue;
            }
            let t0 = len_at(&m.lens, b);
            let t1 = marks.get(k + 1).map_or(g.t.len(), |n| len_at(&n.lens, b));
            let pts = by_layer.entry(m.layer).or_default();
            for ti in t0..t1 {
                if through.iter().any(|&(s, e)| ti >= s && ti < e) {
                    continue;
                }
                let [a, b2, c] = g.t[ti].0.map(|i| g.v[i as usize].position);
                let e = (a - b2).norm().max((b2 - c).norm()).max((c - a).norm());
                let s = ((e / G).ceil() as usize).clamp(1, 12);
                for i in 0..=s {
                    for j in 0..=(s - i) {
                        let p = a + (b2 - a) * (i as f32 / s as f32) + (c - a) * (j as f32 / s as f32);
                        if p.x >= x0 && p.z >= z0 && p.x < x0 + CELL && p.z < z0 + CELL {
                            pts.push((p.x, p.z, p.y));
                        }
                    }
                }
            }
        }
    }
    // (the ground under each square, asked once)
    let mut ground = vec![f32::NAN; n * n];
    let mut out = vec![];
    for (layer, pts) in by_layer {
        // each square's lowest and highest drawn point over the ground, and where in it
        let mut lo = vec![f32::MAX; n * n];
        let mut hi = vec![f32::MIN; n * n];
        let mut ext = vec![(f32::MAX, f32::MAX, f32::MIN, f32::MIN); n * n];
        for &(x, z, y) in &pts {
            let i = (((x - x0) / G) as usize).min(n - 1) + (((z - z0) / G) as usize).min(n - 1) * n;
            if ground[i].is_nan() {
                ground[i] = ground_y(x0 + ((i % n) as f32 + 0.5) * G, z0 + ((i / n) as f32 + 0.5) * G);
            }
            let h = y - ground[i];
            lo[i] = lo[i].min(h);
            hi[i] = hi[i].max(h);
            let e = &mut ext[i];
            *e = (e.0.min(x), e.1.min(z), e.2.max(x), e.3.max(z));
        }
        let standing: Vec<bool> = (0..n * n).map(|i| lo[i] < 0.3 && hi[i] > TALL).collect();
        let mut seen = vec![false; n * n];
        for s in 0..n * n {
            if !standing[s] || seen[s] {
                continue;
            }
            // the squares joined to this one
            let mut cl = vec![s];
            seen[s] = true;
            let mut k = 0;
            while k < cl.len() {
                let (ix, iz) = ((cl[k] % n) as i64, (cl[k] / n) as i64);
                for (dx, dz) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let (jx, jz) = (ix + dx, iz + dz);
                    if jx >= 0 && jz >= 0 && jx < n as i64 && jz < n as i64 {
                        let j = jx as usize + jz as usize * n;
                        if standing[j] && !seen[j] {
                            seen[j] = true;
                            cl.push(j);
                        }
                    }
                }
                k += 1;
            }
            let (ax, az, bx, bz) = cl.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |a, &i| (a.0.min(ext[i].0), a.1.min(ext[i].1), a.2.max(ext[i].2), a.3.max(ext[i].3)));
            if bx - ax < ACROSS || bz - az < ACROSS {
                continue;
            }
            // (a thing drawn against something solid, a door or a drainpipe on a wall, is not
            // walked into either)
            if !cl.iter().any(|&i| world.blocked(x0 + ((i % n) as f32 + 0.5) * G, z0 + ((i / n) as f32 + 0.5) * G, NEAR)) {
                let h = cl.iter().map(|&i| hi[i]).fold(0.0f32, f32::max);
                out.push((layer, (ax + bx) * 0.5, (az + bz) * 0.5, bx - ax, bz - az, h));
            }
        }
    }
    out
}

/// Whatever a tile draws standing up from the ground, `TALL` (0.45 m) and more and `ACROSS`
/// (0.25 m) and more both ways, blocks a walker somewhere in its footprint or within `NEAR`
/// (0.2 m) of it (a box of the tile's or a neighbour's), unless it is drawn as walked through (`layers::through`: washing on its
/// line): over the tiles of the town and of every named place. Each line: the layer, the tile,
/// the middle of what was drawn to the metre, its size and height. The known ones are
/// `solid_drawn.txt`; the camp at Raven Gill has none.
#[test]
fn whatever_stands_drawn_is_solid() {
    let tiles = town_tiles();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = tiles.len().div_ceil(threads).max(1);
    let built: Vec<((i32, i32), Cell, crate::meshgen::Parts, Record)> = std::thread::scope(|s| {
        let hs: Vec<_> = tiles
            .chunks(chunk)
            .map(|ch| {
                s.spawn(move || {
                    ch.iter()
                        .map(|&(i, j)| {
                            let ((c, p), rec) = record(|| gen_cell(i, j));
                            ((i, j), c, p, rec)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    // the world of all of them, for what the next tile keeps
    let mut world = crate::world::World::default();
    let mut built: Vec<((i32, i32), crate::meshgen::Parts, Record)> = built
        .into_iter()
        .map(|(t, c, p, rec)| {
            world.cells.insert(t, c);
            (t, p, rec)
        })
        .collect();
    built.sort_by_key(|b| b.0);
    let world = &world;
    let found: BTreeSet<String> = std::thread::scope(|s| {
        let hs: Vec<_> = built
            .chunks(chunk)
            .map(|ch| {
                s.spawn(move || {
                    let mut v = vec![];
                    for (t, p, rec) in ch {
                        for (l, x, z, w, d, h) in unblocked(*t, p, rec, world) {
                            v.push(format!("{} {},{}: {x:.0},{z:.0} {w:.1} x {d:.1}, {h:.1} high", l.name(), t.0, t.1));
                        }
                    }
                    v
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let camp: Vec<&String> = found.iter().filter(|l| l.starts_with("site hide ")).collect();
    assert!(camp.is_empty(), "drawn and walked through at the camp: {camp:?}");
    check_list("solid_drawn.txt", &found, "drawn standing and walked through");
}
