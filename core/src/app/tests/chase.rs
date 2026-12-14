//! Wanted, the police come after him: the cars the heat sends find him wherever he is, in the
//! streets with corners to come round or out on the open road where nothing hides them.
use super::super::*;

/// At one and two stars, by the town's streets (-40, -44) and on Coast Road's long open
/// straight (140, -2770), a police car chasing him is within 50 m of him inside 30 s, whatever
/// the town was doing before. Out on the open road no junction is behind anything from him:
/// once the cars were kept out of his sight as well as the camera's, none was ever sent there.
#[test]
fn the_police_cars_come_for_him_in_town_and_on_the_open_road() {
    let mut slow = vec![];
    for (spot, level) in [("-40 -44 0", 1), ("140 -2770 0", 1), ("140 -2770 0", 2)] {
        for pre in [0, 111, 222] {
            let mut a = App::new();
            a.fixed_step = true;
            for _ in 0..pre {
                a.frame(FIXED_DT);
            }
            a.command(&format!("tp {spot}"));
            a.frame(FIXED_DT);
            a.command(&format!("heat {level} 40"));
            let came = (0..60 * 30).any(|_| {
                a.frame(FIXED_DT);
                let h = a.sim.him();
                a.sim.cars().iter().any(|c| c.kind.is_cop() && c.driver == Driver::Ai && c.ai.as_ref().is_some_and(|ai| ai.chase) && (c.x - h.x).hypot(c.z - h.z) < 50.0)
            });
            if !came {
                slow.push((spot, level, pre, a.sim.heat.level));
            }
        }
    }
    assert!(slow.is_empty(), "no police car after him within 30 s (spot, stars, frames before, heat left): {slow:?}");
}
