//! Where the sun is by the hour of the day. A leaf: it depends on nothing else in the crate.

/// The hour the game opens at: early morning, the sun just up and low over the sea (`tex::sun_dir`
/// gives its bearing).
pub const DEFAULT_HOUR: f32 = 6.25;

/// The sun's declination: mid-August, the end of a hot summer. (It used to be midsummer, whose
/// sun at Skelby's latitude never goes far below the horizon: 03:00 was a lavender twilight and
/// 06:00 a sun nineteen degrees up. Mid-August gives a real night, a dawn round half past five
/// and a sunset round half past eight.)
const DECLINATION: f32 = 15.0;

/// The clocks are on summer time: the sun is highest at 13:00.
const SUMMER_TIME: f32 = 1.0;

/// Direction from the ground towards the sun at an hour of the day (0-24, clock time), for a
/// mid-August day at Skelby's latitude: 03:00 is astronomical night (16 degrees down), first light
/// is about 05:00, the sun rises about 05:30, stands about 4 degrees up at 06:00, is highest (50
/// degrees) at 13:00 and sets about 20:30. The map's compass is turned a little so that at
/// `DEFAULT_HOUR` the sun stands on the bearing the painted sky and the Fyrox client have always
/// used. Below the horizon at night (y < 0).
pub fn sun_at(hour: f32) -> [f32; 3] {
    let (lat, decl) = (54.6f32.to_radians(), DECLINATION.to_radians());
    let a = (hour - SUMMER_TIME - 12.0) / 24.0 * std::f32::consts::TAU;
    let sin_el = lat.sin() * decl.sin() + lat.cos() * decl.cos() * a.cos();
    let el = sin_el.clamp(-1.0, 1.0).asin();
    // bearing from north, east positive
    let az = (-decl.cos() * a.sin()).atan2(lat.cos() * decl.sin() - lat.sin() * decl.cos() * a.cos()) - 0.3567;
    [az.sin() * el.cos(), el.sin(), -az.cos() * el.cos()]
}
