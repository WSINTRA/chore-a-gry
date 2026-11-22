//! The look: a physically based atmosphere lit by a sun that follows the hour of the day, sky
//! light on everything, mist lying on the ground that swallows the far distance (and the edge of
//! the loaded map), cascaded shadows, tone mapping, bloom, temporal anti-aliasing and ambient
//! occlusion. Windows and street lamps come up as the sun goes down.
//!
//! Every number here can be changed while the game runs with the harness command
//! `gfx <name> <value>` (see `Tune`), which is how they were chosen.
use crate::mats::Mats;
use bevy::{
    anti_alias::taa::TemporalAntiAliasing,
    camera::Exposure,
    core_pipeline::tonemapping::Tonemapping,
    light::{
        atmosphere::{Falloff, PhaseFunction, ScatteringMedium, ScatteringTerm},
        light_consts::lux,
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder, DirectionalLightShadowMap, GlobalAmbientLight, SunDisk,
    },
    pbr::{AtmosphereSettings, ScreenSpaceAmbientOcclusion},
    post_process::bloom::Bloom,
    prelude::*,
};

/// Renderer settings. Defaults are the shipped look; `gfx <name> <value>` overrides one.
#[derive(Resource, Clone, PartialEq)]
pub struct Tune {
    /// added to the exposure the hour asks for (stops; higher is darker)
    pub ev: f32,
    /// ground mist: scattering per kilometre at noon; mornings and evenings are thicker
    pub mist: f32,
    /// height of the mist layer, metres
    pub mist_h: f32,
    pub bloom: f32,
    /// emission of things that always glow (police lights, pickups, fire, tracers)
    pub glow: f32,
    /// emission of lit windows and signs by day and after dark
    pub window_day: f32,
    pub window_night: f32,
    /// emission of street lamps by day and after dark
    pub lamp_day: f32,
    pub lamp_night: f32,
    /// how far shadows reach, and where the first (sharpest) cascade ends, metres
    pub shadow_far: f32,
    pub shadow_near: f32,
    /// sky light on surfaces (1 = physical)
    pub env: f32,
    /// flat fill light, as a fraction of white after exposure
    pub ambient: f32,
    pub ssao: f32,
    pub taa: f32,
    /// car paint and glass: roughness, reflectance and clear coat
    pub gloss_rough: f32,
    pub gloss_refl: f32,
    pub gloss_coat: f32,
    /// moonlight, lux (far more than the real thing: this is film night)
    pub moon: f32,
    /// the Blender-built models' normal and roughness/metallic maps (0 = colour only, as before
    /// there were any), their red channel bound as ambient occlusion, and a green flip of the
    /// normal maps (`nflip`: the shipped ones, `nflip_gen`: the generated ones), for checking
    pub maps: f32,
    pub ao: f32,
    pub nflip: f32,
    pub nflip_gen: f32,
    /// car paint: what the roughness map of the pigment is multiplied by, the lacquer's strength
    /// and roughness, and how far metallic flakes tilt
    pub paint_rough: f32,
    pub paint_coat: f32,
    pub coat_rough: f32,
    pub flake: f32,
    /// how much of the paint's roughness-map variation shows under the lacquer, and how strongly
    /// lacquer and glass mirror a stand-in town below the skyline (0 = the sky alone)
    pub paint_var: f32,
    pub skyline: f32,
    /// car windows: roughness, and how much of what is behind them the tint hides
    pub glass_rough: f32,
    pub glass_tint: f32,
    /// specular reflectance of the generated surfaces (0.5 = the 4% of most real materials)
    pub ground_refl: f32,
    /// roughness multipliers for single generated textures: `gfx r<texture id> <value>`
    pub rough: std::collections::HashMap<usize, f32>,
}

impl Default for Tune {
    fn default() -> Self {
        Tune { ev: 0.0, mist: 0.7, mist_h: 220.0, bloom: 0.16, glow: 0.9, window_day: 0.7, window_night: 6.0, lamp_day: 0.5, lamp_night: 20.0, shadow_far: 240.0, shadow_near: 14.0, env: 1.0, ambient: 0.012, ssao: 1.0, taa: 1.0, gloss_rough: 0.42, gloss_refl: 0.4, gloss_coat: 0.0, moon: 60.0, maps: 1.0, ao: 0.0, nflip: 0.0, nflip_gen: 0.0, paint_rough: 0.75, paint_coat: 1.0, coat_rough: 0.06, flake: 0.1, paint_var: 0.35, skyline: 1.0, glass_rough: 0.04, glass_tint: 0.4, ground_refl: 0.5, rough: Default::default() }
    }
}

