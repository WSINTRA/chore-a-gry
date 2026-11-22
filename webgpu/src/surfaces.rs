//! The two materials that are more than the standard one because of the weather: ground that
//! can be wet and mirrors the scene (`ground.wesl`), and foliage that moves in the wind and lets
//! the sun through (`leaf.wesl`, `leaf_prepass.wesl`). Both are Bevy's physically based material
//! with an extension, made here from the plain materials `mats.rs` builds, and kept in step with
//! the renderer settings (`gfx wet`, `gfx wind`, ...).
//!
//! At low quality (`?quality=low`) neither exists: roads only darken and gloss with the
//! wetness, and trees stand still.
use crate::mats::Mats;
use crate::sky::Tune;
use crate::{Feed, Quality};
use bevy::{
    asset::embedded_asset,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    pbr::{ExtendedMaterial, MaterialExtension, ScreenSpaceTransmission},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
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

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Leaf {
    /// x: time, y: time a frame ago, z: wind strength, w: light through the leaves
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
    matches!(t, tex::T_TARMAC | tex::T_PAVE | tex::T_COBBLE | tex::T_CONCRETE)
}

/// The extended materials, by the texture id they stand in for.
#[derive(Resource, Default)]
pub struct Surfaces {
    pub ground: HashMap<usize, Handle<Ground>>,
    /// trees and hedge sprays
    pub trees: Option<Handle<Foliage>>,
    /// grass tufts and flowers (`grass.rs` gives it its texture)
    pub grass: Option<Handle<Foliage>>,
    made: bool,
    tuned: Option<Tune>,
    last_time: f32,
}

/// Which way the wind blows (x, z): off the sea.
const WIND: Vec2 = Vec2::new(-0.83, 0.56);
/// Grass tufts sink into the ground between these distances from the camera.
pub const GRASS_FADE: (f32, f32) = (26.0, 40.0);

fn wet_of(tune: &Tune) -> Wet {
    Wet { params: Vec4::new(tune.wet.clamp(0.0, 1.0), tune.puddles, if tune.ssr > 0.5 { 1.0 } else { 0.0 }, tune.rain.clamp(0.0, 1.0)), more: Vec4::new(tune.ssr_steps.clamp(4.0, 64.0), tune.ssr_thick, tune.ssr_reach, 0.0) }
}

fn leaf_of(tune: &Tune, time: f32, before: f32) -> Leaf {
    Leaf { params: Vec4::new(time, before, tune.wind, tune.leaf_glow), wind: Vec4::new(WIND.x, WIND.y, GRASS_FADE.0, GRASS_FADE.1) }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "ground.wesl");
    embedded_asset!(app, "leaf.wesl");
    embedded_asset!(app, "leaf_prepass.wesl");
    app.add_plugins((MaterialPlugin::<Ground>::default(), MaterialPlugin::<Foliage>::default()));
    app.init_resource::<Surfaces>();
}

/// The speck in front of the camera whose only job is to be drawn in the pass that reads the
/// screen: Bevy copies the opaque scene for that pass only when something is in it, and the
/// copy is what wet ground mirrors a frame later.
#[derive(Component)]
pub struct Speck;

pub fn setup(mut commands: Commands, q: Res<Quality>, mut mats: ResMut<Mats>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, cam: Query<Entity, With<Camera3d>>) {
    mats.plain_wet = !q.high;
    if !q.high {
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
    mut speck: Query<&mut Transform, With<Speck>>,
) {
    for mut t in &mut speck {
        *t = Transform::from_translation(feed.cam + feed.fwd * 2.0).looking_to(feed.fwd, Vec3::Y);
    }
    if !q.high || !mats.loaded {
        return;
    }
    let s = &mut *s;
    if !s.made {
        s.made = true;
        for t in (0..tex::T_COUNT).filter(|t| is_ground(*t)) {
            if let Some(base) = materials.get(&mats.tex[t]) {
                s.ground.insert(t, grounds.add(Ground { base: base.clone(), extension: wet_of(&tune) }));
            }
        }
        if let Some(base) = materials.get(&mats.tex[tex::T_TREES]) {
            s.trees = Some(leaves.add(Foliage { base: tree_base(base), extension: leaf_of(&tune, feed.time, feed.time) }));
        }
        mats.ground = s.ground.clone();
        mats.trees = s.trees.clone();
        s.tuned = Some(tune.clone());
    }
    if s.tuned.as_ref() != Some(&*tune) {
        s.tuned = Some(tune.clone());
        for (t, h) in &s.ground {
            if let (Some(mut g), Some(base)) = (grounds.get_mut(h), materials.get(&mats.tex[*t])) {
                g.base = base.clone();
                g.extension = wet_of(&tune);
            }
        }
        if let (Some(mut l), Some(base)) = (s.trees.as_ref().and_then(|h| leaves.get_mut(h)), materials.get(&mats.tex[tex::T_TREES])) {
            l.base = tree_base(base);
        }
    }
    // the wind needs the time, every frame (two small uniform buffers)
    for h in s.trees.iter().chain(s.grass.iter()) {
        if let Some(mut l) = leaves.get_mut(h) {
            l.extension = leaf_of(&tune, feed.time, s.last_time);
        }
    }
    s.last_time = feed.time;
}

/// The trees' plain material, with light let through the leaves from behind.
fn tree_base(base: &StandardMaterial) -> StandardMaterial {
    StandardMaterial { diffuse_transmission: 0.3, ..base.clone() }
}
