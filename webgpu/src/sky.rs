//! The look: a physically based atmosphere lit by a sun that follows the hour of the day, sky
//! light on everything, mist lying on the ground that swallows the far distance (and the edge of
//! the loaded map), cascaded shadows, tone mapping, bloom, temporal anti-aliasing and ambient
//! occlusion. Windows and street lamps come up as the sun goes down.
//!
//! Every number here can be changed while the game runs with the harness command
//! `gfx <name> <value>` (see `Tune`), which is how they were chosen.
use crate::mats::Mats;
use bevy::{
    anti_alias::{contrast_adaptive_sharpening::ContrastAdaptiveSharpening, taa::TemporalAntiAliasing},
    camera::Exposure,
    core_pipeline::tonemapping::Tonemapping,
    light::{
        atmosphere::{Falloff, PhaseFunction, ScatteringMedium, ScatteringTerm},
        light_consts::lux,
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder, DirectionalLightShadowMap, GeneratedEnvironmentMapLight, GlobalAmbientLight, SunDisk,
    },
    pbr::{AtmosphereSettings, ContactShadows, ScreenSpaceAmbientOcclusion},
    render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection},
    post_process::bloom::Bloom,
    curve::{FunctionCurve, Interval},
    prelude::*,
};

/// A texture by its name (`chore_core::tex::TEXTURES`) or its id.
fn texture(s: &str) -> Option<usize> {
    chore_core::tex::find(s).or_else(|| s.parse().ok().filter(|t| *t < chore_core::tex::T_COUNT))
}

