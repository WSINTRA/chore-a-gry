//! Where the mushrooms grow (the mushroom's egg, `core/src/eggs/mushroom.rs`): here and there on
//! the floor of the map's woods, copses and plantations, among the trees as the country plants
//! them (`graph::fields::country`: the same fields, the same hill cover), by hash from where they
//! are, so the same spots have them every game. Nothing is built into a tile for one: the
//! renderer draws those near him.
use super::graph::{field_at, field_land, hill_cover, hill_wood, off_road, scatter};
use super::Land;
use crate::grid::{road_x, road_z};
use crate::roads::layout::Land as Use2;
use crate::roads::{self, ground, P};

/// One candidate spot in every square of this many metres of a wood...
const EVERY: f32 = 40.0;
/// ...of which this share (in a hundred) has a mushroom: about one to every three or four tiles
/// of deep wood.
const SHARE: u32 = 8;

/// The mushrooms growing in tile (`ci`, `cj`).
pub fn spots(ci: i32, cj: i32) -> Vec<P> {
    let n = roads::net();
    let gr = ground::ground();
    let lay = &n.layout;
    let mut out = vec![];
    scatter(road_x(ci), road_z(cj), EVERY, 996, |p, h| {
        if h % 100 >= SHARE || lay.land(p) != Use2::Country || p[0] > lay.shore(p[1]) - 70.0 {
            return;
        }
        let (id, edge) = field_at(p);
        let land = field_land(id);
        let wooded = if hill_cover(p).is_some() { hill_wood(p, land) } else { matches!(land, Land::Wood | Land::Pines) };
        // well inside the wood, off the roads and out of the becks, and not in the soft clocks'
        // own clearing
        if !wooded || edge < 6.0 || !off_road(n, p, 6.0) || gr.water(n, p[0], p[1]) > 0.05 || super::softclocks::keeps_clear(p) || super::farm::in_farmstead(p, 3.0) {
            return;
        }
        out.push(p);
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// There are mushrooms in the woods, few of them, the same every time, and none out of a wood.
    #[test]
    fn mushrooms_grow_rarely_in_the_woods_and_nowhere_else() {
        let (mut found, mut tiles) = (vec![], 0);
        for cj in -40..10 {
            for ci in -40..12 {
                let s = spots(ci, cj);
                assert_eq!(s, spots(ci, cj));
                tiles += !s.is_empty() as usize;
                found.extend(s);
            }
        }
        assert!(found.len() >= 12, "{} mushrooms on the map", found.len());
        assert!(found.len() < 400, "{} mushrooms: not rare", found.len());
        assert!(tiles >= 10);
        for p in &found {
            let land = field_land(field_at(*p).0);
            assert!(hill_cover(*p).is_some() || matches!(land, Land::Wood | Land::Pines), "{p:?} is not in a wood");
            assert!(!super::super::softclocks::keeps_clear(*p));
        }
    }
}