impl Tune {
    pub fn set(&mut self, name: &str, v: f32) {
        match name {
            "ev" => self.ev = v,
            "mist" => self.mist = v,
            "mist_h" => self.mist_h = v,
            "bloom" => self.bloom = v,
            "glow" => self.glow = v,
            "window_day" => self.window_day = v,
            "window_night" => self.window_night = v,
            "lamp_day" => self.lamp_day = v,
            "lamp_night" => self.lamp_night = v,
            "shadow_far" => self.shadow_far = v,
            "shadow_near" => self.shadow_near = v,
            "env" => self.env = v,
            "ambient" => self.ambient = v,
            "ssao" => self.ssao = v,
            "taa" => self.taa = v,
            "gloss_rough" => self.gloss_rough = v,
            "gloss_refl" => self.gloss_refl = v,
            "gloss_coat" => self.gloss_coat = v,
            "moon" => self.moon = v,
            "maps" => self.maps = v,
            "ao" => self.ao = v,
            "nflip" => self.nflip = v,
            "nflip_gen" => self.nflip_gen = v,
            "paint_rough" => self.paint_rough = v,
            "paint_coat" => self.paint_coat = v,
            "coat_rough" => self.coat_rough = v,
            "flake" => self.flake = v,
            "paint_var" => self.paint_var = v,
            "skyline" => self.skyline = v,
            "glass_rough" => self.glass_rough = v,
            "glass_tint" => self.glass_tint = v,
            "ground_refl" => self.ground_refl = v,
            _ if name.strip_prefix('r').is_some_and(|t| t.parse::<usize>().is_ok()) => {
                self.rough.insert(name[1..].parse().unwrap_or(0), v);
            }
            _ => warn!("gfx: no setting called {name}"),
        }
    }
}

#[derive(Resource)]
pub struct Sky {
    medium: Handle<ScatteringMedium>,
    /// what the scene was last set up for, so assets are only touched when something changed
    applied: Option<(Tune, f32)>,
    mist_applied: f32,
}

#[derive(Component)]
pub struct Sun;
#[derive(Component)]
pub struct Moon;

fn smooth(x: f32, a: f32, b: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Earth's air with a layer of mist on the ground: `beta` is its scattering per metre.
fn medium(beta: f32, height: f32) -> ScatteringMedium {
    let mut m = ScatteringMedium::earth(1024, 256);
    m.terms.push(ScatteringTerm {
        absorption: Vec3::splat(beta * 0.06),
        scattering: Vec3::new(0.96, 0.98, 1.0) * beta,
        // the atmosphere is 100 km deep; the falloff is a fraction of that
        falloff: Falloff::Exponential { scale: height / 100_000.0 },
        phase: PhaseFunction::Mie { asymmetry: 0.65 },
    });
    m
}

/// Mist per metre for an hour: thick at dawn, burnt off by noon, gathering again in the evening.
fn mist_at(hour: f32, tune: &Tune) -> f32 {
    let off_noon = ((hour - 13.0).abs() / 7.0).clamp(0.0, 1.0);
    tune.mist * 1e-3 * (1.0 + 1.6 * off_noon * off_noon)
}

pub fn setup(mut commands: Commands, mut mediums: ResMut<Assets<ScatteringMedium>>) {
    let tune = Tune::default();
    let mist = mist_at(chore_core::app::DEFAULT_HOUR, &tune);
    let handle = mediums.add(medium(mist, tune.mist_h));
    commands.spawn(Atmosphere::earth(handle.clone()));
    commands.insert_resource(Sky { medium: handle, applied: None, mist_applied: mist });
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.insert_resource(ClearColor(Color::BLACK));
    commands.spawn((
        // raw sunlight: the atmosphere filters it on the way down, so it reddens and fades by itself
        DirectionalLight { illuminance: lux::RAW_SUNLIGHT, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, minimum_distance: 0.3, first_cascade_far_bound: tune.shadow_near, maximum_distance: tune.shadow_far, overlap_proportion: 0.15 }.build(),
        SunDisk::EARTH,
        Transform::default(),
        Sun,
    ));
    // high in the south all night; no shadows of its own
    commands.spawn((
        DirectionalLight { illuminance: 0.0, color: Color::srgb(0.62, 0.74, 1.0), shadow_maps_enabled: false, ..default() },
        Transform::default().looking_to(Vec3::new(0.35, -0.8, -0.5), Vec3::Y),
        Moon,
    ));
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: 58.0f32.to_radians(), near: 0.3, far: 2400.0, ..default() }),
        Transform::from_xyz(0.0, 30.0, 0.0),
        // the far distance matters more than the first metres: spend the froxels on 6 km
        AtmosphereSettings { aerial_view_lut_max_distance: 6000.0, ..default() },
        AtmosphereEnvironmentMapLight::default(),
        Exposure { ev100: 13.0 },
        Tonemapping::AcesFitted,
        Bloom { intensity: tune.bloom, ..Bloom::NATURAL },
        Msaa::Off,
        TemporalAntiAliasing::default(),
        ScreenSpaceAmbientOcclusion::default(),
    ));
    commands.insert_resource(tune);
}

