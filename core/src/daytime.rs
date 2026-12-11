//! The time of day moving on by itself: the game's hour (`App::hour`, 0-24) runs at a rate of so
//! many real minutes to the game hour, on the simulation's own dt (slowed by `speed` with
//! everything else, exactly `FIXED_DT` a frame under the harness), never on the wall clock. What
//! stops it is decided in `App::frame` (`held`): the pause, the title and dev menus and loading
//! (the page is not active), the hit-pause, and whatever the story holds it for
//! (`Director::holds_clock`: a cut scene, a conversation, an `act`, a dip to black, and the stages
//! of a scene with a `time`). What the days make of the hour (the evening, the small hours, the
//! doze) is the story's: `story/director/days.rs`.
//!
//! Under the harness (fixed-step mode) the clock starts stopped, so that a scenario's `time` stays
//! as it set it and the shots and goldens keep their light: a scenario that wants it running says
//! `clock run` (or `clock 60`, an hour every two seconds). Harness commands: `clock run|stop`,
//! `clock <speed>` (runs it that many times as fast), `clock rate <minutes>` (real minutes to the
//! game hour; the page sends `CLOCK_MINUTES` from `executor-wasm/config.js`).

/// Real minutes to one game hour, in normal play: a waking day, 07:00 to 23:00, is 32 minutes.
/// The page can set another (`CLOCK_MINUTES` in `executor-wasm/config.js`, `clock rate`).
pub const MINUTES_PER_HOUR: f32 = 2.0;

/// The speeds the dev menu offers, times the rate.
pub const SPEEDS: [f32; 3] = [1.0, 10.0, 60.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayClock {
    /// Real minutes to the game hour.
    pub minutes: f32,
    /// Times as fast as that (the dev menu's x1, x10, x60).
    pub speed: f32,
    /// Running at all (stopped by `clock stop`, and at the start under the harness).
    pub running: bool,
    /// Held this frame by the pause rules (snapshot `clock_held`).
    pub held: bool,
}

impl Default for DayClock {
    fn default() -> Self {
        DayClock { minutes: MINUTES_PER_HOUR, speed: 1.0, running: true, held: false }
    }
}

impl DayClock {
    /// Game hours per second of game time.
    pub fn hours_per_sec(&self) -> f32 {
        self.speed / (self.minutes.max(0.01) * 60.0)
    }

    /// The hour after `dt` seconds of game time (wrapping at midnight), or as it was when the
    /// clock is stopped or held.
    pub fn advance(&self, hour: f32, dt: f32) -> f32 {
        if !self.running || self.held || dt <= 0.0 {
            return hour;
        }
        (hour + dt * self.hours_per_sec()).rem_euclid(24.0)
    }

    /// A harness command's arguments (`clock ...`); false when they mean nothing.
    pub fn command(&mut self, args: &[&str]) -> bool {
        match args {
            [] | ["run"] => self.running = true,
            ["stop"] => self.running = false,
            ["rate", m] => match m.parse::<f32>() {
                Ok(m) if m > 0.0 => self.minutes = m,
                _ => return false,
            },
            [x] => match x.trim_start_matches('x').parse::<f32>() {
                Ok(x) if x > 0.0 => {
                    self.speed = x;
                    self.running = true;
                }
                _ => return false,
            },
            _ => return false,
        }
        true
    }
}

/// The hour as a watch shows it: "17:40" (to the minute, rounded down).
pub fn clock_text(hour: f32) -> String {
    let m = (hour.rem_euclid(24.0) * 60.0).floor() as u32 % (24 * 60);
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// The street lamps and the motors' lamps are on: from dusk to dawn (the sun under 3 degrees).
pub fn lamps_on(hour: f32) -> bool {
    crate::sun::sun_at(hour)[1] < 0.052
}

/// How dark it is at an hour: 0 by day, 1 at night, rising smoothly through dusk (the sun from 9
/// degrees up to 5 down) and falling through dawn. The client's lit windows, lamps and exposure
/// follow it (`sky::dark_at`), and so does the pickups' glow (`render/pickglow.rs`).
pub fn dark(hour: f32) -> f32 {
    let el = crate::sun::sun_at(hour)[1].clamp(-1.0, 1.0).asin().to_degrees();
    let t = ((el + 5.0) / 14.0).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// The hour in a save (`hr=`), if it has one.
pub fn saved_hour(saved: &str) -> Option<f32> {
    saved.split(';').find_map(|kv| kv.strip_prefix("hr=")).and_then(|v| v.parse::<f32>().ok()).filter(|h| (0.0..24.0).contains(h))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rate: an hour of game time every two real minutes, a waking day in 32; x60 is an hour
    /// every two seconds; stopped or held, nothing; past midnight it wraps.
    #[test]
    fn the_clock_runs_at_its_rate_and_stops_when_held() {
        let c = DayClock::default();
        let mut h = 7.0;
        for _ in 0..(32 * 60) {
            h = c.advance(h, 1.0);
        }
        assert!((h - 23.0).abs() < 0.01, "a waking day took 32 minutes to reach {h}");
        let fast = DayClock { speed: 60.0, ..c };
        assert!((fast.advance(12.0, 2.0) - 13.0).abs() < 1e-4);
        assert_eq!(DayClock { running: false, ..fast }.advance(12.0, 2.0), 12.0);
        assert_eq!(DayClock { held: true, ..fast }.advance(12.0, 2.0), 12.0);
        assert_eq!(fast.advance(12.0, 0.0), 12.0);
        assert!((fast.advance(23.5, 2.0) - 0.5).abs() < 1e-4, "midnight");
    }

    /// The `clock` command, the watch's reading, the hour a save keeps.
    #[test]
    fn the_clock_is_set_read_and_saved() {
        let mut c = DayClock { running: false, ..Default::default() };
        assert!(c.command(&["run"]) && c.running);
        assert!(c.command(&["stop"]) && !c.running);
        assert!(c.command(&["x10"]) && c.running && c.speed == 10.0);
        assert!(c.command(&["60"]) && c.speed == 60.0);
        assert!(c.command(&["rate", "4"]) && c.minutes == 4.0);
        assert!(!c.command(&["rate", "0"]) && !c.command(&["soon"]) && !c.command(&["0"]));
        assert_eq!(clock_text(17.6667), "17:40");
        assert_eq!(clock_text(6.25), "06:15");
        assert_eq!(clock_text(23.9999), "23:59");
        assert_eq!(clock_text(24.0), "00:00");
        assert_eq!(saved_hour("v1;cash=3;sd=;hr=18.25;gk=0"), Some(18.25));
        assert_eq!(saved_hour("v1;cash=3"), None);
        assert_eq!(saved_hour("hr=31"), None);
    }
}
