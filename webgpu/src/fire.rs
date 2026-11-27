//! Fire, smoke, embers, sparks and the rest (`chore_core::fx`, listed every frame as
//! `gfx::Scene::sprites`), drawn as camera-facing quads by `fire.wesl`: one mesh rebuilt every
//! frame, sorted back to front, blended with premultiplied alpha, so flames add light (alpha 0)
//! while smoke covers what is behind it, in the right order whatever is in front of what.
//!
//! - Flames are sheets standing along their axis with a flame drawn in the shader from a noise
//!   texture scrolled upwards: a white-yellow core bright enough for bloom (HDR, independent of
//!   the exposure, like every glowing thing here), orange and red towards the edges, sooty dark
//!   tips that lick up and break off.
//! - Smoke is lit: by the sun through the atmosphere (shading round the puff, light through it
//!   when it is between the sun and the eye), by the sky's light from the environment map, and
//!   from below by the fires near it (`Sprite::glow`), which is what makes a column orange at its
//!   foot after dark. Its edges are eroded by noise that turns as the puff turns, and it fades
//!   where it meets the ground or a car (depth from the prepass), so there are no hard lines.
//! - Embers and sparks are kept at least a pixel or so wide, dimmed to match, so they twinkle
//!   at a distance instead of vanishing.
//! - Soot on the ground is a flat dark quad, drawn first.
//! - Hot air over the flames (`heat.wesl`, high quality only) bends the opaque scene behind it.
//!
//! Every number that decides the look can be changed with `gfx <name> <value>` (`FireTune`).
use crate::{Feed, Quality};
use bevy::{
    asset::{embedded_asset, RenderAssetUsages},
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, PrimitiveTopology, RenderPipelineDescriptor, SpecializedMeshPipelineError, VertexFormat},
    shader::ShaderRef,
};
use chore_core::gfx::{Sprite, SpriteKind};

/// The settings of the fire and smoke shading (`gfx <name> <value>`). The simulation's own
/// (how much smoke, how big, the wind) are the core's: `gfx fx_<name>` (`chore_core::fx::Tune`).
#[derive(Resource, Clone, PartialEq)]
pub struct FireTune {
    /// brightness of flames, embers and sparks (screen units, like the other glowing things) by
    /// day and after dark
    pub flame: f32,
    pub flame_night: f32,
    /// sunlight and sky light on smoke (1 = physical), and fire light on smoke from below
    pub smoke_lit: f32,
    pub smoke_glow: f32,
    /// opacity of smoke (multiple)
    pub smoke_alpha: f32,
    /// how far (m) smoke and flames fade into whatever they meet (0 = hard edges)
    pub soft: f32,
    /// hot air over the flames bends the view (0 = off; high quality only)
    pub heat: f32,
    /// brightness of embers (multiple of `flame`)
    pub ember: f32,
    /// strength of a car fire's light (Bevy lumens; `chore_core::fx` gives its power and
    /// flicker), and 1 to let the nearest fire throw shadows
    pub light_lm: f32,
    pub light_shadow: f32,
}

impl Default for FireTune {
    fn default() -> Self {
        FireTune { flame: 3.0, flame_night: 1.4, smoke_lit: 1.0, smoke_glow: 1.0, smoke_alpha: 1.0, soft: 0.7, heat: 1.0, ember: 1.5, light_lm: 180000.0, light_shadow: 0.0 }
    }
}

impl FireTune {
    /// Takes `gfx fire_<name>` and the like; false for a name that is not one of these.
    pub fn set(&mut self, name: &str, v: f32) -> bool {
        let f = match name {
            "flame" => &mut self.flame,
            "flame_night" => &mut self.flame_night,
            "smoke_lit" => &mut self.smoke_lit,
            "smoke_glow" => &mut self.smoke_glow,
            "smoke_alpha" => &mut self.smoke_alpha,
            "soft" => &mut self.soft,
            "heat" => &mut self.heat,
            "ember" => &mut self.ember,
            "fire_lm" => &mut self.light_lm,
            "fire_shadow" => &mut self.light_shadow,
            _ => return false,
        };
        *f = v;
        true
    }
}

