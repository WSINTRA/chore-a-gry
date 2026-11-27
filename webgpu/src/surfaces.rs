//! The materials that are more than the standard one because of the weather: ground that can be
//! wet and mirrors the scene (`ground.wesl`), foliage that moves in the wind and lets the sun
//! through (`leaf.wesl`, `leaf_prepass.wesl`), and open water (`water.rs`, `water.wesl`). They
//! are Bevy's physically based material with an extension, made here from the plain materials
//! `mats.rs` builds, and kept in step with the renderer settings (`gfx wet`, `gfx wind`, ...)
//! and, for the water's haze, the hour. Wet ground and water share `reflect.wesl`.
//!
//! When the page started on the low preset (`quality.rs`: `Quality::boot`, so a change in the
//! menu shows here only after a reload) none exists: roads only darken and gloss with the
//! wetness, trees and grass stand still, and water is a plain material in its colour.
use crate::mats::Mats;
use crate::sky::Tune;
use crate::{Feed, Level, Quality};
use bevy::{
    asset::embedded_asset,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    pbr::{ExtendedMaterial, MaterialExtension, ScreenSpaceTransmission},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use crate::water::{self, WaterMat};
use chore_core::gfx::WaterKind;
use chore_core::tex;
use std::collections::HashMap;

pub type Ground = ExtendedMaterial<StandardMaterial, Wet>;
pub type Foliage = ExtendedMaterial<StandardMaterial, Leaf>;

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Wet {
    /// x: wetness 0..1, y: how readily puddles form, z: 1 = mirror the scene, w: rain 0..1
    #[uniform(100)]
    pub params: Vec4,
    /// x: steps of the reflection march, y: thickness of things in the depth buffer (m),
    /// z: reach of the march (m)
    #[uniform(100)]
    pub more: Vec4,
}

impl MaterialExtension for Wet {
    fn fragment_shader() -> ShaderRef {
        "embedded://chore_client/ground.wesl".into()
    }
}

/// Set once and when the settings change: the wind's time is Bevy's own (`globals.time` in the
/// shaders), since a material changed every frame is made again by Bevy every frame, with new
/// uniform buffers and a new bind group (performance.md, PF19: six buffers a frame for the three
/// foliage materials).
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default, PartialEq)]
pub struct Leaf {
    /// x, y: unused, z: wind strength, w: light through the leaves
    #[uniform(100)]
    pub params: Vec4,
    /// xy: wind direction (x, z), zw: grass sinks away between these distances
    #[uniform(100)]
    pub wind: Vec4,
}

impl MaterialExtension for Leaf {
    fn vertex_shader() -> ShaderRef {
        "embedded://chore_client/leaf.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://chore_client/leaf.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://chore_client/leaf_prepass.wesl".into()
    }
}

/// The textures that are ground to stand water on: roads, pavements, yards, setts.
pub fn is_ground(t: usize) -> bool {
    tex::traits(t).ground
}

/// The open country drawn by the same shader (`ground.wesl`, `country`): its small repeat laid
/// twice, drifted and turned, and varied over tens of metres (V46). Its mode (`Wet::more.w`):
/// 1 the heather moor, 2 a crop in rows, 3 meadow; 0 for anything else.
pub fn country_mode(t: usize) -> f32 {
    tex::traits(t).country as f32
}

/// The extended materials, by the texture id they stand in for.
#[derive(Resource, Default)]
pub struct Surfaces {
    pub ground: HashMap<usize, Handle<Ground>>,
    /// trees (and the garden hedges' sprays)
    pub trees: Option<Handle<Foliage>>,
    /// the field hedges (`tex/hedge.rs`): their sprays sway, gently, their bodies stand still
    pub hedges: Option<Handle<Foliage>>,
    /// grass tufts and flowers (`grass.rs` gives it its texture)
    pub grass: Option<Handle<Foliage>>,
    /// open water by kind, and the haze per metre it was last made for
    pub water: HashMap<WaterKind, Handle<WaterMat>>,
    haze: f32,
    /// the module both wet ground and water import (kept so that it stays loaded)
    reflect: Option<Handle<Shader>>,
    made: bool,
    tuned: Option<Tune>,
}

