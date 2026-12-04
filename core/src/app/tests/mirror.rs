//! The scene the game builds, followed by the reference client (`gfx::mirror`, the map crate's
//! `testkit`): it is told of every node it must draw, in an order it can apply.
use crate::app::App;
use crate::gfx::mirror::Mirror;
use crate::js;
use crate::sim::Known;

/// Runs the game for `frames` frames with `keys` held, the reference client checking every
/// frame's changes.
fn follow(m: &mut Mirror, a: &mut App, frames: usize, keys: u32) {
    for _ in 0..frames {
        a.keys = keys;
        a.frame(1.0 / 60.0);
        let ch = a.scene.take_changes();
        m.check(&a.scene, ch);
    }
}

/// The scene of the real game, followed for 300 frames by the reference client: walking,
/// a sprint, getting into a car and driving it, a fight, the police.
#[test]
fn a_reference_client_keeps_up_with_300_frames_of_the_game() {
    let mut a = App::new();
    a.fixed_step = true;
    let mut m = Mirror::default();
    follow(&mut m, &mut a, 1, 0);
    assert!(m.live.len() > 500, "the town is in the first frame: {}", m.live.len());
    follow(&mut m, &mut a, 60, js::K_W);
    follow(&mut m, &mut a, 40, js::K_W | js::K_SHIFT);
    a.command("lineup");
    a.command("box spar brawler 2");
    follow(&mut m, &mut a, 60, 0);
    a.command("heat 2");
    a.command("mount");
    follow(&mut m, &mut a, 80, js::K_W);
    a.command("tp -40 -44 0");
    follow(&mut m, &mut a, 59, js::K_D);
}

/// The same while the map moves under the client: cells dropped and made as he crosses the
/// town, figures and fire coming and going, and then the warehouse with its guards and dogs.
#[test]
fn a_reference_client_keeps_up_when_the_map_moves_under_it() {
    let mut a = App::new();
    a.fixed_step = true;
    let mut m = Mirror::default();
    follow(&mut m, &mut a, 1, 0);
    let start = a.sim.world().cells.len();
    a.command("place market");
    a.command("spawn van");
    a.command("ignite");
    follow(&mut m, &mut a, 90, 0);
    a.command("tp -72.7 16 0");
    follow(&mut m, &mut a, 60, js::K_W);
    a.command("stealth captive");
    follow(&mut m, &mut a, 90, 0);
    a.command("stealth dogs");
    follow(&mut m, &mut a, 59, 0);
    assert!(start > 0 && a.sim.world().cells.len() > 0);
}

/// A client gets everything it draws: lights after dark, fire as sprites, trees by distance.
#[test]
fn a_client_gets_lights_sprites_and_trees_by_distance() {
    let mut a = App::new();
    a.fixed_step = true;
    a.command("time 22");
    a.command("spawn sedan");
    a.command("ignite");
    for _ in 0..240 {
        a.frame(1.0 / 60.0);
    }
    let ranged = a.scene.live_nodes().filter(|n| n.range.is_some()).count();
    let (lights, sprites) = (a.scene.lights.len(), a.scene.sprites.len());
    assert!(lights > 0 && sprites > 0 && ranged > 0, "lights {lights}, sprites {sprites}, ranged nodes {ranged}");
}