/// x, y, z: the axis (half length, world), w: half width
const A_AXIS: MeshVertexAttribute = MeshVertexAttribute::new("FxAxis", 0x6c1f_a001, VertexFormat::Float32x4);
/// x, y: the corner (-1..1), z: turn about the line of sight, w: seed
const A_CORNER: MeshVertexAttribute = MeshVertexAttribute::new("FxCorner", 0x6c1f_a002, VertexFormat::Float32x4);
/// x: kind, y: age, z, w: unused
const A_KIND: MeshVertexAttribute = MeshVertexAttribute::new("FxKind", 0x6c1f_a003, VertexFormat::Float32x4);
const A_TINT: MeshVertexAttribute = MeshVertexAttribute::new("FxTint", 0x6c1f_a004, VertexFormat::Float32x4);
const A_GLOW: MeshVertexAttribute = MeshVertexAttribute::new("FxGlow", 0x6c1f_a005, VertexFormat::Float32x4);

fn layout(layout: &MeshVertexBufferLayoutRef, descriptor: &mut RenderPipelineDescriptor) -> Result<(), SpecializedMeshPipelineError> {
    let l = layout.0.get_layout(&[
        Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
        A_AXIS.at_shader_location(1),
        A_CORNER.at_shader_location(2),
        A_KIND.at_shader_location(3),
        A_TINT.at_shader_location(4),
        A_GLOW.at_shader_location(5),
    ])?;
    descriptor.vertex.buffers = vec![l];
    Ok(())
}

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct FxMat {
    /// x: unused (the shaders take Bevy's `globals.time`), y: flame brightness, z: soft depth (m), w: smoke lighting
    #[uniform(0)]
    pub a: Vec4,
    /// xyz: the wind's direction, w: fire light on smoke
    #[uniform(0)]
    pub b: Vec4,
    /// x: smoke opacity, y: heat shimmer, z: ember brightness, w: 0 by day .. 1 at night
    #[uniform(0)]
    pub c: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub noise: Handle<Image>,
}

impl Material for FxMat {
    fn vertex_shader() -> ShaderRef {
        "embedded://chore_client/fire.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://chore_client/fire.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(_: &MaterialPipeline, descriptor: &mut RenderPipelineDescriptor, l: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        layout(l, descriptor)
    }
}

/// Hot air: reads the opaque scene (`view_transmission_texture`) and bends it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct HeatMat {
    #[uniform(0)]
    pub a: Vec4,
    #[uniform(0)]
    pub b: Vec4,
    #[uniform(0)]
    pub c: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub noise: Handle<Image>,
}

impl Material for HeatMat {
    fn vertex_shader() -> ShaderRef {
        "embedded://chore_client/heat.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://chore_client/heat.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn reads_view_transmission_texture(&self) -> bool {
        true
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(_: &MaterialPipeline, descriptor: &mut RenderPipelineDescriptor, l: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        layout(l, descriptor)
    }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "fire.wesl");
    embedded_asset!(app, "heat.wesl");
    app.add_plugins((MaterialPlugin::<FxMat>::default(), MaterialPlugin::<HeatMat>::default()));
    app.init_resource::<FireTune>();
}

#[derive(Component)]
pub struct FxMesh {
    heat: bool,
}

#[derive(Resource)]
pub struct FxState {
    mesh: Handle<Mesh>,
    heat_mesh: Handle<Mesh>,
    mat: Handle<FxMat>,
    heat_mat: Handle<HeatMat>,
    /// scratch: the order sprites are drawn in
    order: Vec<(f32, u32)>,
    /// whether the meshes had anything in them last frame
    shown: (bool, bool),
}

