//! The layers a tile is drawn in, for the tile goldens (`graph/tests.rs`): `gen_tile` and the
//! road builders say which layer they are drawing as they go (`mark`), and the tests hash each
//! layer's share of the tile on its own, so that a change to one layer re-blesses only that
//! layer's line. Outside the tests a mark does nothing.
use super::Gen;

/// A layer of a tile. The far stand-in is a layer of its own in the goldens, not drawn here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Layer {
    /// The land and its water (`ground_squares`).
    Ground,
    /// The roads' and junctions' surfaces and their paint, roundabout islands, central reservations.
    Carriageway,
    /// Kerbs, pavements and verges along the roads and round the junctions' corners and heads.
    Pavements,
    /// Lamps, bins, bus stops, belishas, signals, the furniture along an edge, the signs.
    Furniture,
    /// The railway, level crossings, quay walls, bridges, beck bridges and viaducts.
    Structures,
    /// The old seafront along the Front (`gen_beach`).
    Front,
    /// Open spaces (`areas`).
    Areas,
    /// Fields, hedges, woods, flocks, The Quarry, the clocks, cobs on the verges.
    Country,
    /// The houses, shops, flats and sheds of the plots along the roads.
    Plots,
    /// A named place's site or spot, by kind (all of that kind in the tile together).
    Site(&'static str),
}

impl Layer {
    /// Its name in the goldens.
    pub(crate) fn name(self) -> String {
        match self {
            Layer::Ground => "ground".into(),
            Layer::Carriageway => "carriageway".into(),
            Layer::Pavements => "pavements".into(),
            Layer::Furniture => "furniture".into(),
            Layer::Structures => "structures".into(),
            Layer::Front => "front".into(),
            Layer::Areas => "areas".into(),
            Layer::Country => "country".into(),
            Layer::Plots => "plots".into(),
            Layer::Site(k) => format!("site {k}"),
        }
    }
}

/// From here on `g` draws in layer `l`.
#[inline(always)]
pub(super) fn mark(g: &Gen, l: Layer) {
    #[cfg(test)]
    rec::mark(false, g, l);
    #[cfg(not(test))]
    let _ = (g, l);
}

/// From here on the scratch builder of the neighbours' reach (`gen_tile`) draws in layer `l`.
#[inline(always)]
pub(super) fn reach(g: &Gen, l: Layer) {
    #[cfg(test)]
    rec::mark(true, g, l);
    #[cfg(not(test))]
    let _ = (g, l);
}

/// From here `g` draws what is walked through though it stands up from the ground (washing on
/// its line and the line's poles), until `through(g, false)`: the footprint audit
/// (`solid_tests.rs`) leaves it out. Outside the tests it does nothing.
#[inline(always)]
pub(super) fn through(g: &Gen, on: bool) {
    #[cfg(test)]
    rec::through(g, on);
    #[cfg(not(test))]
    let _ = (g, on);
}

/// The solid things as they are before `keep_own` sorts out which are the tile's.
#[inline(always)]
pub(super) fn raw(reach: bool, c: &crate::world::Cell) {
    #[cfg(test)]
    rec::raw(reach, c);
    #[cfg(not(test))]
    let _ = (reach, c);
}

/// Runs `f`, which builds something apart from any tile (`graph::road_top`'s junctions), with
/// no recording: asked for while a tile is being built, it would otherwise mark that tile.
pub(super) fn aside<T>(f: impl FnOnce() -> T) -> T {
    #[cfg(test)]
    {
        let held = rec::take();
        let out = f();
        rec::put(held);
        out
    }
    #[cfg(not(test))]
    f()
}

