//! The material of a skinned character baked with an ID pass (assets/MAPS.md, "The ID pass"):
//! Bevy's physically based material with an extension (`character.wesl`) that shades each texel
//! by what it is made of. The class comes from the red of the character's roughness map, which
//! `tools/maps` fills from the bake's ID pass, with the alpha beside it (how densely the woven
//! detail repeats, or how much light the skin lets through). It is read through a texture of its
//! own made here at start-up: two channels, sampled nearest, its mips keeping the class most of
//! each block has (a class averaged with its neighbour would be some third class).
//!
//! Today only the player (`T_PLAYER`) has one; townspeople keep the standard material until
//! their bakes carry an ID pass too.
use crate::mats::{Maps, Mats};
use crate::sky::Tune;
use bevy::{
    asset::{embedded_asset, RenderAssetUsages},
    image::{CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor, ImageType},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat},
    shader::ShaderRef,
};
use chore_core::tex;
use std::collections::HashMap;

pub type CharacterMat = ExtendedMaterial<StandardMaterial, Cloth>;

/// The extension's settings (`gfx` names in brackets; `sky::Tune`).
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Cloth {
    /// skin: x reflectance (`skin_refl`), y clear coat, the second, oily lobe (`skin_coat`),
    /// z its roughness (`skin_coat_rough`), w multiplier of the curvature the scattering table is
    /// read at (`skin_curv`)
    #[uniform(100)]
    pub skin: Vec4,
    /// skin: x strength of the sun's scattering (`skin_sss`; 0 = plain Lambert), y light through
    /// the ears and fingers (`skin_trans`), z how far (m) the red of a shadow's edge reaches past
    /// it (`skin_pen`), w roughness multiplier (`skin_rough`)
    #[uniform(100)]
    pub skin2: Vec4,
    /// cloth: x sheen of cotton (`sheen_cotton`), y of tweed (`sheen_tweed`), z the sheen's
    /// roughness (`sheen_rough`), w strength of the woven detail's relief (`detail`)
    #[uniform(100)]
    pub cloth: Vec4,
    /// x how much the detail shows in the colour (`detail_col`), y its scale (`detail_scale`, 1 =
    /// as baked), z 1 = the extension on (`char`; 0 = the standard material, for comparing),
    /// w the eye's wet coat (`eye_coat`)
    #[uniform(100)]
    pub more: Vec4,
    /// x leather roughness multiplier (`leather_rough`), y leather clear coat (`leather_coat`),
    /// z metal roughness multiplier (`metal_rough`), w unused
    #[uniform(100)]
    pub hard: Vec4,
    #[texture(101)]
    #[sampler(102)]
    pub id: Handle<Image>,
    #[texture(103)]
    #[sampler(104)]
    pub lut: Handle<Image>,
}

impl MaterialExtension for Cloth {
    fn fragment_shader() -> ShaderRef {
        "embedded://chore_client/character.wesl".into()
    }
}

/// The scattering table (`tools/maps`, `ids.rs`), compiled in: 64 x 64, about a kilobyte.
const LUT_PNG: &[u8] = include_bytes!("../../game/assets-webgpu/skin_lut.png");

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "character.wesl");
    app.add_plugins(MaterialPlugin::<CharacterMat>::default());
    app.init_resource::<Characters>();
}

#[derive(Resource, Default)]
pub struct Characters {
    lut: Option<Handle<Image>>,
    made: HashMap<usize, Handle<CharacterMat>>,
    tuned: Option<Tune>,
}

fn cloth_of(tune: &Tune, id: &Handle<Image>, lut: &Handle<Image>) -> Cloth {
    Cloth {
        skin: Vec4::new(tune.skin_refl, tune.skin_coat, tune.skin_coat_rough, tune.skin_curv),
        skin2: Vec4::new(tune.skin_sss, tune.skin_trans, tune.skin_pen, tune.skin_rough),
        cloth: Vec4::new(tune.sheen_cotton, tune.sheen_tweed, tune.sheen_rough, tune.detail),
        more: Vec4::new(tune.detail_col, tune.detail_scale, tune.char, tune.eye_coat),
        hard: Vec4::new(tune.leather_rough, tune.leather_coat, tune.metal_rough, 0.0),
        id: id.clone(),
        lut: lut.clone(),
    }
}