/// A tileable noise texture: four octave bands of smooth value noise, one per channel (r the
/// broadest), for flames to lick and smoke to billow with.
fn noise_image() -> Image {
    const N: usize = 128;
    let lattice = |period: usize, salt: u32| -> Vec<f32> {
        (0..period * period)
            .map(|i| {
                let mut x = (i as u32).wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
                x ^= x >> 15;
                x = x.wrapping_mul(0x2c1b_3c6d);
                x ^= x >> 12;
                x = x.wrapping_mul(0x297a_2d39);
                x ^= x >> 15;
                (x >> 8) as f32 / 16_777_216.0
            })
            .collect()
    };
    let sample = |g: &[f32], period: usize, x: f32, y: f32| -> f32 {
        let (fx, fy) = (x * period as f32 / N as f32, y * period as f32 / N as f32);
        let (ix, iy) = (fx.floor() as usize, fy.floor() as usize);
        let (tx, ty) = (fx - fx.floor(), fy - fy.floor());
        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        let at = |a: usize, b: usize| g[(b % period) * period + (a % period)];
        let top = at(ix, iy) + (at(ix + 1, iy) - at(ix, iy)) * sx;
        let bot = at(ix, iy + 1) + (at(ix + 1, iy + 1) - at(ix, iy + 1)) * sx;
        top + (bot - top) * sy
    };
    let bands = [(4usize, 4usize), (8, 4), (16, 3), (2, 3)];
    let mut data = vec![0u8; N * N * 4];
    for (c, &(base, octaves)) in bands.iter().enumerate() {
        let grids: Vec<(usize, Vec<f32>)> = (0..octaves).map(|o| (base << o, lattice(base << o, (c * 16 + o) as u32 + 1))).collect();
        let mut vals = vec![0f32; N * N];
        for y in 0..N {
            for x in 0..N {
                let (mut v, mut amp, mut sum) = (0.0, 1.0, 0.0);
                for (p, g) in &grids {
                    v += sample(g, *p, x as f32, y as f32) * amp;
                    sum += amp;
                    amp *= 0.5;
                }
                vals[y * N + x] = v / sum;
            }
        }
        // stretch to the full range
        let (lo, hi) = vals.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(*v), a.1.max(*v)));
        for (i, v) in vals.iter().enumerate() {
            data[i * 4 + c] = (((v - lo) / (hi - lo).max(1e-4)) * 255.0).round() as u8;
        }
    }
    crate::mats::image(N as u32, N as u32, data, false, false)
}

fn empty_mesh() -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 4]);
    for a in [A_AXIS, A_CORNER, A_TINT, A_GLOW] {
        m.insert_attribute(a, vec![[0.0f32; 4]; 4]);
    }
    m.insert_attribute(A_KIND, vec![[-1.0f32, 0.0, 0.0, 0.0]; 4]);
    m.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
    m
}

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut images: ResMut<Assets<Image>>, mut mats: ResMut<Assets<FxMat>>, mut heats: ResMut<Assets<HeatMat>>) {
    let noise = images.add(noise_image());
    let mesh = meshes.add(empty_mesh());
    let heat_mesh = meshes.add(empty_mesh());
    let mat = mats.add(FxMat { a: Vec4::ZERO, b: Vec4::ZERO, c: Vec4::ZERO, noise: noise.clone() });
    let heat_mat = heats.add(HeatMat { a: Vec4::ZERO, b: Vec4::ZERO, c: Vec4::ZERO, noise });
    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowCaster, NoFrustumCulling, FxMesh { heat: false }));
    commands.spawn((Mesh3d(heat_mesh.clone()), MeshMaterial3d(heat_mat.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowCaster, NoFrustumCulling, FxMesh { heat: true }));
    commands.insert_resource(FxState { mesh, heat_mesh, mat, heat_mat, order: vec![], shown: (false, false) });
}

