//! The Quarry's cap: "When the Quarry wears a cap, let Skelby then beware of a clap" (after the
//! old saying about Roseberry Topping, `docs/ROSEBERRY.md` section 8). Now and then a cloud
//! settles on the hill's top, the slopes below it clear, and rain follows in town; then it all
//! blows over. The cloud is a heap of the client's smoke puffs (`gfx::SpriteKind::Smoke`, white
//! and dense) round the summit; the rain is the client's own (`gfx rain`).
//!
//! The day does not turn by itself, so the cap keeps its own clock in game seconds: the cloud
//! gathers over `FORM`, the rain comes at `RAIN`, and both are gone by `CLEAR`. Out of the
//! harness it comes now and then of an afternoon; the harness forms it with `cap on`, skips to
//! the rain with `cap rain`, and clears it with `cap off`.
use crate::gfx::{Sprite, SpriteKind};
use crate::math::{hash, smooth, v3};

const FORM: f32 = 20.0;
const RAIN: f32 = 90.0;
const CLEAR: f32 = 260.0;

#[derive(Default)]
pub struct Cap {
    /// Game seconds since the cap began to form, while there is one.
    pub(crate) t: Option<f32>,
    /// The rain last told to the client.
    sent: f32,
    /// The last whole minute of the clock the cap was rolled for.
    rolled: i64,
}

impl Cap {
    /// How thick the cloud on the top is, and how hard it rains in town, 0..1 each.
    pub fn state(&self) -> (f32, f32) {
        let Some(t) = self.t else { return (0.0, 0.0) };
        let cloud = smooth(t, 0.0, FORM) * (1.0 - smooth(t, CLEAR - 60.0, CLEAR));
        let rain = smooth(t, RAIN, RAIN + 15.0) * (1.0 - smooth(t, CLEAR - 40.0, CLEAR));
        (cloud, rain)
    }

    /// The harness's `cap on|rain|off`.
    pub fn command(&mut self, word: &str) {
        self.t = match word {
            "on" => Some(0.0),
            "rain" => Some(RAIN + 15.0),
            _ => None,
        };
    }

    /// Runs the cap on by `dt` game seconds; out of the harness (`natural`) it may come on, once in
    /// a while, of an afternoon. Returns the rain to tell the client, when it has changed.
    pub fn step(&mut self, dt: f32, hour: f32, clock: f64, natural: bool) -> Option<f32> {
        if let Some(t) = self.t.as_mut() {
            *t += dt;
            if *t > CLEAR {
                self.t = None;
            }
        } else if natural && (12.0..19.0).contains(&hour) {
            let minute = (clock / 60.0) as i64;
            if minute != self.rolled {
                self.rolled = minute;
                if hash(minute as i32, 3, 881) % 40 == 0 {
                    self.t = Some(0.0);
                }
            }
        }
        let rain = self.state().1;
        ((rain - self.sent).abs() > 0.04 || (rain == 0.0 && self.sent != 0.0)).then(|| {
            self.sent = rain;
            rain
        })
    }

    /// The cloud on a hill's top (`summit`, its highest ground): puffs heaped round and over it,
    /// down to about 15 m under the top, turning slowly.
    pub fn sprites(&self, summit: [f32; 3], time: f32, out: &mut Vec<Sprite>) {
        let (cloud, _) = self.state();
        if cloud <= 0.01 {
            return;
        }
        for k in 0..34 {
            let r = |s: u32| (hash(k, s as i32, 882) % 1000) as f32 / 1000.0;
            let a = r(1) * std::f32::consts::TAU + time * 0.01 * (0.5 + r(2));
            let d = 6.0 + 42.0 * r(3).powf(0.7);
            let y = summit[1] - 14.0 + 30.0 * r(4) + (time * 0.05 + k as f32).sin() * 1.5;
            let size = 14.0 + 14.0 * r(5);
            let pos = v3(summit[0] + a.cos() * d, y, summit[2] + a.sin() * d);
            let shade = 0.74 + 0.12 * r(6);
            out.push(Sprite { kind: SpriteKind::Smoke, pos, axis: v3(0.0, 0.0, 0.0), size, rot: r(7) * 6.28 + time * 0.003, age: 0.35, seed: r(8), color: [shade, shade, shade * 1.03, 0.85 * cloud], glow: [0.0; 4] });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cap_forms_rain_follows_and_it_clears() {
        let mut c = Cap::default();
        c.command("on");
        assert_eq!(c.state().1, 0.0);
        let mut told = vec![];
        for _ in 0..(300 * 10) {
            if let Some(r) = c.step(0.1, 15.0, 0.0, false) {
                told.push(r);
            }
        }
        assert!(told.iter().any(|r| *r > 0.9), "it rained: {told:?}");
        assert_eq!(*told.last().unwrap(), 0.0, "and stopped");
        assert!(c.t.is_none(), "and the cap cleared");
    }
}
