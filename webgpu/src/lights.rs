//! Light after dark: the core says where the lamps are (`gfx::Scene::lights`: street lamps, lit
//! shop fronts and windows, headlamps, tail lamps, police roof lights) and this file turns the
//! nearest of them into real lights.
//!
//! The budget. A town has hundreds of lamps in view and a forward renderer pays for every light
//! that reaches a pixel, so:
//! - lights are clustered (Bevy's froxel grid) and every one has a short range, so a pixel is
//!   only ever charged for the two or three lamps whose pools it stands in;
//! - only the nearest few of each kind are lights at all (`BUDGET`); each fades out towards the
//!   distance of the first one that did not make the cut, so nothing pops as the camera moves.
//!   Beyond that a lamp is what it always was: an emissive lantern with bloom round it;
//! - none of the street lamps casts a shadow (a wide downward cone needs a shadow map each, and
//!   at night the sun's cascades are the saving that pays for the lights); the nearest pair of
//!   headlamps does, at high quality, because a beam with people and cars cutting it is the one
//!   place a shadow is missed;
//! - screen-space contact shadows (a march through the depth buffer for every pixel a light
//!   reaches) come only from the nearest two lamps or headlamps (`contact_n`): from every light
//!   within 40 m they cost ~6 ms of a 4K frame at night, and only the nearest show
//!   (harness/tasks/gpu.md, GP18).
//!
//! Entities are pooled and rewritten every frame; which lamp a pooled light stands for does not
//! matter, since none of them owns anything.
use crate::sky::{smooth, Tune};
use crate::{Feed, Level, Quality};
use bevy::prelude::*;
use chore_core::gfx::{Light, LightKind};

/// Per kind: how many become lights at the high, medium and low presets (`quality.rs`), and
/// beyond what distance (metres from the camera) none do.
fn budget(kind: LightKind, q: Level) -> (usize, f32) {
    let (high, medium, low, far) = match kind {
        LightKind::Lamp => (40, 24, 10, 190.0),
        LightKind::Spill => (28, 16, 6, 80.0),
        LightKind::Head => (8, 5, 3, 150.0),
        LightKind::Tail => (6, 3, 0, 60.0),
        LightKind::Blue => (4, 3, 2, 160.0),
        // burning cars and the flash of an explosion (`fire.rs`, `chore_core::fx`)
        LightKind::Fire => (6, 4, 3, 220.0),
        // the warehouse's strip lights (`chore_core::docks`), on day and night
        LightKind::Strip => (10, 8, 5, 60.0),
    };
    (match q { Level::High => high, Level::Medium => medium, Level::Low => low }, far)
}

const KINDS: [LightKind; 7] = [LightKind::Lamp, LightKind::Spill, LightKind::Head, LightKind::Tail, LightKind::Blue, LightKind::Fire, LightKind::Strip];

#[derive(Resource, Default)]
pub struct Pool {
    spots: Vec<Entity>,
    points: Vec<Entity>,
    /// how many of each were in use last frame, to hide the rest only once
    used: (usize, usize),
}

#[derive(Component)]
pub struct Pooled;

pub fn setup(mut commands: Commands) {
    let mut pool = Pool::default();
    // (enough for the high preset whatever the page started on: it may be chosen while it runs)
    let count = |kinds: &[LightKind]| kinds.iter().map(|k| budget(*k, Level::High).0).sum::<usize>();
    for _ in 0..count(&[LightKind::Lamp, LightKind::Spill, LightKind::Head, LightKind::Strip]) {
        pool.spots.push(commands.spawn((SpotLight { shadow_maps_enabled: false, ..default() }, Transform::default(), Visibility::Hidden, Pooled)).id());
    }
    for _ in 0..count(&[LightKind::Tail, LightKind::Blue, LightKind::Fire]) {
        pool.points.push(commands.spawn((PointLight { shadow_maps_enabled: false, ..default() }, Transform::default(), Visibility::Hidden, Pooled)).id());
    }
    commands.insert_resource(pool);
}