/// Which way the wind blows (x, z): off the sea.
const WIND: Vec2 = Vec2::new(-0.83, 0.56);
/// Grass tufts sink into the ground between these distances from the camera.
pub const GRASS_FADE: (f32, f32) = (26.0, 40.0);

/// How thick things in the depth buffer are taken to be for wet ground, as a part of `ssr_thick`
/// (open water takes three times it): thin, so that a ray skimming the road that passes behind
/// a kerb, a car or a lamp column is not taken to meet it (the dark smears along the kerbs).
const GROUND_THICK: f32 = 0.33;

fn wet_of(tune: &Tune, t: usize) -> Wet {
    Wet { params: Vec4::new(tune.wet.clamp(0.0, 1.0), tune.puddles, if tune.ssr > 0.5 { 1.0 } else { 0.0 }, tune.rain.clamp(0.0, 1.0)), more: Vec4::new(tune.ssr_steps.clamp(4.0, 64.0), tune.ssr_thick * GROUND_THICK, tune.ssr_reach, country_mode(t)) }
}

fn leaf_of(tune: &Tune) -> Leaf {
    Leaf { params: Vec4::new(0.0, 0.0, tune.wind, tune.leaf_glow), wind: Vec4::new(WIND.x, WIND.y, GRASS_FADE.0, GRASS_FADE.1) }
}

/// How much a hedge's sprays move to a tree's: a hedge is low, dense and out of the worst of it.
const HEDGE_SWAY: f32 = 0.45;

fn hedge_leaf_of(tune: &Tune) -> Leaf {
    let mut l = leaf_of(tune);
    l.params.z *= HEDGE_SWAY;
    // (less light through a hedge than through a crown: it is thick)
    l.params.w *= 0.6;
    l
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "reflect.wesl");
    embedded_asset!(app, "water.wesl");
    embedded_asset!(app, "ground.wesl");
    embedded_asset!(app, "leaf.wesl");
    embedded_asset!(app, "leaf_prepass.wesl");
    app.add_plugins((MaterialPlugin::<Ground>::default(), MaterialPlugin::<Foliage>::default(), MaterialPlugin::<WaterMat>::default()));
    app.init_resource::<Surfaces>();
}

/// The speck in front of the camera whose only job is to be drawn in the pass that reads the
/// screen: Bevy copies the opaque scene for that pass only when something is in it, and the
/// copy is what wet ground mirrors a frame later.
#[derive(Component)]
pub struct Speck;

#[allow(clippy::too_many_arguments)]
pub fn setup(mut commands: Commands, q: Res<Quality>, mut mats: ResMut<Mats>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, cam: Query<Entity, With<Camera3d>>, assets: Res<AssetServer>, mut s: ResMut<Surfaces>) {
    mats.plain_wet = q.boot == Level::Low;
    s.reflect = Some(assets.load("embedded://chore_client/reflect.wesl"));
    if q.boot == Level::Low {
        return;
    }
    for e in &cam {
        commands.entity(e).insert(ScreenSpaceTransmission { steps: 1, ..default() });
    }
    commands.spawn((
        Mesh3d(meshes.add(Triangle3d::new(Vec3::ZERO, Vec3::new(1e-4, 0.0, 0.0), Vec3::new(0.0, 1e-4, 0.0)))),
        MeshMaterial3d(materials.add(StandardMaterial { specular_transmission: 1.0, unlit: true, ..default() })),
        Transform::default(),
        NotShadowCaster,
        NoFrustumCulling,
        Speck,
    ));
}