/// Renderer settings. Defaults are the shipped look; `gfx <name> <value>` overrides one.
macro_rules! tune {
    ($($(#[$m:meta])* $name:ident: $val:expr,)*) => {
        #[derive(Resource, Clone, PartialEq)]
        pub struct Tune {
            $($(#[$m])* pub $name: f32,)*
            /// roughness multipliers for single generated textures: `gfx r<texture name> <value>`
            /// (or `r<texture id>`)
            pub rough: std::collections::HashMap<usize, f32>,
        }
        impl Default for Tune {
            fn default() -> Self {
                Tune { $($name: $val,)* rough: Default::default() }
            }
        }
        impl Tune {
            pub fn set(&mut self, name: &str, v: f32) {
                match name {
                    $(stringify!($name) => self.$name = v,)*
                    _ => match name.strip_prefix('r').and_then(texture) {
                        Some(t) => {
                            self.rough.insert(t, v);
                        }
                        None => warn!("gfx: no setting called {name}"),
                    },
                }
            }
        }
    };
}

tune! {
    /// added to the exposure the hour asks for (stops; higher is darker)
    ev: 0.0,
    /// haze: scattering per kilometre of the air near the ground, and the height (m) over which
    /// it thins to a third. This is the aerial perspective: what turns distance blue-grey.
    mist: 0.22,
    mist_h: 450.0,
    /// how much thicker the haze is at dawn and dusk than at noon (1 = the same all day)
    mist_dawn: 1.5,
    /// morning fog on the low ground: scattering per kilometre at sea level at dawn, thinning to
    /// nothing `fog_h` metres up (hilltops stand clear of it), burnt off by mid-morning
    fog: 1.3,
    fog_h: 75.0,
    bloom: 0.16,
    /// emission of things that always glow (police lights, pickups, fire, tracers)
    glow: 0.9,
    /// emission of lit windows and signs by day and after dark
    window_day: 0.7,
    window_night: 2.2,
    /// emission of street lamps by day and after dark
    lamp_day: 0.5,
    lamp_night: 10.0,
    /// how far shadows reach, and where the first (sharpest) cascade ends, metres, and in how
    /// many cascades (the quality presets set these, `quality.rs`)
    shadow_far: 240.0,
    shadow_near: 14.0,
    shadow_n: 4.0,
    /// sky light on surfaces (1 = physical)
    env: 1.0,
    /// flat fill light, as a fraction of white after exposure, by day and added after dark
    ambient: 0.012,
    ambient_night: 0.15,
    /// the colour of that fill by day: 0 the cool blue of the open sky, 1 the grey of a sky
    /// with cloud in it and of light bounced off brick and paving (after dark it is always cool)
    fill_grey: 1.0,
    /// the camera's white balance by day (+ warmer: what is in shade is lit by the blue sky,
    /// which a film camera's daylight balance leaves bluer than the eye sees it), and how much
    /// colour the darker parts of the picture keep (1 = all; the sunlit parts always keep it)
    wb: 0.04,
    /// (the same, along the other axis: + greener, so that warming goes towards yellow along the
    /// daylight line rather than towards magenta)
    wb_g: 0.06,
    shade_sat: 0.8,
    /// the early morning (sunrise till the sun is 20 degrees up): white balance taken this much
    /// cooler, and contrast this much lower (a little fog in the air)
    morning_cool: 0.04,
    morning_soft: 0.1,
    ssao: 1.0,
    taa: 1.0,
    /// car paint and glass: roughness, reflectance and clear coat
    gloss_rough: 0.42,
    gloss_refl: 0.4,
    gloss_coat: 0.0,
    /// moonlight, lux (far more than the real thing: this is film night, where a face away from
    /// the lamps can still be read)
    moon: 40.0,
    /// the stars and the moon's disc after dark (`stars.rs`; 0 = none)
    stars: 1.0,
    /// the Blender-built models' normal and roughness/metallic maps (0 = colour only, as before
    /// there were any), their red channel bound as ambient occlusion, and a green flip of the
    /// normal maps (`nflip`: the shipped ones, `nflip_gen`: the generated ones), for checking
    maps: 1.0,
    ao: 0.0,
    nflip: 0.0,
    nflip_gen: 0.0,
    /// car paint: what the roughness map of the pigment is multiplied by, the lacquer's strength
    /// and roughness, and how far metallic flakes tilt
    paint_rough: 0.75,
    paint_coat: 1.0,
    coat_rough: 0.06,
    flake: 0.1,
    /// how much of the paint's roughness-map variation shows under the lacquer, and how strongly
    /// lacquer and glass mirror a stand-in town below the skyline (0 = the sky alone)
    paint_var: 0.35,
    skyline: 1.0,
    /// car windows: roughness, and how much of what is behind them the tint hides
    glass_rough: 0.04,
    glass_tint: 0.4,
    /// specular reflectance of the generated surfaces (0.5 = the 4% of most real materials)
    ground_refl: 0.5,
    /// light after dark (`lights.rs`): everything (0 = emissive lamps only, as it used to be),
    /// how many of the nearest become lights (a multiple of the budget), and the strength of a
    /// street lamp, a lit shop front, a pair of headlamps, tail lamps and a police roof light
    /// (Bevy's lumens: chosen by eye against the night exposure, not from a catalogue)
    lights: 1.0,
    light_n: 1.0,
    lamp_lm: 900000.0,
    spill_lm: 110000.0,
    head_lm: 2000000.0,
    tail_lm: 12000.0,
    blue_lm: 700000.0,
    /// indoors (the warehouse, `chore_core::docks`): a strip light's strength, how much of the
    /// sky's fill and reflections reach under a roof, and how many stops the eye opens there
    strip_lm: 160000.0,
    indoor_fill: 0.12,
    indoor_ev: 0.7,
    /// the nearest headlamps cast shadows; near lamps cast screen-space contact shadows, the
    /// nearest `contact_n` of them (lamps and headlamps within 40 m)
    head_shadow: 1.0,
    contact: 1.0,
    contact_n: 2.0,
    /// how far a street lamp's and a lit shop front's light reaches, metres (a lamp's reaches
    /// the next lamp's pool: they stand 30 m apart along a street, on alternate sides)
    lamp_range: 40.0,
    spill_range: 11.0,
    /// the weather on the ground (`ground.wesl`): how wet (0 dry .. 1 just rained on: darker,
    /// glossier, puddles in the low spots), how readily puddles form, and rain falling now
    /// (rings on the puddles, streaks in the air)
    wet: 0.3,
    puddles: 1.0,
    rain: 0.0,
    /// wet ground mirrors the scene (0 = the sky only): steps of the march through the depth
    /// buffer, how thick things in it are taken to be and how far the march reaches, metres
    ssr: 1.0,
    ssr_steps: 28.0,
    ssr_thick: 1.2,
    ssr_reach: 60.0,
    /// wind in trees, hedges and grass (0 still, 1 a breeze, 2 blowing), sunlight through the
    /// leaves towards the eye, and grass tufts near the camera (0 = none)
    wind: 1.0,
    leaf_glow: 1.0,
    grass: 1.0,
    /// tone mapping: 0 = ACES (fitted), 1 = AgX (rolls bright skin and sky off more gently, with
    /// less of ACES's push to yellow; not the default: by day it greys and flattens the whole
    /// picture, which reads as haze. The night is held under ACES's shoulder by its levels
    /// instead: lamps, headlamps and windows modest, the moon and the fill raised)
    agx: 0.0,
    /// the characters' material (`character.rs`, `character.wesl`; 0 = the standard one): skin's
    /// specular reflectance (0.5 = 4%; skin is nearer 0.35), its oily second lobe and that lobe's
    /// roughness, the curvature multiplier the scattering table is read at, how much of the sun
    /// scatters under the skin (0 = plain Lambert), light through the ears and fingers, how far (m)
    /// a shadow's red edge reaches, a roughness multiplier for skin
    char: 1.0,
    skin_refl: 0.35,
    skin_coat: 0.2,
    skin_coat_rough: 0.3,
    skin_curv: 6.0,
    skin_sss: 1.0,
    skin_trans: 0.35,
    skin_pen: 0.006,
    skin_rough: 1.0,
    /// cloth: sheen of cotton and of tweed and its roughness; the herringbone on tweed: relief,
    /// how much it shows in the colour, its scale (1 = as baked: `hwm_detail` in assets/player.py)
    sheen_cotton: 0.15,
    sheen_tweed: 0.3,
    sheen_rough: 0.6,
    detail: 1.0,
    detail_col: 0.25,
    detail_scale: 0.5,
    /// leather's roughness multiplier and clear coat, metal's roughness multiplier, the eyes' wet coat
    /// (leather: the maps bake a jacket at 0.35, which under the warehouse lamps was a mirror, wet
    /// black rubber, V50; worn leather is about 0.55, with a soft sheen of a coat)
    leather_rough: 1.6,
    leather_coat: 0.06,
    metal_rough: 0.8,
    eye_coat: 1.0,
    /// the render resolution (`screen.rs`): at most this many device pixels to a CSS pixel and
    /// this many million pixels in all (0 = the page's: `?dpr=`, `?mpix=`, or the defaults)
    dpr: 0.0,
    mpix: 0.0,
    /// sun shadows: 1 = the flat ground, things that glow and the far forms of trees cast none
    /// (`mirror::shadow_free`), 0 = everything the core says casts one does
    shadow_cull: 1.0,
    /// small things (people, cars, street furniture: `mirror::SmallCaster`) cast sun shadows
    /// only this near the camera, metres (0 = at any distance)
    shadow_small: 60.0,
    /// the sky's light probe (`probe_gate`): 1 = filtered again only when the sky changes,
    /// 0 = every frame
    probe_gate: 1.0,
    /// sharpening after the temporal anti-aliasing (AMD's contrast-adaptive sharpening; 0 = off,
    /// 1 = the most), and the colour grade (`grade.rs`: 0 off, 1 the neutral table, 2 the
    /// late-90s print) and how much of it
    cas: 0.5,
    grade: 2.0,
    grade_k: 1.0,
}

pub fn smooth(x: f32, a: f32, b: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Height of the sun over the horizon at an hour, degrees.
pub fn sun_elevation(hour: f32) -> f32 {
    chore_core::sun::sun_at(hour)[1].clamp(-1.0, 1.0).asin().to_degrees()
}

/// How dark it is at an hour: 0 by day, 1 at night, in between through dusk and dawn.
pub fn dark_at(hour: f32) -> f32 {
    1.0 - smooth(sun_elevation(hour), -5.0, 9.0)
}

#[derive(Resource)]
pub struct Sky {
    medium: Handle<ScatteringMedium>,
    /// what the scene was last set up for, so assets are only touched when something changed
    applied: Option<(Tune, f32, f32)>,
    mist_applied: (f32, f32),
    /// the hour the colour grading was last set for
    graded: f32,
}

#[derive(Component)]
pub struct Sun;
#[derive(Component)]
pub struct Moon;

/// Depth of the air that is drawn, metres. Falloffs are fractions of it. The real thing has no
/// top, and Bevy's stock earth takes 100 km; 40 km holds all but a hundredth of the air and the
/// ozone layer, and makes the table below two and a half times finer where it matters.
const AIR: f32 = 40_000.0;
/// Radius of the planet, metres.
const GROUND: f32 = 6_360_000.0;
/// Samples of the medium over that depth, and of its phase functions over the angle to the light.
/// The two must be the same number: Bevy 0.20.1 builds the scattering table with the two axes
/// confused (`bevy_pbr/src/medium.rs`: the column is taken modulo the phase resolution), which
/// only comes out right for a square table. With the 1024 x 256 this file used to ask for, the
/// single-scattering table was nonsense and the sky was lit by multiple scattering alone, which
/// is much of why distance used to go milky white. The samples are 39 m apart (the lowest at
/// 20 m), so that is as thin as a layer of fog can be.
const AIR_STEPS: u32 = 1024;

/// Earth's air with two things added near the ground, each given as scattering per metre at
/// sea level. Haze thins slowly with height (to a third over `haze_h`) and scatters blue a
/// little more than red: it is the aerial perspective, the veil that makes two kilometres look
/// like two kilometres. Fog lies on the low ground, thinning to nothing `fog_h` metres up, and
/// is white: the mist in the beck valley, over the town and on the sands at dawn, which the
/// moor tops (80 to 90 m) stand clear of.
fn medium(haze: f32, haze_h: f32, fog: f32, fog_h: f32) -> ScatteringMedium {
    let mut terms = vec![
        // the air itself: 8 km scale height
        ScatteringTerm { absorption: Vec3::ZERO, scattering: Vec3::new(5.802e-6, 13.558e-6, 33.100e-6), falloff: Falloff::Exponential { scale: 8_000.0 / AIR }, phase: PhaseFunction::Rayleigh },
        // dust high and low: 1.2 km
        ScatteringTerm { absorption: Vec3::splat(3.996e-6), scattering: Vec3::splat(0.444e-6), falloff: Falloff::Exponential { scale: 1_200.0 / AIR }, phase: PhaseFunction::Mie { asymmetry: 0.8 } },
        // ozone, about 25 km up (the falloff parameter is 1 on the ground and 0 at the top)
        ScatteringTerm { absorption: Vec3::new(0.650e-6, 1.881e-6, 0.085e-6), scattering: Vec3::ZERO, falloff: Falloff::Tent { center: 1.0 - 25_000.0 / AIR, width: 30_000.0 / AIR }, phase: PhaseFunction::Isotropic },
        ScatteringTerm {
            absorption: Vec3::splat(haze * 0.04),
            scattering: Vec3::new(0.78, 0.89, 1.0) * haze,
            falloff: Falloff::Exponential { scale: haze_h / AIR },
            phase: PhaseFunction::Mie { asymmetry: 0.6 },
        },
    ];
    if fog > 0.0 {
        let top = fog_h.max(1.5 * AIR / AIR_STEPS as f32);
        terms.push(ScatteringTerm {
            absorption: Vec3::splat(fog * 0.03),
            scattering: Vec3::new(0.95, 0.97, 1.0) * fog,
            falloff: Falloff::from_curve(FunctionCurve::new(Interval::UNIT, move |p: f32| (1.0 - (1.0 - p) * AIR / top).max(0.0))),
            phase: PhaseFunction::Mie { asymmetry: 0.7 },
        });
    }
    ScatteringMedium::new(AIR_STEPS, AIR_STEPS, terms)
}

/// Haze and valley fog per metre for an hour. The haze is a little thicker at dawn and dusk;
/// the fog gathers overnight, is at its thickest at first light and has burnt off by mid-morning.
/// How much the air takes out per metre just over the water at an hour, for the water's own
/// haze (it is drawn after the sky pass that hazes everything else): the haze and the fog (which
/// lies thickest on the low ground the water is on), and a little for the air itself.
pub fn water_haze(hour: f32, tune: &Tune) -> f32 {
    let (haze, fog) = mist_at(hour, tune);
    haze + fog + 1.2e-5
}

fn mist_at(hour: f32, tune: &Tune) -> (f32, f32) {
    let off_noon = ((hour - 13.0).abs() / 7.0).clamp(0.0, 1.0);
    let haze = tune.mist * 1e-3 * (1.0 + (tune.mist_dawn - 1.0) * off_noon * off_noon);
    let fog = if hour < 12.0 { 0.6 + 0.4 * smooth(hour, 3.0, 5.5) - smooth(hour, 6.3, 9.5) } else { 0.6 * smooth(hour, 20.5, 24.0) };
    (haze, tune.fog * 1e-3 * fog.max(0.0))
}

/// The sun's shadow cascades as `tune` asks.
fn cascades(tune: &Tune) -> bevy::light::CascadeShadowConfig {
    CascadeShadowConfigBuilder { num_cascades: (tune.shadow_n as usize).clamp(1, 4), minimum_distance: 0.3, first_cascade_far_bound: tune.shadow_near, maximum_distance: tune.shadow_far, overlap_proportion: 0.15 }.build()
}

pub fn setup(mut commands: Commands, mut mediums: ResMut<Assets<ScatteringMedium>>, quality: Res<crate::Quality>) {
    let mut tune = Tune::default();
    quality.tune(&mut tune);
    let mist = mist_at(chore_core::sun::DEFAULT_HOUR, &tune);
    let handle = mediums.add(medium(mist.0, tune.mist_h, mist.1, tune.fog_h));
    commands.spawn(Atmosphere { inner_radius: GROUND, outer_radius: GROUND + AIR, ..Atmosphere::earth(handle.clone()) });
    commands.insert_resource(Sky { medium: handle, applied: None, mist_applied: mist, graded: -1.0 });
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.insert_resource(ClearColor(Color::BLACK));
    commands.spawn((
        // raw sunlight: the atmosphere filters it on the way down, so it reddens and fades by itself
        DirectionalLight { illuminance: lux::RAW_SUNLIGHT, shadow_maps_enabled: true, ..default() },
        cascades(&tune),
        SunDisk::EARTH,
        Transform::default(),
        Sun,
    ));
    // high in the south all night (up until the sun is: it fills the dawn); no shadows of its own
    commands.spawn((
        DirectionalLight { illuminance: 0.0, color: Color::srgb(0.62, 0.74, 1.0), shadow_maps_enabled: false, ..default() },
        Transform::default().looking_to(Vec3::new(0.35, -0.8, -0.5), Vec3::Y),
        Moon,
    ));
    let camera = commands.spawn((
        Camera3d::default(),
        // (the far plane bounds only the culling frustum, and Bevy 0.20 culls without it, on the
        // CPU and the GPU alike, under a projection with no far plane: nothing beyond 2.4 km is
        // cut off or costs more for it. What is drawn far off is the core's to say: the far map's
        // square, 1.9 km, and the skyline beyond it, `town::skyline_cells`, The Quarry from the pier)
        Projection::Perspective(PerspectiveProjection { fov: 58.0f32.to_radians(), near: 0.3, far: 2400.0, ..default() }),
        Transform::from_xyz(0.0, 30.0, 0.0),
        // the far distance matters more than the first metres: spend the froxels on 6 km
        AtmosphereSettings { aerial_view_lut_max_distance: 6000.0, ..default() },
        AtmosphereEnvironmentMapLight::default(),
        Exposure { ev100: 13.0 },
        if tune.agx > 0.5 { Tonemapping::AgX } else { Tonemapping::AcesFitted },
        Bloom { intensity: tune.bloom, ..Bloom::NATURAL },
        Msaa::Off,
        TemporalAntiAliasing::default(),
        ContrastAdaptiveSharpening { enabled: tune.cas > 0.0, sharpening_strength: tune.cas, denoise: false },
    )).id();
    if tune.ssao > 0.5 {
        commands.entity(camera).insert(ScreenSpaceAmbientOcclusion::default());
    }
    if quality.high() {
        commands.entity(camera).insert(ContactShadows::default());
    }
    commands.insert_resource(tune);
}

/// Sets sun, exposure, mist, shadows and emission for the hour. Cheap when nothing changed.
#[allow(clippy::too_many_arguments)]
pub fn apply(
    hour: f32,
    indoor: f32,
    tune: &Tune,
    sky: &mut Sky,
    mats: &Mats,
    commands: &mut Commands,
    materials: &mut Assets<StandardMaterial>,
    mediums: &mut Assets<ScatteringMedium>,
    ambient: &mut GlobalAmbientLight,
    sun: &mut Query<(Entity, &mut Transform, &mut DirectionalLight), (With<Sun>, Without<Camera3d>, Without<crate::mirror::NodeTag>)>,
    moon: &mut Query<&mut DirectionalLight, (With<Moon>, Without<Sun>)>,
    cam: &mut Query<(Entity, &mut Exposure, &mut Bloom, &mut AtmosphereEnvironmentMapLight), With<Camera3d>>,
) {
    // (indoors is followed in twentieths, so that walking about under the roof costs nothing)
    let indoor = (indoor * 20.0).round() / 20.0;
    if sky.applied.as_ref().is_some_and(|(t, h, i)| t == tune && *h == hour && *i == indoor) {
        return;
    }
    let fresh = sky.applied.is_none();
    let tune_changed = sky.applied.as_ref().is_none_or(|(t, _, _)| t != tune);
    sky.applied = Some((tune.clone(), hour, indoor));
    // under a roof the sky's fill and reflections hardly reach, and the eye opens up
    let fill_k = 1.0 + (tune.indoor_fill - 1.0) * indoor;

    let s = chore_core::sun::sun_at(hour);
    let el = sun_elevation(hour);
    // once the sun is under the horizon nothing on the ground should catch it, and the afterglow goes
    let up = smooth(el, -7.0, -0.5);
    for mut m in moon.iter_mut() {
        m.illuminance = tune.moon * (1.0 - smooth(el, -4.0, 3.0));
    }
    for (e, mut t, mut light) in sun.iter_mut() {
        *t = Transform::default().looking_to(-Vec3::new(s[0], s[1], s[2]), Vec3::Y);
        light.illuminance = lux::RAW_SUNLIGHT * up * up;
        light.shadow_maps_enabled = el > -1.0;
        if tune_changed && !fresh {
            commands.entity(e).insert(cascades(tune));
        }
    }
    // exposure follows the light the way an eye does: wide open at night, stopped down at noon
    // (chosen by eye through dusk with the lamps on: twilight is held open longer than the light
    // falls, so the sky keeps its colour over streets that are already lamp-lit; but once the
    // sky's own light has gone, by 10 degrees down, the eye is fully open: the deep dusk between
    // used to be darker than the night after it)
    let ev_out = 4.6 + 1.2 * smooth(el, -10.0, -5.0) + 5.3 * smooth(el, -6.0, 6.0) + 1.5 * smooth(el, 4.0, 35.0) + tune.ev;
    let ev = ev_out - tune.indoor_ev * indoor * smooth(el, -6.0, 6.0);
    let dark = dark_at(hour);
    for (e, mut x, mut bloom, mut env) in cam.iter_mut() {
        x.ev100 = ev;
        bloom.intensity = tune.bloom + 0.08 * dark;
        env.intensity = tune.env * fill_k;
        if tune_changed || (hour - sky.graded).abs() > 0.05 {
            sky.graded = hour;
            let day = 1.0 - dark;
            // the early morning, from sunrise till the sun is well up: cool and soft (the evening,
            // the same height of sun, keeps its warmth)
            let morning = if hour < 12.0 { smooth(el, -3.0, 3.0) * (1.0 - smooth(el, 16.0, 28.0)) } else { 0.0 };
            let soft = 1.0 - tune.morning_soft * morning;
            let section = |k: f32| ColorGradingSection { saturation: 1.0 + (tune.shade_sat - 1.0) * k * day, contrast: soft, ..default() };
            commands.entity(e).insert(ColorGrading {
                global: ColorGradingGlobal { temperature: tune.wb * day - tune.morning_cool * morning, tint: -tune.wb_g * day * (1.0 - morning), ..default() },
                shadows: section(1.0),
                midtones: section(0.7),
                highlights: section(0.0),
            });
        }
        if tune_changed && !fresh {
            let mut c = commands.entity(e);
            if tune.ssao > 0.5 { c.insert(ScreenSpaceAmbientOcclusion::default()); } else { c.remove::<ScreenSpaceAmbientOcclusion>(); }
            if tune.taa > 0.5 { c.insert(TemporalAntiAliasing::default()); } else { c.remove::<TemporalAntiAliasing>(); }
            c.insert(if tune.agx > 0.5 { Tonemapping::AgX } else { Tonemapping::AcesFitted });
            c.insert(ContrastAdaptiveSharpening { enabled: tune.cas > 0.0, sharpening_strength: tune.cas, denoise: false });
        }
    }
    // a little cool fill, so the far side of things and moonless nights are never plain black
    let grey = tune.fill_grey * (1.0 - dark);
    let fill = Vec3::new(0.62, 0.72, 1.0).lerp(Vec3::new(1.0, 0.97, 0.92), grey);
    *ambient = GlobalAmbientLight { color: Color::srgb(fill.x, fill.y, fill.z), brightness: (tune.ambient + tune.ambient_night * dark) * 1.2 * 2f32.powf(ev_out) * fill_k, ..default() };

    let mist = mist_at(hour, tune);
    if (mist.0 - sky.mist_applied.0).abs() > mist.0 * 0.02 || (mist.1 - sky.mist_applied.1).abs() > mist.1 * 0.02 + 1e-7 || tune_changed {
        sky.mist_applied = mist;
        if let Some(mut m) = mediums.get_mut(&sky.medium) {
            *m = medium(mist.0, tune.mist_h, mist.1, tune.fog_h);
        }
    }

    // A material touched with `get_mut` is prepared again by Bevy, with a new uniform buffer and
    // bind group (performance.md, PF19): the hour moves every frame, so only a glow that has
    // changed by over half a per cent is written (a step nobody sees, a few a minute at dusk).
    let set = |materials: &mut Assets<StandardMaterial>, h: &Handle<StandardMaterial>, k: f32| {
        let Some(m) = materials.get(h) else { return };
        if (m.emissive.red - k).abs() <= 0.005 * k.abs().max(0.01) {
            return;
        }
        if let Some(mut m) = materials.get_mut(h) {
            m.emissive = LinearRgba::rgb(k, k, k);
        }
    };
    set(materials, &mats.glow, tune.glow);
    if materials.get(&mats.gloss).is_some_and(|m| (m.perceptual_roughness, m.reflectance, m.clearcoat) != (tune.gloss_rough, tune.gloss_refl, tune.gloss_coat)) {
        if let Some(mut m) = materials.get_mut(&mats.gloss) {
            m.perceptual_roughness = tune.gloss_rough;
            m.reflectance = tune.gloss_refl;
            m.clearcoat = tune.gloss_coat;
        }
    }
    set(materials, &mats.lamp, tune.lamp_day + (tune.lamp_night - tune.lamp_day) * dark);
    // head and tail lamps: the core only shows them from dusk to dawn
    set(materials, &mats.car_lamp, 1.5 + tune.lamp_night * 0.6 * dark);
    for (t, h) in mats.tex.iter().enumerate() {
        if mats.lit[t] {
            set(materials, h, tune.window_day + (tune.window_night - tune.window_day) * dark);
        }
    }
}

/// What the sky light probe was last filtered for, and how many more frames it is filtered.
#[derive(Default)]
pub struct ProbeGate {
    key: Option<[f32; 6]>,
    hold: u32,
    frames: u32,
    /// the generator, while it is taken off the camera
    parked: Option<GeneratedEnvironmentMapLight>,
}

/// The sky's light on everything (`AtmosphereEnvironmentMapLight`) is a cube map of the sky that
/// Bevy draws every frame and then filters into a blurred map for reflections and a map of the
/// light from each direction, at ~2 ms of GPU a frame (`lightprobe_radiance_map`,
/// `lightprobe_irradiance_map`), whether or not the sky changed. Bevy has no setting for that,
/// but the filtering is driven by the camera's `GeneratedEnvironmentMapLight` and writes into
/// the images of its `EnvironmentMapLight`: with the generator taken off the camera the
/// filtered maps stay as they were last made and keep lighting the scene. So the generator is on
/// the camera only for a few frames after the sky changes (the hour, the haze and fog, a big
/// change in the camera's height), and for a few frames every two seconds in case a change was
/// missed or the filter's pipelines were not ready the first time (harness/tasks/gpu.md, GP4).
/// The sky's own cube map is still drawn every frame (cheap), so a refilter is never stale.
pub fn probe_gate(tune: Res<Tune>, sky: Res<Sky>, feed: Res<crate::Feed>, mut st: Local<ProbeGate>, mut commands: Commands, cam: Query<(Entity, Option<&GeneratedEnvironmentMapLight>, Has<bevy::light::EnvironmentMapLight>), With<Camera3d>>) {
    let Ok((e, gen, filtered)) = cam.single() else { return };
    st.frames += 1;
    let key = [(feed.hour * 50.0).round(), (sky.mist_applied.0 * 1e7).round(), (sky.mist_applied.1 * 1e7).round(), tune.mist_h, tune.fog_h, (feed.cam.y / 40.0).round()];
    let changed = st.key.replace(key) != Some(key);
    // until the world is up (the filter's pipelines compile while it loads), and whenever
    // something changed or every two seconds: on for a few frames
    if tune.probe_gate < 0.5 || st.frames < 600 || !filtered {
        st.hold = st.hold.max(1);
    } else if changed || st.frames % 120 == 0 {
        st.hold = 3;
    }
    if st.hold > 0 {
        st.hold -= 1;
        if gen.is_none() {
            if let Some(g) = st.parked.take() {
                commands.entity(e).insert(g);
            }
        }
    } else if let Some(g) = gen {
        st.parked = Some(g.clone());
        commands.entity(e).remove::<GeneratedEnvironmentMapLight>();
    }
}