/// The standard material under the extension: what turns its clear coat and light through thin
/// skin on at all (the shader sets both per texel).
fn base_of(std: &StandardMaterial, tune: &Tune) -> StandardMaterial {
    StandardMaterial {
        clearcoat: tune.skin_coat.max(tune.eye_coat).max(tune.leather_coat).max(0.01),
        clearcoat_perceptual_roughness: tune.skin_coat_rough,
        diffuse_transmission: tune.skin_trans.max(0.01),
        thickness: 0.008,
        ..std.clone()
    }
}

/// Makes the character materials once the standard ones and their maps exist, and keeps them in
/// step with the settings. Runs before the scene is mirrored.
pub fn update(tune: Res<Tune>, mut mats: ResMut<Mats>, mut ch: ResMut<Characters>, materials: Res<Assets<StandardMaterial>>, mut chars: ResMut<Assets<CharacterMat>>, mut images: ResMut<Assets<Image>>) {
    if !mats.loaded {
        return;
    }
    let ch = &mut *ch;
    if ch.lut.is_none() {
        let lut = Image::from_buffer(LUT_PNG, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::linear(), RenderAssetUsages::RENDER_WORLD);
        match lut {
            Ok(mut img) => {
                img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    address_mode_u: ImageAddressMode::ClampToEdge,
                    address_mode_v: ImageAddressMode::ClampToEdge,
                    mag_filter: ImageFilterMode::Linear,
                    min_filter: ImageFilterMode::Linear,
                    ..default()
                });
                ch.lut = Some(images.add(img));
            }
            Err(e) => {
                error!("skin table: {e}");
                ch.lut = Some(Handle::default());
            }
        }
        for t in [tex::T_PLAYER] {
            let (Some(Some(Maps { id: Some(id), .. })), Some(std)) = (mats.maps.get(t), materials.get(&mats.tex[t])) else { continue };
            let lut = ch.lut.clone().unwrap_or_default();
            let h = chars.add(CharacterMat { base: base_of(std, &tune), extension: cloth_of(&tune, id, &lut) });
            ch.made.insert(t, h);
        }
        mats.character = ch.made.clone();
        ch.tuned = Some(tune.clone());
    }
    if ch.tuned.as_ref() != Some(&*tune) {
        ch.tuned = Some(tune.clone());
        let lut = ch.lut.clone().unwrap_or_default();
        for (t, h) in &ch.made {
            let (Some(Some(Maps { id: Some(id), .. })), Some(std)) = (mats.maps.get(*t), materials.get(&mats.tex[*t])) else { continue };
            if let Some(mut m) = chars.get_mut(h) {
                m.base = base_of(std, &tune);
                m.extension = cloth_of(&tune, id, &lut);
            }
        }
    }
}

/// The ID texture of a roughness map whose red is a material ID (RGBA, as decoded): red and
/// alpha, sampled nearest, with mips that keep whole texels (the one of the commonest class).
/// None when the red is the same everywhere (no ID pass: occlusion or 255).
pub fn id_image(w: u32, h: u32, rgba: &[u8]) -> Option<Image> {
    let first = *rgba.first()?;
    if rgba.chunks_exact(4).all(|p| p[0] == first) {
        return None;
    }
    let (mut lw, mut lh) = (w as usize, h as usize);
    let mut level: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[3]]).collect();
    let mut data = level.clone();
    let mut levels = 1u32;
    while lw > 1 || lh > 1 {
        let (nw, nh) = ((lw / 2).max(1), (lh / 2).max(1));
        let mut next = Vec::with_capacity(nw * nh * 2);
        for y in 0..nh {
            for x in 0..nw {
                let q = [(y * 2).min(lh - 1) * lw + (x * 2).min(lw - 1), (y * 2).min(lh - 1) * lw + (x * 2 + 1).min(lw - 1), (y * 2 + 1).min(lh - 1) * lw + (x * 2).min(lw - 1), (y * 2 + 1).min(lh - 1) * lw + (x * 2 + 1).min(lw - 1)];
                let cls = |i: usize| level[i * 2] >> 5;
                let best = q.iter().copied().max_by_key(|&i| q.iter().filter(|&&j| cls(j) == cls(i)).count()).unwrap_or(q[0]);
                next.extend_from_slice(&level[best * 2..best * 2 + 2]);
            }
        }
        data.extend_from_slice(&next);
        level = next;
        lw = nw;
        lh = nh;
        levels += 1;
    }
    let mut img = Image::new_uninit(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Rg8Unorm, RenderAssetUsages::RENDER_WORLD);
    img.data = Some(data);
    img.texture_descriptor.mip_level_count = levels;
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest,
        ..default()
    });
    Some(img)
}
