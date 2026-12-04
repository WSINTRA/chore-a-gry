//! The busker's tune (`crowd::Act::Busk`). The page plays it (`busker` in executor-wasm/main.js:
//! the author's own acoustic set, "Acoustic In Kitchen", `assets/music/busker`, looped from a
//! start of its own each day; a plucked-string stand-in made on the page if the file is not
//! there); the game tells it every frame how loud he is from where the player stands and
//! from which side the camera hears him. He is heard within `RANGE` metres, falling off with the
//! distance, while he is playing; the page drops him under dialogue as it does the radio.
use crate::feature::{Cx, Feature};
use crate::sim::{Known, Sim};

pub(crate) struct Busker;

/// How far off he can be heard at all, metres.
pub(crate) const RANGE: f32 = 25.0;

/// How loud the busker is, 0..1, at `d` metres: full a step away, a quarter at ten metres,
/// nothing at `RANGE`.
pub(crate) fn loudness(d: f32) -> f32 {
    (1.0 - d / RANGE).clamp(0.0, 1.0).powf(1.7)
}

/// The busker playing nearest the player, if any: how far off he is, how loud, and his side in
/// the camera's view (-1 left .. 1 right).
pub(crate) fn heard(s: &Sim) -> Option<(f32, f32, f32)> {
    let (px, pz) = (s.him().x, s.him().z);
    let (d, x, z) = s
        .people()
        .iter()
        .filter(|h| !h.dead && h.rag.is_none() && h.gesture == crate::gesture::STRUM && h.speed < 0.1)
        .filter(|h| s.crowd.stay(h.id).is_some_and(|st| st.spot.act == crate::sim::crowd::Act::Busk))
        .map(|h| ((h.x - px).hypot(h.z - pz), h.x, h.z))
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    Some((d, loudness(d), cam_pan(s, x, z)))
}

/// Which side of the camera's view a sound at (x, z) comes from: -1 left .. 1 right (the
/// busker's tune, the soft clocks' ticking).
pub(crate) fn cam_pan(s: &Sim, x: f32, z: f32) -> f32 {
    // the camera's right, flat on the ground (+x is to the left of somebody looking along +z)
    let (c, t) = (s.shot().pos, s.shot().target);
    let (fx, fz) = (t.x - c.x, t.z - c.z);
    let f = fx.hypot(fz).max(1e-4);
    let (rx, rz) = (-fz / f, fx / f);
    let (dx, dz) = (x - c.x, z - c.z);
    ((dx * rx + dz * rz) / dx.hypot(dz).max(1.0)).clamp(-1.0, 1.0)
}

/// The busker's place in the market place (`crowd::place_spots`).
pub(crate) fn spot() -> Option<crate::sim::crowd::Spot> {
    let m = crate::roads::net().layout.place("Market Place")?;
    let (ci, cj) = crate::grid::cell_of(m.x, m.z);
    crate::sim::crowd::spots(ci, cj).into_iter().find(|s| s.act == crate::sim::crowd::Act::Busk)
}

impl Feature for Busker {
    fn name(&self) -> &'static str {
        "busker"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["busker"]
    }

    /// `busker [dist] [side]`: stand `dist` metres (4) in front of the busker's place, `side`
    /// metres (0) to his right, facing him.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let n = |i: usize, d: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
        if let Some(s) = spot() {
            let (d, side) = (n(0, 4.0), n(1, 0.0));
            let (fx, fz) = (s.face.sin(), s.face.cos());
            let (x, z) = (s.x + fx * d - fz * side, s.z + fz * d + fx * side);
            let h = (s.x - x).atan2(s.z - z);
            cx.sim.stand(x, z, h);
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["busker_d", "busker_vol", "busker_pan"]
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        let (d, v, p) = heard(sim).unwrap_or((-1.0, 0.0, 0.0));
        format!(",\"busker_d\":{d:.1},\"busker_vol\":{v:.3},\"busker_pan\":{p:.2}")
    }

    fn frame(&mut self, cx: &mut Cx) {
        let (_, v, p) = heard(cx.sim).unwrap_or((-1.0, 0.0, 0.0));
        crate::js::panel("busker", &format!("{{\"vol\":{v:.3},\"pan\":{p:.2}}}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;

    /// The busker is in the market place by day, his tune heard near him and not across town,
    /// and he has packed up and gone at dusk.
    #[test]
    fn the_busker_plays_by_day_is_heard_near_and_goes_at_dusk() {
        assert!(loudness(2.0) > 0.8 && loudness(10.0) > 0.2 && loudness(10.0) < 0.5 && loudness(RANGE) == 0.0 && loudness(40.0) == 0.0);
        let m = crate::roads::net().layout.place("Market Place").unwrap();
        let (cx, cz) = (m.x, m.z);
        let mut s = Sim::new(41);
        s.hour = 14.0;
        s.rig().him.x = cx + 4.0;
        s.rig().him.z = cz + 4.0;
        let inp = Input::default();
        for _ in 0..(20 * 30) {
            s.step(&inp, 1.0 / 30.0);
        }
        let busker = |s: &Sim| s.people().iter().find(|h| h.look.folk() == Some(crate::look::FolkId::Busker)).map(|h| (h.id, h.x, h.z));
        let (id, bx, bz) = busker(&s).expect("a busker in the market place");
        let (d, v, _) = heard(&s).expect("he is playing");
        assert!(d < 12.0 && v > 0.15, "near: {d:.1} m, {v:.2}");
        assert!(s.people().iter().any(|h| h.id == id && h.gesture == crate::gesture::STRUM));
        // across the square and beyond: quieter, then nothing
        s.rig().him.x = bx + 20.0;
        s.rig().him.z = bz;
        let (_, v20, _) = heard(&s).unwrap();
        assert!(v20 > 0.0 && v20 < 0.1, "20 m: {v20:.3}");
        s.rig().him.x = bx + 45.0;
        assert_eq!(heard(&s).map(|q| q.1), Some(0.0));
        // dusk: he packs up and goes (the square is filled again for the evening too)
        s.rig().him.x = cx + 4.0;
        s.hour = 20.6;
        for _ in 0..(3 * 30) {
            s.step(&inp, 1.0 / 30.0);
        }
        assert!(heard(&s).is_none(), "nobody busking at dusk");
        assert!(s.people().iter().filter(|h| h.id == id).all(|h| s.crowd.stay(h.id).is_none() && h.gesture == 0), "he has packed up");
    }
}
