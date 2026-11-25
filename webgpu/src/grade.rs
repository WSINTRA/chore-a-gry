//! The colour grade: a 32 x 32 x 32 table (a 3D LUT) that every pixel of the finished picture is
//! looked up in, after tone mapping and before sharpening. A LUT is how a film's look is made
//! and changed without touching the lighting: grade a screenshot in any photo editor with the
//! neutral table pasted into it, and the table that comes out is the look
//! (harness/tasks/gpu.md, GP6).
//!
//! Two tables ship, made by `tools/maps` (`grade.rs` there) and compiled in: `grade_neutral.png`
//! (changes nothing; for measuring the pass, and to grade from) and `grade_print.png`, a late-90s
//! print: blacks a little lifted and cool, the shadows towards cyan-green, highlights warm and
//! rolled off, greens muted, skin and sodium orange left where they are.
//!
//! `gfx grade 0` turns the pass off, `1` is the neutral table, `2` the print; `gfx grade_k`
//! blends the graded picture with the ungraded one (1 = all graded).
//!
//! The pass itself is Bevy's fullscreen-material pattern (`bevy_core_pipeline::fullscreen_material`)
//! with a 3D texture and its sampler added to the bind group, which that one has no room for.
use bevy::{
    asset::{embedded_asset, load_embedded_asset, RenderAssetUsages},
    core_pipeline::{tonemapping::tonemapping, Core3d, Core3dSystems, FullscreenShader},
    ecs::error::BevyError,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::{
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin},
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{sampler, texture_2d, texture_3d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::GpuImage,
        camera::ExtractedCamera,
        view::{ExtractedView, ViewTarget},
        Render, RenderApp, RenderStartup, RenderSystems,
    },
};

const NEUTRAL_PNG: &[u8] = include_bytes!("../../game/assets-webgpu/grade_neutral.png");
const PRINT_PNG: &[u8] = include_bytes!("../../game/assets-webgpu/grade_print.png");
/// Entries along each axis of the table.
const N: u32 = 32;

/// On the camera while the grade is on: how much of it (the uniform the shader reads).
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
#[extract_app(RenderApp)]
pub struct Grade {
    pub strength: f32,
    // (uniforms are padded to 16 bytes)
    pub _pad: Vec3,
}

/// The table in use.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(RenderApp)]
pub struct GradeLut(pub Handle<Image>);

/// The two tables, made at start-up.
#[derive(Resource)]
pub struct Luts {
    pub neutral: Handle<Image>,
    pub print: Handle<Image>,
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "grade.wesl");
    app.add_plugins((ExtractComponentPlugin::<Grade>::default(), UniformComponentPlugin::<Grade>::default(), ExtractResourcePlugin::<GradeLut>::default()));
    app.init_resource::<GradeLut>();
    app.add_systems(Startup, setup);
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
    render_app
        .add_systems(RenderStartup, init_pipeline)
        .add_systems(Render, prepare_pipelines.in_set(RenderSystems::Prepare))
        .add_systems(Core3d, grade.in_set(Core3dSystems::PostProcess).after(tonemapping).before(bevy::anti_alias::contrast_adaptive_sharpening::cas));
}

/// A table from its strip: 32 tiles of 32 x 32 side by side, red across a tile, green down it,
/// blue from tile to tile (the usual layout for a LUT pasted into a screenshot).
fn lut(png: &[u8]) -> Image {
    let strip = Image::from_buffer(png, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::linear(), RenderAssetUsages::RENDER_WORLD).expect("grade table");
    let w = strip.texture_descriptor.size.width as usize;
    let px = strip.data.expect("grade table pixels");
    let mut data = Vec::with_capacity((N * N * N * 4) as usize);
    for b in 0..N as usize {
        for g in 0..N as usize {
            for r in 0..N as usize {
                let i = (g * w + b * N as usize + r) * 4;
                data.extend_from_slice(&px[i..i + 4]);
            }
        }
    }
    let mut img = Image::new(Extent3d { width: N, height: N, depth_or_array_layers: N }, TextureDimension::D3, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::linear();
    img
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, mut lut_res: ResMut<GradeLut>) {
    let luts = Luts { neutral: images.add(lut(NEUTRAL_PNG)), print: images.add(lut(PRINT_PNG)) };
    lut_res.0 = luts.print.clone();
    commands.insert_resource(luts);
}

/// Puts the grade the settings ask for on the camera: `gfx grade`, `gfx grade_k`.
pub fn apply(tune: Res<crate::sky::Tune>, luts: Option<Res<Luts>>, mut lut: ResMut<GradeLut>, mut commands: Commands, cam: Query<(Entity, Option<&Grade>), With<Camera3d>>) {
    let (Some(luts), Ok((e, now))) = (luts, cam.single()) else { return };
    let which = tune.grade.round() as i32;
    if which <= 0 || tune.grade_k <= 0.0 {
        if now.is_some() {
            commands.entity(e).remove::<Grade>();
        }
        return;
    }
    let want = if which == 1 { &luts.neutral } else { &luts.print };
    if lut.0 != *want {
        lut.0 = want.clone();
    }
    if now.is_none_or(|g| g.strength != tune.grade_k) {
        commands.entity(e).insert(Grade { strength: tune.grade_k.min(1.0), _pad: Vec3::ZERO });
    }
}

#[derive(Resource)]
struct GradePipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    lut_sampler: Sampler,
    variants: Variants<RenderPipeline, Specialize>,
}

