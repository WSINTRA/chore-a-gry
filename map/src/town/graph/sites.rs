//! The named places: each place's site and its builder (`build_site`), and the places that stand
//! at a point without a site of their own (`build_spot`).
use super::*;

/// What stands on a named place's site: its kind's builder (`PlaceKind::build`, in
/// `places/<kind>.rs`), on its square, paved round what it lays unless the kind's site is
/// `unpaved`.
pub(super) fn build_site(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    g.rng = Rng(hash(n.place_key(k), 91, 6));
    // the site's frame: its front, at local z = -half, looks along `face` (square to the map for
    // the kinds whose builders want that, at any angle for the rest: `roads::sites::Site::square`)
    let at = At::new(n, k);
    let kind = place_kind(&pl.kind);
    SiteKit::paved(g, pl, kind.site().unpaved, |g| {
        if let Some(build) = kind.build {
            build(g, n, &at);
        }
    });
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
    place_kind(kind).site().unpaved
}

/// What stands at a named point without taking a site (the wagon on the green, the mast, the
/// fair, a farm ...): its kind's builder (`PlaceKind::build`, in `places/<kind>.rs`).
pub(super) fn build_spot(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    g.rng = Rng(hash(n.place_key(k), 92, 6));
    if let Some(build) = place_kind(&pl.kind).build {
        build(g, n, &At::new(n, k));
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
