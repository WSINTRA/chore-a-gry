//! The count: the vans he has driven onto The Green and that stand there still. See `derby.rs`
//! for the rules.
use crate::roads;
use crate::sim::{Car, CarKind, Driver, Known, Sim, CAR_COLORS};
use std::sync::OnceLock;

/// The field: the vans it takes, his the last of them.
pub(crate) const FIELD: usize = 7;

/// The estate green by the camp (`map/data/network.txt`: `area green "The Green"`): its outline.
fn green() -> &'static [[f32; 2]] {
    static G: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    G.get_or_init(|| roads::net().layout.areas.iter().find(|a| a.kind == "green" && a.name == "The Green").map(|a| a.poly.clone()).unwrap_or_default())
}

/// Whether a point is on The Green.
pub(crate) fn on_green(x: f32, z: f32) -> bool {
    roads::poly_contains(green(), [x, z])
}

/// A van that counts: a panel van of the town's (`CarKind::Van`; not a pickup, not the police's
/// carrier, not one of his own nor a job's, not one a scene holds), not burning, not a wreck and
/// not already a banger (one that has been in a round is done).
pub(crate) fn counts(c: &Car) -> bool {
    c.kind == CarKind::Van && c.own == 0 && !c.job && !c.held && c.stripped.is_none() && !c.wreck && c.burn < 0.0 && !c.dead
}

/// The vans counted, in the order he brought them (the session's: never saved).
#[derive(Default)]
pub(crate) struct Tally {
    pub(crate) vans: Vec<u32>,
}

impl Tally {
    /// Every frame: the vans that no longer stand on The Green (driven off, towed, burnt) are
    /// forgotten, and the one he is driving is counted if it is on it. Whether the field is
    /// there: seven counted, and him at the wheel of one of them on The Green.
    pub(crate) fn tick(&mut self, s: &dyn Known) -> bool {
        self.vans.retain(|id| s.car(*id).is_some_and(|c| counts(c) && on_green(c.x, c.z)));
        let Some(c) = s.his_car().filter(|c| c.driver == Driver::Player && counts(c) && on_green(c.x, c.z)) else { return false };
        if !self.vans.contains(&c.id) {
            self.vans.push(c.id);
        }
        self.vans.len() >= FIELD
    }
}

/// Where the harness stands the `k`th van it brings: a row across the green north of the arena,
/// clear of the camp's wagon and the mare.
fn row(k: usize) -> (f32, f32, f32) {
    (-50.0 + (k % 7) as f32 * 6.0, -47.0 - (k / 7) as f32 * 7.0, 0.0)
}

/// Harness: a van stood on The Green as if he had brought it there (nobody in it, its brake on,
/// in a colour of the town's). Its id.
pub(crate) fn stand_van(s: &mut Sim, k: usize) -> u32 {
    let (x, z, h) = row(k);
    s.make_town_at(x, z);
    let colour = CAR_COLORS[(k * 5 + 3) % CAR_COLORS.len()];
    // (the town's from now: nobody holds it, as one he left there)
    s.bring_car(CarKind::Van, x, z, h, colour).id()
}

/// Harness: a van stood off the green's east edge facing onto it, him by its door, `d` metres
/// out from the edge.
pub(crate) fn van_to_drive_on(s: &mut Sim, d: f32) {
    let (x, z, h) = (9.0 + d, -45.0, -std::f32::consts::FRAC_PI_2);
    s.make_town_at(x, z);
    s.bring_car(CarKind::Van, x, z, h, CAR_COLORS[3]);
    s.stand(x + 0.8, z - 2.0, h);
    s.look_along(h);
}

/// Harness: him at the wheel of a van on The Green that is not one of `taken`: the one he is in
/// if it counts and is there, else a new one stood in the row. Its id.
pub(crate) fn sit_him_in_a_van(s: &mut Sim, taken: &[u32]) -> u32 {
    if let Some(c) = s.his_car().filter(|c| counts(c) && on_green(c.x, c.z) && !taken.contains(&c.id)) {
        return c.id;
    }
    let id = stand_van(s, FIELD - 1);
    let (x, z, h) = row(FIELD - 1);
    s.stand(x, z, h);
    if let Some(i) = s.cars().iter().position(|c| c.id == id) {
        s.seat_player(i);
    }
    id
}