fn color(rgb: u32) -> Color {
    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

#[allow(clippy::type_complexity)]
pub fn apply(
    feed: Res<Feed>,
    tune: Res<Tune>,
    fire: Res<crate::fire::FireTune>,
    q: Res<Quality>,
    mut pool: ResMut<Pool>,
    mut spots: Query<(&mut Transform, &mut SpotLight, &mut Visibility), (With<Pooled>, Without<PointLight>)>,
    mut points: Query<(&mut Transform, &mut PointLight, &mut Visibility), (With<Pooled>, Without<SpotLight>)>,
) {
    // street lamps and shop fronts come on through dusk; car lamps are the core's business
    let on = smooth(feed.dark, 0.25, 0.7) * tune.lights;
    let (mut ns, mut np) = (0usize, 0usize);
    let mut order: Vec<(f32, &Light)> = Vec::new();
    let mut shadow_given = false;
    let mut fire_shadow_left = fire.light_shadow > 0.5;
    // contact shadows: the distance of the `contact_n`th nearest lamp or headlamp within 40 m
    let contact_within = if q.high() && tune.contact > 0.5 && tune.contact_n >= 1.0 {
        let mut near: Vec<f32> = feed
            .lights
            .iter()
            .filter(|l| matches!(l.kind, LightKind::Lamp | LightKind::Head) && (l.kind != LightKind::Lamp || on > 0.0))
            .map(|l| (crate::mirror::v3(&l.pos) - feed.cam).length())
            .filter(|d| *d < 40.0)
            .collect();
        near.sort_by(f32::total_cmp);
        near.get((tune.contact_n as usize).min(near.len()).saturating_sub(1)).copied().unwrap_or(-1.0)
    } else {
        -1.0
    };
    for kind in KINDS {
        let (n, far) = budget(kind, q.level);
        let n = ((n as f32 * tune.light_n) as usize).min(n * 2);
        let fixed = matches!(kind, LightKind::Lamp | LightKind::Spill);
        let (lumens, range) = match kind {
            // (a lamp's light reaches the next lamp's pool: they stand 30 m apart along a
            // street, on alternate sides, so the road between is lit by both)
            LightKind::Lamp => (tune.lamp_lm, tune.lamp_range),
            LightKind::Spill => (tune.spill_lm, tune.spill_range),
            LightKind::Head => (tune.head_lm, 60.0),
            LightKind::Tail => (tune.tail_lm, 7.0),
            LightKind::Blue => (tune.blue_lm, 26.0),
            LightKind::Fire => (fire.light_lm, 22.0),
            LightKind::Strip => (tune.strip_lm, 14.0),
        };
        if n == 0 || (fixed && on <= 0.0) || lumens <= 0.0 {
            continue;
        }
        order.clear();
        for l in feed.lights.iter().filter(|l| l.kind == kind) {
            let to = crate::mirror::v3(&l.pos) - feed.cam;
            let d = to.length();
            // behind the camera and out of reach of anything in view
            if d > far || to.dot(feed.fwd) < -range {
                continue;
            }
            order.push((d, l));
        }
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        // fade to nothing at the distance of the first light left out
        let limit = order.get(n).map_or(far, |o| o.0).min(far);
        for (d, l) in order.iter().take(n) {
            let fade = 1.0 - smooth(*d, limit * 0.7, limit);
            let k = fade * l.power * if fixed { on } else { tune.lights.min(1.0) };
            // under a roof the street lamps outside come in only through the doors: this renderer
            // casts no shadows from them, so they would light the inside through its walls
            let k = if kind == LightKind::Lamp { k * (1.0 - 0.85 * feed.indoor) } else { k };
            if k <= 0.001 {
                continue;
            }
            let pos = crate::mirror::v3(&l.pos);
            let dir = crate::mirror::v3(&l.dir);
            // a pair of dipped headlamps: a spot is a round cone, with no cut-off along its top,
            // so aimed along the road it lit as high above the lamps as below them; a car nosed up
            // to a house threw a hard-edged wedge up its wall to the eaves (V30). Aimed a little
            // lower and narrower, the top of the cone is about 15 degrees over the level
            let dir = if kind == LightKind::Head { (dir - Vec3::Y * 0.09).normalize() } else { dir };
            let up = if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
            match kind {
                LightKind::Lamp | LightKind::Spill | LightKind::Head | LightKind::Strip => {
                    let Some(Ok((mut t, mut s, mut v))) = pool.spots.get(ns).map(|e| spots.get_mut(*e)) else { continue };
                    ns += 1;
                    *t = Transform::from_translation(pos).looking_to(dir, up);
                    let (inner, outer) = match kind {
                        // a lantern throws most of its light down and out along the street
                        // (wide and flat: a street lantern's optic spreads it along the road
                        // rather than pooling it under the column)
                        LightKind::Lamp => (1.0, 1.45),
                        LightKind::Spill => (0.6, 1.45),
                        // a fluorescent tube throws its light wide
                        LightKind::Strip => (0.9, 1.5),
                        // dipped headlamps (above)
                        LightKind::Head => (0.16, 0.40),
                        _ => (0.2, 0.55),
                    };
                    let shadow = kind == LightKind::Head && q.level >= Level::Medium && tune.head_shadow > 0.5 && !shadow_given;
                    shadow_given |= shadow;
                    *s = SpotLight {
                        color: color(l.color),
                        intensity: lumens * k,
                        range,
                        radius: 0.12,
                        inner_angle: inner,
                        outer_angle: outer,
                        shadow_maps_enabled: shadow,
                        contact_shadows_enabled: *d <= contact_within && matches!(kind, LightKind::Lamp | LightKind::Head),
                        ..default()
                    };
                    *v = Visibility::Visible;
                }
                LightKind::Tail | LightKind::Blue | LightKind::Fire => {
                    let Some(Ok((mut t, mut p, mut v))) = pool.points.get(np).map(|e| points.get_mut(*e)) else { continue };
                    np += 1;
                    *t = Transform::from_translation(pos);
                    let is_fire = kind == LightKind::Fire;
                    // the nearest fire may throw shadows (`gfx fire_shadow 1`): people and cars against it
                    let shadow = is_fire && q.level >= Level::Medium && fire_shadow_left && *d < 60.0;
                    fire_shadow_left &= !shadow;
                    *p = PointLight { color: color(l.color), intensity: lumens * k, range, radius: if is_fire { 0.6 } else { 0.1 }, shadow_maps_enabled: shadow, ..default() };
                    *v = Visibility::Visible;
                }
            }
        }
    }
    for e in pool.spots.iter().take(pool.used.0).skip(ns) {
        if let Ok((_, _, mut v)) = spots.get_mut(*e) {
            *v = Visibility::Hidden;
        }
    }
    for e in pool.points.iter().take(pool.used.1).skip(np) {
        if let Ok((_, _, mut v)) = points.get_mut(*e) {
            *v = Visibility::Hidden;
        }
    }
    pool.used = (ns, np);
}