/// Makes the extended materials once the plain ones exist, and keeps them (and the speck) up to
/// date. Runs before the scene is mirrored, so the first map cell already gets them.
#[allow(clippy::too_many_arguments)]
pub fn update(
    feed: Res<Feed>,
    tune: Res<Tune>,
    q: Res<Quality>,
    mut mats: ResMut<Mats>,
    mut s: ResMut<Surfaces>,
    materials: Res<Assets<StandardMaterial>>,
    mut grounds: ResMut<Assets<Ground>>,
    mut leaves: ResMut<Assets<Foliage>>,
    mut waters: ResMut<Assets<WaterMat>>,
    mut speck: Query<&mut Transform, With<Speck>>,
) {
    for mut t in &mut speck {
        *t = Transform::from_translation(feed.cam + feed.fwd * 2.0).looking_to(feed.fwd, Vec3::Y);
    }
    if q.boot == Level::Low || !mats.loaded {
        return;
    }
    let s = &mut *s;
    if !s.made {
        s.made = true;
        for t in (0..tex::T_COUNT).filter(|t| is_ground(*t) || country_mode(*t) > 0.0) {
            if let Some(base) = materials.get(&mats.tex[t]) {
                s.ground.insert(t, grounds.add(Ground { base: base.clone(), extension: wet_of(&tune, t) }));
            }
        }
        if let Some(base) = materials.get(&mats.tex[tex::T_TREES]) {
            s.trees = Some(leaves.add(Foliage { base: tree_base(base), extension: leaf_of(&tune) }));
        }
        s.haze = crate::sky::water_haze(feed.hour, &tune);
        for k in WaterKind::ALL {
            s.water.insert(k, waters.add(water::material(k, &tune, s.haze)));
        }
        if let Some(base) = materials.get(&mats.tex[tex::T_HEDGEROW]) {
            s.hedges = Some(leaves.add(Foliage { base: hedge_base(base), extension: hedge_leaf_of(&tune) }));
        }
        mats.ground = s.ground.clone();
        mats.trees = s.trees.clone();
        mats.hedges = s.hedges.clone();
        mats.water = s.water.clone();
        s.tuned = Some(tune.clone());
    }
    // the water's haze follows the hour (and the settings)
    let haze = crate::sky::water_haze(feed.hour, &tune);
    if s.tuned.as_ref() != Some(&*tune) || (haze - s.haze).abs() > s.haze * 0.03 + 1e-7 {
        s.haze = haze;
        for (k, h) in &s.water {
            if let Some(mut m) = waters.get_mut(h) {
                *m = water::material(*k, &tune, haze);
            }
        }
    }
    if s.tuned.as_ref() != Some(&*tune) {
        s.tuned = Some(tune.clone());
        for (t, h) in &s.ground {
            if let (Some(mut g), Some(base)) = (grounds.get_mut(h), materials.get(&mats.tex[*t])) {
                g.base = base.clone();
                g.extension = wet_of(&tune, *t);
            }
        }
        if let (Some(mut l), Some(base)) = (s.trees.as_ref().and_then(|h| leaves.get_mut(h)), materials.get(&mats.tex[tex::T_TREES])) {
            l.base = tree_base(base);
        }
        if let (Some(mut l), Some(base)) = (s.hedges.as_ref().and_then(|h| leaves.get_mut(h)), materials.get(&mats.tex[tex::T_HEDGEROW])) {
            l.base = hedge_base(base);
        }
    }
    // the wind's strength and the light through the leaves, when they change (and the grass's
    // material once `grass.rs` has made it); touched only then (see `Leaf`)
    let set = |leaves: &mut Assets<Foliage>, h: &Handle<Foliage>, want: Leaf| {
        if leaves.get(h).is_some_and(|l| l.extension != want) {
            if let Some(mut l) = leaves.get_mut(h) {
                l.extension = want;
            }
        }
    };
    for h in s.trees.iter().chain(s.grass.iter()) {
        set(&mut leaves, h, leaf_of(&tune));
    }
    if let Some(h) = &s.hedges {
        set(&mut leaves, h, hedge_leaf_of(&tune));
    }
}

/// The field hedges' plain material: a little light through the sprays, and a dull sheen. (The
/// sprays that stood on the old box hedges were the trees' leaves, glossy (their roughness map
/// is about 0.46) and lit with a normal straight up, so seen low across the top they mirrored the
/// sky: a row of bluish-grey tufts. These are matt, their normals out of the hedge.)
fn hedge_base(base: &StandardMaterial) -> StandardMaterial {
    StandardMaterial { diffuse_transmission: 0.15, reflectance: 0.25, ..base.clone() }
}

/// The trees' plain material, with light let through the leaves from behind.
fn tree_base(base: &StandardMaterial) -> StandardMaterial {
    StandardMaterial { diffuse_transmission: 0.3, ..base.clone() }
}
