//! Where the sun is by the hour of the day. A leaf: it depends on nothing else in the crate.

/// The hour the game opens at: early morning, the sun low over the sea (`tex::sun_dir`).
pub const DEFAULT_HOUR: f32 = 6.25;

/// Direction from the ground towards the sun at an hour of the day (0-24), for a midsummer day
/// at Skelby's latitude. The map's compass is turned a little so that at `DEFAULT_HOUR` this is
/// the direction the painted sky and the Fyrox client have always used. Below the horizon at
/// night (y < 0).
pub fn sun_at(hour: f32) -> [f32; 3] {
    let (lat, decl) = (54.6f32.to_radians(), 23.4f32.to_radians());
    let a = (hour - 12.0) / 24.0 * std::f32::consts::TAU;
    let sin_el = lat.sin() * decl.sin() + lat.cos() * decl.cos() * a.cos();
    let el = sin_el.clamp(-1.0, 1.0).asin();
    // bearing from north, east positive
    let az = (-decl.cos() * a.sin()).atan2(lat.cos() * decl.sin() - lat.sin() * decl.cos() * a.cos()) - 0.4715;
    [az.sin() * el.cos(), el.sin(), -az.cos() * el.cos()]
}
