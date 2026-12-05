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