struct Specialize;

#[derive(PartialEq, Eq, Hash, Clone, Copy, SpecializerKey)]
struct Key {
    target_format: TextureFormat,
}

impl Specializer<RenderPipeline> for Specialize {
    type Key = Key;
    fn specialize(&self, key: Key, descriptor: &mut RenderPipelineDescriptor) -> Result<Canonical<Key>, BevyError> {
        descriptor.fragment_mut()?.set_target(0, ColorTargetState { format: key.target_format, blend: None, write_mask: ColorWrites::ALL });
        Ok(key)
    }
}

fn init_pipeline(mut commands: Commands, device: Res<RenderDevice>, assets: Res<AssetServer>, fullscreen: Res<FullscreenShader>) {
    let layout = BindGroupLayoutDescriptor::new(
        "grade_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<Grade>(true),
                texture_3d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
            ),
        ),
    );
    let sampler = device.create_sampler(&SamplerDescriptor::default());
    let lut_sampler = device.create_sampler(&SamplerDescriptor {
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        address_mode_u: AddressMode::ClampToEdge,
        address_mode_v: AddressMode::ClampToEdge,
        address_mode_w: AddressMode::ClampToEdge,
        ..default()
    });
    let desc = RenderPipelineDescriptor {
        label: Some("grade_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen.to_vertex_state(),
        fragment: Some(FragmentState { shader: load_embedded_asset!(assets.as_ref(), "grade.wesl"), ..default() }),
        ..default()
    };
    commands.insert_resource(GradePipeline { layout, sampler, lut_sampler, variants: Variants::new(Specialize, desc) });
}

#[derive(Component)]
struct GradePipelineId(CachedRenderPipelineId);

fn prepare_pipelines(mut commands: Commands, cache: Res<PipelineCache>, mut pipeline: ResMut<GradePipeline>, views: Query<(Entity, &ExtractedView, Has<Grade>), With<ExtractedCamera>>) -> Result<(), BevyError> {
    for (e, view, on) in &views {
        if on {
            let id = pipeline.variants.specialize(&cache, Key { target_format: view.target_format })?;
            commands.entity(e).insert(GradePipelineId(id));
        } else {
            commands.entity(e).remove::<GradePipelineId>();
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn grade(
    view: ViewQuery<(&ViewTarget, &DynamicUniformIndex<Grade>, &GradePipelineId)>,
    pipeline: Res<GradePipeline>,
    cache: Res<PipelineCache>,
    uniforms: Res<ComponentUniforms<Grade>>,
    lut: Res<GradeLut>,
    images: Res<RenderAssets<GpuImage>>,
    mut ctx: RenderContext,
    mut cached: Local<Option<(BufferId, TextureViewId, TextureViewId, BindGroup)>>,
) {
    let (target, index, id) = view.into_inner();
    let (Some(render_pipeline), Some(binding), Some(buffer), Some(table)) = (cache.get_render_pipeline(id.0), uniforms.binding(), uniforms.buffer(), images.get(&lut.0)) else { return };
    let post = target.post_process_write();
    let key = (buffer.id(), post.source.id(), table.texture_view.id());
    let bind_group = match &mut *cached {
        Some((b, s, t, g)) if (*b, *s, *t) == key => g,
        slot => {
            let g = ctx.render_device().create_bind_group(
                "grade_bind_group",
                &cache.get_bind_group_layout(&pipeline.layout),
                &BindGroupEntries::sequential((post.source, &pipeline.sampler, binding, &table.texture_view, &pipeline.lut_sampler)),
            );
            &mut slot.insert((key.0, key.1, key.2, g)).3
        }
    };
    let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
        label: Some("colour_grade"),
        color_attachments: &[Some(RenderPassColorAttachment { view: post.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(render_pipeline);
    pass.set_bind_group(0, bind_group, &[index.index()]);
    pass.draw(0..3, 0..1);
}