/// Sets sun, exposure, mist, shadows and emission for the hour. Cheap when nothing changed.
#[allow(clippy::too_many_arguments)]
pub fn apply(
    hour: f32,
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
    if sky.applied.as_ref().is_some_and(|(t, h)| t == tune && *h == hour) {
        return;
    }
    let fresh = sky.applied.is_none();
    let tune_changed = sky.applied.as_ref().is_none_or(|(t, _)| t != tune);
    sky.applied = Some((tune.clone(), hour));

    let s = chore_core::app::sun_at(hour);
    let el = s[1].clamp(-1.0, 1.0).asin().to_degrees();
    // once the sun is under the horizon nothing on the ground should catch it, and the afterglow goes
    let up = smooth(el, -7.0, -0.5);
    for mut m in moon.iter_mut() {
        m.illuminance = tune.moon * (1.0 - smooth(el, -9.0, -3.0));
    }
    for (e, mut t, mut light) in sun.iter_mut() {
        *t = Transform::default().looking_to(-Vec3::new(s[0], s[1], s[2]), Vec3::Y);
        light.illuminance = lux::RAW_SUNLIGHT * up * up;
        light.shadow_maps_enabled = el > -1.0;
        if tune_changed && !fresh {
            commands.entity(e).insert(CascadeShadowConfigBuilder { num_cascades: 4, minimum_distance: 0.3, first_cascade_far_bound: tune.shadow_near, maximum_distance: tune.shadow_far, overlap_proportion: 0.15 }.build());
        }
    }
    // exposure follows the light the way an eye does: wide open at night, stopped down at noon
    let ev = 4.5 + 3.3 * smooth(el, -14.0, -3.0) + 4.2 * smooth(el, -5.0, 5.0) + 0.6 * smooth(el, 5.0, 40.0) + tune.ev;
    let dark = 1.0 - smooth(el, -5.0, 9.0);
    for (e, mut x, mut bloom, mut env) in cam.iter_mut() {
        x.ev100 = ev;
        bloom.intensity = tune.bloom + 0.08 * dark;
        env.intensity = tune.env;
        if tune_changed && !fresh {
            let mut c = commands.entity(e);
            if tune.ssao > 0.5 { c.insert(ScreenSpaceAmbientOcclusion::default()); } else { c.remove::<ScreenSpaceAmbientOcclusion>(); }
            if tune.taa > 0.5 { c.insert(TemporalAntiAliasing::default()); } else { c.remove::<TemporalAntiAliasing>(); }
        }
    }
    // a little cool fill, so the far side of things and moonless nights are never plain black
    *ambient = GlobalAmbientLight { color: Color::srgb(0.62, 0.72, 1.0), brightness: (tune.ambient + 0.10 * dark) * 1.2 * 2f32.powf(ev), ..default() };

    let mist = mist_at(hour, tune);
    if (mist - sky.mist_applied).abs() > mist * 0.02 || tune_changed {
        sky.mist_applied = mist;
        if let Some(mut m) = mediums.get_mut(&sky.medium) {
            *m = medium(mist, tune.mist_h);
        }
    }

    let set = |materials: &mut Assets<StandardMaterial>, h: &Handle<StandardMaterial>, k: f32| {
        if let Some(mut m) = materials.get_mut(h) {
            m.emissive = LinearRgba::rgb(k, k, k);
        }
    };
    set(materials, &mats.glow, tune.glow);
    if let Some(mut m) = materials.get_mut(&mats.gloss) {
        m.perceptual_roughness = tune.gloss_rough;
        m.reflectance = tune.gloss_refl;
        m.clearcoat = tune.gloss_coat;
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