/// Writes the sprites of a frame into a mesh, in the order given.
fn build(sprites: &[Sprite], order: &[(f32, u32)]) -> Mesh {
    // room for a few more than needed, so the buffers are not remade for every puff
    let n = order.len().div_ceil(256) * 256;
    let (mut pos, mut axis, mut corner, mut kind, mut tint, mut glow) = (Vec::with_capacity(n * 4), Vec::with_capacity(n * 4), Vec::with_capacity(n * 4), Vec::with_capacity(n * 4), Vec::with_capacity(n * 4), Vec::with_capacity(n * 4));
    let mut idx: Vec<u32> = Vec::with_capacity(n * 6);
    for k in 0..n {
        let b = (k * 4) as u32;
        idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        let Some(s) = order.get(k).map(|o| &sprites[o.1 as usize]) else {
            // a spare quad: no size, nothing drawn
            for _ in 0..4 {
                pos.push([0.0f32; 3]);
                axis.push([0.0f32; 4]);
                corner.push([0.0f32; 4]);
                kind.push([-1.0f32, 0.0, 0.0, 0.0]);
                tint.push([0.0f32; 4]);
                glow.push([0.0f32; 4]);
            }
            continue;
        };
        for (cx, cy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            pos.push([s.pos.x, s.pos.y, s.pos.z]);
            axis.push([s.axis.x, s.axis.y, s.axis.z, s.size]);
            corner.push([cx, cy, s.rot, s.seed]);
            kind.push([s.kind as u8 as f32, s.age, 0.0, 0.0]);
            tint.push(s.color);
            glow.push(s.glow);
        }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(A_AXIS, axis);
    m.insert_attribute(A_CORNER, corner);
    m.insert_attribute(A_KIND, kind);
    m.insert_attribute(A_TINT, tint);
    m.insert_attribute(A_GLOW, glow);
    m.insert_indices(Indices::U32(idx));
    m
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    feed: Res<Feed>,
    tune: Res<FireTune>,
    q: Res<Quality>,
    mut st: ResMut<FxState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<FxMat>>,
    mut heats: ResMut<Assets<HeatMat>>,
    mut ents: Query<(&FxMesh, &mut Visibility)>,
) {
    let st = &mut *st;
    let sprites = &feed.sprites;
    let cam = feed.cam;
    let (mut any, mut any_heat) = (false, false);
    // back to front; soot on the ground before anything else
    st.order.clear();
    for (i, s) in sprites.iter().enumerate() {
        if s.kind == SpriteKind::Heat {
            continue;
        }
        let d = if s.kind == SpriteKind::Scorch { f32::MAX } else { (Vec3::new(s.pos.x, s.pos.y, s.pos.z) - cam).length_squared() };
        st.order.push((d, i as u32));
    }
    st.order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    if !st.order.is_empty() {
        any = true;
        let _ = meshes.insert(&st.mesh, build(sprites, &st.order));
    }
    if q.high() && tune.heat > 0.0 {
        st.order.clear();
        for (i, s) in sprites.iter().enumerate().filter(|(_, s)| s.kind == SpriteKind::Heat) {
            st.order.push(((Vec3::new(s.pos.x, s.pos.y, s.pos.z) - cam).length_squared(), i as u32));
        }
        st.order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        if !st.order.is_empty() {
            any_heat = true;
            let _ = meshes.insert(&st.heat_mesh, build(sprites, &st.order));
        }
    }
    // the meshes stay in the draw even when empty (a quad of no size), so that their pipelines
    // are made while the game loads and not with a stutter when the first car catches fire
    for (m, mut v) in &mut ents {
        if !any && !m.heat && st.shown.0 {
            let _ = meshes.insert(&st.mesh, empty_mesh());
        }
        if !any_heat && m.heat && st.shown.1 {
            let _ = meshes.insert(&st.heat_mesh, empty_mesh());
        }
        let want = if !m.heat || q.high() { Visibility::Visible } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    st.shown = (any, any_heat);
    let flame = tune.flame + (tune.flame_night - tune.flame) * feed.dark;
    let wind = Vec3::new(chore_core::fx::WIND_DIR[0], 0.0, chore_core::fx::WIND_DIR[1]);
    let a = Vec4::new(0.0, flame, tune.soft, tune.smoke_lit);
    let b = wind.extend(tune.smoke_glow);
    let c = Vec4::new(tune.smoke_alpha, tune.heat, tune.ember * flame, feed.dark);
    // A material touched with `get_mut` is made again by Bevy (new uniform buffers and bind
    // group: performance.md, PF19), so only when a value has moved by over half a per cent (the
    // flames follow the dusk in steps nobody sees); the time is Bevy's, in the shaders.
    let moved = |m: [Vec4; 3]| m.iter().zip([a, b, c]).any(|(x, y)| (*x - y).abs().max_element() > 0.005 * y.abs().max_element().max(0.01));
    if any || st.shown.0 {
        if mats.get(&st.mat).is_some_and(|m| moved([m.a, m.b, m.c])) {
            if let Some(mut m) = mats.get_mut(&st.mat) {
                m.a = a;
                m.b = b;
                m.c = c;
            }
        }
    }
    if any_heat && heats.get(&st.heat_mat).is_some_and(|m| moved([m.a, m.b, m.c])) {
        if let Some(mut m) = heats.get_mut(&st.heat_mat) {
            m.a = a;
            m.b = b;
            m.c = c;
        }
    }
}