/// The recording the tests make of a tile being built: where in each buffer each layer begins.
#[cfg(test)]
pub(crate) mod rec {
    use super::Layer;
    use crate::meshgen::{Geo, Parts};
    use crate::world::{Cell, Collider, Obb};
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    /// A buffer a tile is built into.
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) enum Buf {
        Solid,
        Glow,
        Gloss,
        Lamp,
        Near,
        Tree(usize),
        Tex(usize),
        Glass(usize),
        Veg(usize, usize),
        Water(String),
        Lights,
        Sliders,
        Colliders,
        Obbs,
        Props,
        Parked,
        Pickups,
        Horses,
        Sheep,
        Coursing,
    }

    /// How long each buffer is (a geometry's vertices and triangles; a list's items, twice).
    pub(crate) type Lens = BTreeMap<Buf, (usize, usize)>;

    /// Every geometry of a tile's parts, by buffer.
    pub(crate) fn geos(p: &Parts) -> Vec<(Buf, &Geo)> {
        let mut v = vec![(Buf::Solid, &p.solid), (Buf::Glow, &p.glow), (Buf::Gloss, &p.gloss), (Buf::Lamp, &p.lamp), (Buf::Near, &p.near)];
        v.extend(p.trees.iter().enumerate().map(|(k, t)| (Buf::Tree(k), t)));
        v.extend(p.tex.iter().map(|(t, g)| (Buf::Tex(*t), g)));
        v.extend(p.glass.iter().map(|(t, g)| (Buf::Glass(*t), g)));
        for (l, lod) in p.veg.iter().enumerate() {
            v.extend(lod.iter().map(|(t, g)| (Buf::Veg(l, *t), g)));
        }
        v.extend(p.water.iter().map(|(w, g)| (Buf::Water(format!("{w:?}")), g)));
        v
    }

    pub(crate) fn lens(c: &Cell, p: &Parts) -> Lens {
        let mut m: Lens = geos(p).into_iter().map(|(b, g)| (b, (g.v.len(), g.t.len()))).collect();
        let mut n = |b: Buf, k: usize| {
            m.insert(b, (k, k));
        };
        n(Buf::Lights, p.lights.len());
        n(Buf::Sliders, p.sliders.len());
        n(Buf::Colliders, c.colliders.len());
        n(Buf::Obbs, c.obbs.len());
        n(Buf::Props, c.props.len());
        n(Buf::Parked, c.parked.len());
        n(Buf::Pickups, c.pickups.len());
        n(Buf::Horses, c.horses.len());
        n(Buf::Sheep, c.sheep.len());
        n(Buf::Coursing, c.coursing.len());
        m
    }

    /// Where a layer begins: in the tile's own builder or the scratch one of the neighbours' reach.
    pub(crate) struct Mark {
        pub(crate) reach: bool,
        pub(crate) layer: Layer,
        pub(crate) lens: Lens,
    }

    #[derive(Default)]
    pub(crate) struct Record {
        pub(crate) marks: Vec<Mark>,
        /// The solid things before `keep_own`: the tile's builder's, the scratch one's.
        pub(crate) raw: [Option<(Vec<Collider>, Vec<Obb>)>; 2],
        /// Where the tile's own builder began and stopped drawing what is walked through
        /// (`through`): each stretch's lengths at its start and at its end.
        pub(crate) through: Vec<(Lens, Option<Lens>)>,
    }

    thread_local! {
        static REC: RefCell<Option<Record>> = const { RefCell::new(None) };
    }

    /// Runs `f` (which builds one tile on this thread) and records the marks it makes.
    pub(crate) fn record<T>(f: impl FnOnce() -> T) -> (T, Record) {
        REC.with(|r| *r.borrow_mut() = Some(Record::default()));
        let out = f();
        (out, REC.with(|r| r.borrow_mut().take().unwrap()))
    }

    pub(super) fn take() -> Option<Record> {
        REC.with(|r| r.borrow_mut().take())
    }

    pub(super) fn put(rec: Option<Record>) {
        REC.with(|r| *r.borrow_mut() = rec);
    }

    pub(super) fn mark(reach: bool, g: &super::Gen, l: Layer) {
        REC.with(|r| {
            if let Some(rec) = r.borrow_mut().as_mut() {
                // (a layer that goes on needs no new mark)
                if rec.marks.iter().rev().find(|m| m.reach == reach).is_some_and(|m| m.layer == l) {
                    return;
                }
                rec.marks.push(Mark { reach, layer: l, lens: lens(&g.c, &g.p) });
            }
        });
    }

    pub(super) fn through(g: &super::Gen, on: bool) {
        REC.with(|r| {
            if let Some(rec) = r.borrow_mut().as_mut() {
                // (the scratch builder of the neighbours' reach comes after the tile's own solid
                // things are recorded, and draws nothing that is kept)
                if rec.raw[0].is_some() {
                    return;
                }
                if on {
                    rec.through.push((lens(&g.c, &g.p), None));
                } else if let Some(last) = rec.through.last_mut().filter(|t| t.1.is_none()) {
                    last.1 = Some(lens(&g.c, &g.p));
                }
            }
        });
    }

    pub(super) fn raw(reach: bool, c: &Cell) {
        REC.with(|r| {
            if let Some(rec) = r.borrow_mut().as_mut() {
                rec.raw[reach as usize] = Some((c.colliders.clone(), c.obbs.clone()));
            }
        });
    }
}
