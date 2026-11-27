//! The car radio. The page plays it (`radio` in executor-wasm/main.js, which also adds the
//! `radio_*` snapshot fields and answers the harness's `radio` step); the game tells it which
//! files the station has, at the start, and on every frame whether he is in a motor and how near
//! he is to a pub's open door, which is where he hears it on foot.
use crate::feature::{Cx, Feature};
use crate::js;

pub(crate) struct Radio;

impl Feature for Radio {
    fn name(&self) -> &'static str {
        "radio"
    }

    fn start(&mut self, _cx: &mut Cx) {
        js::panel("radioList", &files());
    }

    fn frame(&mut self, cx: &mut Cx) {
        let s = &*cx.sim;
        let p = &s.player;
        // (no radio on a bike)
        let motor = s.player_car().map(|i| &s.cars[i]).filter(|c| !c.is_trap() && !c.is_moto());
        // on in anything with an engine; on foot (or on the trap) it is only what comes out of a
        // pub's open door, from late morning to closing time
        let near = if motor.is_none() && *cx.hour >= 11.0 && *cx.hour < 23.3 {
            let n = crate::roads::net();
            n.layout.places.iter().enumerate().filter(|(_, pl)| pl.kind == "pub").map(|(k, _)| n.place_front(k).0).map(|d| (1.0 - (d[0] - p.x).hypot(d[1] - p.z) / 24.0).max(0.0)).fold(0.0, f32::max)
        } else {
            0.0
        };
        // (as f64: the number the page used to get, the f32 itself, written out in full)
        js::panel("radio", &format!("{{\"motor\":{},\"near\":{}}}", motor.is_some() as u8 as f64, (near * near) as f64));
    }
}

/// The files the station plays, as a JSON list: every cue of `story/music.txt`, in its order.
fn files() -> String {
    let music = crate::story::data::embedded::MUSIC;
    crate::json::strings(music.lines().filter(|l| !l.trim_start().starts_with('#')).filter_map(|l| l.split('"').nth(1)))
}

#[cfg(test)]
mod tests {
    /// The station plays every music cue, in the order `story/music.txt` gives them.
    #[test]
    fn the_station_plays_every_cue_in_order() {
        let want: Vec<String> = crate::story::data::story().music.iter().map(|c| format!("\"{}\"", c.file)).collect();
        assert!(!want.is_empty());
        assert_eq!(super::files(), format!("[{}]", want.join(",")));
    }
}
