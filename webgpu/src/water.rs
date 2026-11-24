//! Open water (`gfx::Mat::Water`): the becks, the harbour and the sea. At high quality an
//! extension of the physically based material that is drawn after the opaque pass and blended
//! over the bed (`water.wesl`: depth, colour by depth, the edge, foam, ripples, rain rings,
//! reflections of the scene, haze); at low quality (and until it is made) a plain opaque
//! material in the water's colour (`plain`).
use crate::sky::Tune;
use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use chore_core::gfx::WaterKind;

pub type WaterMat = ExtendedMaterial<StandardMaterial, Ripple>;

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Ripple {
    /// rgb: colour of the water's body (linear), a: how much light it takes out per metre
    #[uniform(100)]
    pub body: Vec4,
    /// x: tilt of the ripples, y: how fast they drift (m/s), z: foam at the edge, w: 1 = mirror
    /// the scene
    #[uniform(100)]
    pub look: Vec4,
    /// x: wetness, y: rain falling, z: haze per metre, w: 1 = the mesh carries the way it runs
    #[uniform(100)]
    pub weather: Vec4,
    /// x: steps of the reflection march, y: thickness (m), z: reach (m), w: 1 = surf (the sea)
    #[uniform(100)]
    pub march: Vec4,
}

impl MaterialExtension for Ripple {
    fn fragment_shader() -> ShaderRef {
        "embedded://chore_client/water.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// What each kind of water looks like: (the colour of its body, linear; how much light it takes
/// out per metre; tilt of the ripples; how fast they drift; foam at the edge).
pub fn kind(k: WaterKind) -> ([f32; 3], f32, f32, f32, f32) {
    match k {
        // peat-stained moor water: brown-black, clear only in the shallows
        WaterKind::Beck => ([0.030, 0.019, 0.009], 3.0, 0.06, 0.45, 0.55),
        // the harbour and the Tees: murky grey-green
        WaterKind::Harbour => ([0.020, 0.032, 0.028], 1.6, 0.07, 0.22, 0.3),
        // the North Sea: grey-green, a little bluer, livelier, murky with sand off the beach
        WaterKind::Sea => ([0.018, 0.033, 0.038], 2.2, 0.10, 0.35, 0.8),
    }
}

/// The same colours for a material that does not see through (low quality, and the other
/// client's choice of colours: `game/src/backend.rs`): what the water looks like as a whole over
/// its usual depth, in sRGB.
pub fn plain_colour(k: WaterKind) -> Color {
    match k {
        WaterKind::Beck => Color::srgb_u8(0x2a, 0x22, 0x17),
        WaterKind::Harbour => Color::srgb_u8(0x2e, 0x3b, 0x36),
        WaterKind::Sea => Color::srgb_u8(0x2c, 0x42, 0x48),
    }
}

/// The plain material: the colour, very smooth (a little less than the real thing, which knows
/// how much its ripples spread a highlight), the water texture's ripples for relief.
pub fn plain(k: WaterKind, tex: &StandardMaterial) -> StandardMaterial {
    StandardMaterial {
        base_color: plain_colour(k),
        base_color_texture: None,
        normal_map_texture: tex.normal_map_texture.clone(),
        metallic_roughness_texture: None,
        perceptual_roughness: 0.08,
        reflectance: 0.354,
        ..default()
    }
}

/// The see-through material for a kind of water, for the renderer's settings and the haze per
/// metre at this hour.
pub fn material(k: WaterKind, tune: &Tune, haze: f32) -> WaterMat {
    let (body, absorb, tilt, speed, foam) = kind(k);
    WaterMat {
        base: StandardMaterial { base_color: Color::WHITE, alpha_mode: AlphaMode::Premultiplied, perceptual_roughness: 0.04, reflectance: 0.354, ..default() },
        extension: Ripple {
            body: Vec4::new(body[0], body[1], body[2], absorb),
            look: Vec4::new(tilt, speed, foam, if tune.ssr > 0.5 { 1.0 } else { 0.0 }),
            weather: Vec4::new(tune.wet.clamp(0.0, 1.0), tune.rain.clamp(0.0, 1.0), haze, if k == WaterKind::Beck { 1.0 } else { 0.0 }),
            // open water mirrors the far side of the harbour: a longer march than the wet
            // road's, and far things taken as thicker
            march: Vec4::new((tune.ssr_steps * 1.7).clamp(4.0, 64.0), tune.ssr_thick * 3.0, tune.ssr_reach * 7.0, if k == WaterKind::Sea { 1.0 } else { 0.0 }),
        },
    }
}
