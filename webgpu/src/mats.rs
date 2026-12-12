//! Bevy materials for the ids in `chore_core::gfx::Mat`: the palette materials, one physically
//! based material per texture in `chore_core::tex` (colour, normal map, roughness, emission, alpha
//! cut-out) and per Blender-built atlas (colour, normal map, roughness and metallic from the
//! maps described in `assets/MAPS.md`), lacquered car paint and glass (`paint.wesl`), with mip
//! chains built here.
//!
//! Conventions, the same for both kinds of texture: normal maps are two-channel (`Rg8Unorm`, z is
//! derived in the shader), linear, with mips made by averaging the vectors; roughness/metallic
//! maps are linear with roughness in green and metallic in blue (glTF packing), and each mip is
//! roughened by the spread of the normals it stands for, so that a surface seen from far away
//! glints as broadly as its bumps would make it (no sparkle, no mirror-smooth far roads).
use crate::character::CharacterMat;
use crate::sky::Tune;
use crate::surfaces::{is_ground, Foliage, Ground};
use crate::water::WaterMat;
use bevy::{
    asset::{embedded_asset, RenderAssetUsages},
    image::{CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor, ImageType},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat},
    shader::ShaderRef,
};
use chore_core::gfx::{Mat, WaterKind};
use chore_core::tex;
use std::collections::{HashMap, HashSet};

/// Car paint under lacquer, and window glass: see `paint.wesl`.
pub type Paint = ExtendedMaterial<StandardMaterial, Lacquer>;

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Lacquer {
    /// x: how far the metallic flakes tilt (0 = solid colour), y: flakes per unit of uv,
    /// z: 1 for glass, w: metallic of the paint under the lacquer
    #[uniform(100)]
    pub params: Vec4,
    /// x: how much of the roughness map's variation the pigment keeps, y: the roughness it varies
    /// about, z: strength of the reflected town, w: roughness of the mirror layer
    #[uniform(100)]
    pub more: Vec4,
}

impl MaterialExtension for Lacquer {
    fn fragment_shader() -> ShaderRef {
        "embedded://chore_client/paint.wesl".into()
    }
}

/// A cob's coat with its markings laid over it (`gfx::Mat::Marked`): see `marks.wesl`.
pub type MarkedMat = ExtendedMaterial<StandardMaterial, Marking>;

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Marking {
    /// x: the level, the mask's value under which the coat is white; y: 1 = on
    #[uniform(100)]
    pub params: Vec4,
    /// the white, linear
    #[uniform(100)]
    pub white: Vec4,
    /// the markings mask: the horse's roughness map, whose red `tools/maps` fills with it
    #[texture(101)]
    #[sampler(102)]
    pub mask: Handle<Image>,
}

impl MaterialExtension for Marking {
    fn fragment_shader() -> ShaderRef {
        "embedded://chore_client/marks.wesl".into()
    }
}

/// The white of a cob's markings: a warm off-white, as the piebald's patches are baked
/// (assets/horse.py `CREAM`, linear), a touch under it for the occlusion the bake multiplies in.
const MARK_WHITE: Vec4 = Vec4::new(0.74, 0.715, 0.655, 0.0);

/// The standard material under a marked coat: the coat's own, with the maps' red not taken for
/// occlusion (it is the markings mask).
fn marked_base(base: &StandardMaterial) -> StandardMaterial {
    StandardMaterial { occlusion_texture: None, ..base.clone() }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "paint.wesl");
    embedded_asset!(app, "marks.wesl");
    app.add_plugins(MaterialPlugin::<Paint>::default());
    app.add_plugins(MaterialPlugin::<MarkedMat>::default());
    app.init_resource::<Mats>();
}

/// Which copies of the shipped textures are downloaded (harness/tasks/gpu.md, GP5): the PNGs, or
/// the block-compressed KTX2 files `tools/maps` makes of them (`ktx2/<stem>.bc.ktx2`,
/// `.astc.ktx2`), which the GPU samples as they are (a quarter of the memory of a decoded PNG,
/// half for a normal map, and no decoding or mip-making in wasm at start-up).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TexFamily {
    #[default]
    Png,
    /// BC7 (colour, roughness) and BC5 (normal maps): desktop GPUs
    Bc,
    /// ASTC 4 x 4: phones and tablets
    Astc,
}

impl TexFamily {
    pub fn ext(self) -> &'static str {
        match self {
            TexFamily::Png => "png",
            TexFamily::Bc => "bc.ktx2",
            TexFamily::Astc => "astc.ktx2",
        }
    }
}

/// Picks the family at start-up: `?tex=png|bc|astc` in the page's address, or else BC where the
/// GPU samples it (desktops, and Macs with Apple silicon, whose browsers offer both), ASTC where
/// it samples only that (iPhones, iPads, Android), and the PNGs where it samples neither. (The
/// browser does not say whose GPU it is to wgpu, so an Apple GPU cannot be told apart to give it
/// ASTC; on one the two cost the same: 8 bits a texel.)
pub fn choose_family(mut mats: ResMut<Mats>, support: Option<Res<bevy::image::CompressedImageFormatSupport>>) {
    let formats = support.map(|s| s.0).unwrap_or(CompressedImageFormats::NONE);
    let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    let asked = search.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix("tex=")).unwrap_or("");
    let (bc, astc) = (formats.contains(CompressedImageFormats::BC), formats.contains(CompressedImageFormats::ASTC_LDR));
    mats.family = match asked {
        "png" => TexFamily::Png,
        "bc" if bc => TexFamily::Bc,
        "astc" if astc => TexFamily::Astc,
        _ if bc => TexFamily::Bc,
        _ if astc => TexFamily::Astc,
        _ => TexFamily::Png,
    };
    mats.formats = formats;
    info!("textures: {:?} (the GPU samples {formats:?})", mats.family);
}

/// What `tools/maps` says about one compressed texture (`ktx2/index.txt`): a colour atlas with
/// cut-out texels, and whether those are window glass.
#[derive(Clone, Copy, Default)]
pub struct KtxFlags {
    pub cut: bool,
    pub glass: bool,
}

/// Parses `ktx2/index.txt`: one stem a line, a colour atlas's followed by `cut` and `glass`.
pub fn parse_index(text: &str) -> std::collections::HashMap<String, KtxFlags> {
    text.lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let stem = w.next()?.to_string();
            let mut f = KtxFlags::default();
            for t in w {
                f.cut |= t == "cut";
                f.glass |= t == "glass";
            }
            Some((stem, f))
        })
        .collect()
}

/// A compressed texture from its KTX2 bytes, with its mips as made by `tools/maps`.
fn ktx2(bytes: &[u8], srgb: bool, formats: CompressedImageFormats, aniso: u16) -> Result<Image, String> {
    let mut img = Image::from_buffer(bytes, ImageType::Extension("ktx2"), formats, srgb, ImageSampler::linear(), RenderAssetUsages::RENDER_WORLD).map_err(|e| format!("{e}"))?;
    img.sampler = sampler(false, aniso);
    Ok(img)
}

/// Where the models' normal and roughness maps and the compressed meshes are downloaded from,
/// beside the page: the folder `tools/maps` writes (`game/assets-webgpu/`). The colour atlases
/// come from `assets/` as delivered.
pub const MAPS_DIR: &str = "assets-webgpu";

/// What a surface is drawn with.
#[derive(Clone)]
pub enum MatHandle {
    Std(Handle<StandardMaterial>),
    Paint(Handle<Paint>),
    /// roads and pavements that can be wet (`surfaces.rs`)
    Ground(Handle<Ground>),
    /// trees and hedge sprays in the wind (`surfaces.rs`)
    Foliage(Handle<Foliage>),
    /// open water that shows its bed and mirrors the scene (`water.rs`)
    Water(Handle<WaterMat>),
    /// a character shaded by what each texel is made of (`character.rs`)
    Character(Handle<CharacterMat>),
    /// a cob's coat with its markings (`marks.wesl`)
    Marked(Handle<MarkedMat>),
}

impl MatHandle {
    /// Gives an entity this material.
    pub fn insert(self, e: &mut EntityCommands) {
        match self {
            MatHandle::Std(h) => e.insert(MeshMaterial3d(h)),
            MatHandle::Paint(h) => e.insert(MeshMaterial3d(h)),
            MatHandle::Ground(h) => e.insert(MeshMaterial3d(h)),
            MatHandle::Foliage(h) => e.insert(MeshMaterial3d(h)),
            MatHandle::Water(h) => e.insert((MeshMaterial3d(h), bevy::light::NotShadowCaster)),
            MatHandle::Character(h) => e.insert(MeshMaterial3d(h)),
            MatHandle::Marked(h) => e.insert(MeshMaterial3d(h)),
        };
    }
}

/// The normal and roughness/metallic maps of a Blender-built atlas.
#[derive(Clone)]
pub struct Maps {
    pub normal: Handle<Image>,
    pub orm: Handle<Image>,
    /// the material ID, where the roughness map's red carries one (`character::id_image`)
    pub id: Option<Handle<Image>>,
}

#[derive(Resource, Default)]
pub struct Mats {
    pub solid: Handle<StandardMaterial>,
    pub gloss: Handle<StandardMaterial>,
    pub glow: Handle<StandardMaterial>,
    pub lamp: Handle<StandardMaterial>,
    /// indexed by `tex::T_*`; all filled before the world is built
    pub tex: Vec<Handle<StandardMaterial>>,
    /// which of `tex` carry an emission map (lit windows, signs)
    pub lit: Vec<bool>,
    /// the maps of the shipped atlases, by texture id (none: `prop_beacon`, generated textures)
    pub maps: Vec<Option<Maps>>,
    /// uniform roughness of the generated textures as made, for live tuning
    rough0: Vec<f32>,
    /// the mean colour of each generated texture (sRGB bytes; black: not generated here): what
    /// it comes to in the distance, where grass tufts take it on (`grass.rs`)
    mean: Vec<[u8; 3]>,
    /// head and tail lamps: palette colours that glow after dark (`sky::apply` sets how much)
    pub car_lamp: Handle<StandardMaterial>,
    /// the soft column of light over a job marker
    pub beam: Handle<StandardMaterial>,
    /// the pickups' glow after dark (`Mat::Halo`), by colour, made when first asked for: the
    /// beam's falloff and blending in that colour (`sky::apply` brings it up through dusk)
    pub halo: HashMap<u32, Handle<StandardMaterial>>,
    /// made when first asked for: a texture times a colour (car paint, bins), see-through
    /// window glass, and a texture burnt black
    tint: HashMap<(usize, u32), MatHandle>,
    glass: HashMap<usize, Handle<Paint>>,
    /// the Blender-built atlases with window glass in them (`make_shipped`), by texture id, and
    /// the glass made from each (`atlas_glass_of`)
    pub glazed: HashSet<usize>,
    atlas_glass: HashMap<usize, Handle<Paint>>,
    burnt: HashMap<usize, Handle<StandardMaterial>>,
    /// a cob's coat and the level of its markings (`Mat::Marked`), made when first asked for
    marked: HashMap<(usize, u8), Handle<MarkedMat>>,
    /// the renderer settings the materials were last set up for
    tuned: Option<Tune>,
    /// everything is downloaded and made (set by the loader)
    pub loaded: bool,
    /// the extended materials that stand in for some textures at high quality (`surfaces.rs`):
    /// wet ground by texture id, the trees, and the field hedges
    pub ground: HashMap<usize, Handle<Ground>>,
    pub trees: Option<Handle<Foliage>>,
    pub hedges: Option<Handle<Foliage>>,
    /// open water at high quality, by kind (`surfaces.rs` makes them), and the plain materials
    /// that stand in for them at low quality
    pub water: HashMap<WaterKind, Handle<WaterMat>>,
    /// the characters with an ID pass, by texture id (`character.rs`)
    pub character: HashMap<usize, Handle<CharacterMat>>,
    water_plain: HashMap<WaterKind, Handle<StandardMaterial>>,
    /// low quality: wetness is only a darker, glossier road (no puddles, no reflections)
    pub plain_wet: bool,
    /// which copies of the shipped textures are downloaded (`choose_family`), and the compressed
    /// formats the GPU samples
    pub family: TexFamily,
    pub formats: CompressedImageFormats,
}

/// A halo's colour (`Mat::Halo`, 0xRRGGBB) at a strength: added to what is behind it, unlit.
pub fn halo_colour(rgb: u32, k: f32) -> Color {
    let c = Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8).to_linear();
    Color::linear_rgb(c.red * k, c.green * k, c.blue * k)
}

/// Is this paint colour one of the metallics (silver, gunmetal: little colour, not black or
/// white)? Returns how metallic.
fn metallic_paint(rgb: u32) -> f32 {
    let c = [(rgb >> 16) as u8 as f32 / 255.0, (rgb >> 8) as u8 as f32 / 255.0, rgb as u8 as f32 / 255.0];
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    if hi - lo < 0.12 && hi > 0.3 && hi < 0.86 { 0.75 } else { 0.0 }
}

fn m_rough(tune: &Tune, metal: f32) -> f32 {
    if metal > 0.0 { tune.paint_rough * 0.85 } else { tune.paint_rough }
}

fn paint_of(base: &StandardMaterial, t: usize, rgb: u32, tune: &Tune) -> Paint {
    let mut m = base.clone();
    // the paint is baked in a neutral grey that the colour multiplies
    let c = Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8).to_linear() * tex::tint_gain(t);
    m.base_color = Color::LinearRgba(LinearRgba { alpha: 1.0, ..c });
    let metal = metallic_paint(rgb);
    // under the lacquer: the pigment layer, duller than the coat (the map carries 0.4 and its
    // wear); metallics are a little smoother so the flakes can flash
    m.perceptual_roughness = if metal > 0.0 { tune.paint_rough * 0.85 } else { tune.paint_rough };
    m.reflectance = 0.5;
    m.clearcoat = tune.paint_coat;
    m.clearcoat_perceptual_roughness = tune.coat_rough;
    Paint {
        base: m,
        extension: Lacquer {
            params: Vec4::new(if metal > 0.0 { tune.flake } else { 0.0 }, 2600.0, 0.0, metal),
            // the map gives paint 0.4
            more: Vec4::new(tune.paint_var, 0.4 * m_rough(tune, metal), tune.skyline, tune.coat_rough),
        },
    }
}

fn glass_of(tune: &Tune) -> Paint {
    Paint {
        base: StandardMaterial {
            // the pane's texture is a painting of what is behind it, for a renderer that cannot
            // see through; here the real cabin shows through a plain dark tint, and the pane
            // mirrors the sky on top of that
            base_color: Color::srgba(0.05, 0.075, 0.09, tune.glass_tint),
            alpha_mode: AlphaMode::Premultiplied,
            perceptual_roughness: tune.glass_rough,
            reflectance: 0.5,
            ..default()
        },
        extension: Lacquer { params: Vec4::new(0.0, 0.0, 1.0, 0.0), more: Vec4::new(1.0, 0.0, tune.skyline, tune.glass_rough) },
    }
}

/// The window glass of a Blender-built model whose atlas has glass in it (texels with an alpha
/// under a half, written by `hwm.Kit.finish(alpha=)`: the phone kiosk's panes, which the core
/// hands over as their own surface, `Mat::Glass`): glass as in `glass_of`, but tinted by the
/// texel and as clear as its alpha says. The rest of the model is the atlas's ordinary opaque
/// material.
fn atlas_glass_of(base: &StandardMaterial, tune: &Tune) -> Paint {
    Paint {
        base: StandardMaterial { alpha_mode: AlphaMode::Premultiplied, ..base.clone() },
        extension: Lacquer { params: Vec4::new(0.0, 0.0, 1.0, 0.0), more: Vec4::new(1.0, 0.0, tune.skyline, tune.glass_rough) },
    }
}

impl Mats {
    pub fn get(&mut self, m: Mat, materials: &mut Assets<StandardMaterial>, paints: &mut Assets<Paint>, marked: &mut Assets<MarkedMat>) -> MatHandle {
        let tune = self.tuned.clone().unwrap_or_default();
        MatHandle::Std(match m {
            Mat::Solid => self.solid.clone(),
            Mat::Gloss => self.gloss.clone(),
            Mat::Glow => self.glow.clone(),
            Mat::Lamp => self.lamp.clone(),
            Mat::CarLamp => self.car_lamp.clone(),
            Mat::Beam => self.beam.clone(),
            Mat::Halo(rgb) => {
                let beam = &self.beam;
                self.halo
                    .entry(rgb)
                    .or_insert_with(|| {
                        let base = materials.get(beam).cloned().unwrap_or_default();
                        materials.add(StandardMaterial { base_color: halo_colour(rgb, 0.0), ..base })
                    })
                    .clone()
            }
            Mat::Tex(t) => {
                if let Some(h) = self.ground.get(&t) {
                    return MatHandle::Ground(h.clone());
                }
                if let Some(h) = self.character.get(&t) {
                    return MatHandle::Character(h.clone());
                }
                if let (tex::T_TREES, Some(h)) = (t, &self.trees) {
                    return MatHandle::Foliage(h.clone());
                }
                if let (tex::T_HEDGEROW, Some(h)) = (t, &self.hedges) {
                    return MatHandle::Foliage(h.clone());
                }
                self.tex[t].clone()
            }
            Mat::Tint(t, rgb) => {
                let tex = &self.tex;
                return self
                    .tint
                    .entry((t, rgb))
                    .or_insert_with(|| {
                        let base = materials.get(&tex[t]).cloned().unwrap_or_default();
                        if tex::is_car(t) {
                            MatHandle::Paint(paints.add(paint_of(&base, t, rgb, &tune)))
                        } else {
                            let c = Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8).to_linear() * tex::tint_gain(t);
                            MatHandle::Std(materials.add(StandardMaterial { base_color: Color::LinearRgba(LinearRgba { alpha: 1.0, ..c }), ..base }))
                        }
                    })
                    .clone();
            }
            Mat::Water(k) => {
                if let Some(h) = self.water.get(&k) {
                    return MatHandle::Water(h.clone());
                }
                let tex = &self.tex;
                self.water_plain
                    .entry(k)
                    .or_insert_with(|| {
                        let base = materials.get(&tex[tex::T_WATER]).cloned().unwrap_or_default();
                        materials.add(crate::water::plain(k, &base))
                    })
                    .clone()
            }
            Mat::Glass(t) if self.glazed.contains(&t) => {
                let base = materials.get(&self.tex[t]).cloned().unwrap_or_default();
                return MatHandle::Paint(self.atlas_glass.entry(t).or_insert_with(|| paints.add(atlas_glass_of(&base, &tune))).clone());
            }
            Mat::Glass(t) => return MatHandle::Paint(self.glass.entry(t).or_insert_with(|| paints.add(glass_of(&tune))).clone()),
            Mat::Marked(t, level) => {
                let (tex, maps) = (&self.tex, &self.maps);
                return MatHandle::Marked(
                    self.marked
                        .entry((t, level))
                        .or_insert_with(|| {
                            let base = materials.get(&tex[t]).cloned().unwrap_or_default();
                            let mask = maps.get(t).and_then(|m| m.as_ref()).map(|m| m.orm.clone()).unwrap_or_default();
                            // (no maps, no mask: the coat as it is)
                            let on = if mask == Handle::default() { 0.0 } else { 1.0 };
                            marked.add(MarkedMat { base: marked_base(&base), extension: Marking { params: Vec4::new(level as f32 / 255.0, on, 0.0, 0.0), white: MARK_WHITE, mask } })
                        })
                        .clone(),
                );
            }
            Mat::Burnt(t) => {
                let tex = &self.tex;
                self.burnt
                    .entry(t)
                    .or_insert_with(|| {
                        // the burnt finish (`tex::T_BURNT`: soot, rust in patches and runs, grey
                        // primer where the paint went) on the model's own unwrap, over its own
                        // relief and occlusion, so that its panels, arches and lamps' holes still
                        // read. (It was the atlas times near black: a black silhouette, V41.)
                        let own = materials.get(&tex[t]).cloned().unwrap_or_default();
                        let mut m = materials.get(&tex[tex::T_BURNT]).cloned().unwrap_or_default();
                        m.base_color = Color::WHITE;
                        m.normal_map_texture = own.normal_map_texture.clone().or(m.normal_map_texture);
                        m.flip_normal_map_y = own.flip_normal_map_y;
                        m.occlusion_texture = own.occlusion_texture.clone();
                        m.double_sided = own.double_sided;
                        m.cull_mode = own.cull_mode;
                        m.alpha_mode = AlphaMode::Opaque;
                        m.metallic = 0.0;
                        m.reflectance = 0.25;
                        materials.add(m)
                    })
                    .clone()
            }
        })
    }

    /// Brings every material into line with the renderer settings (`gfx <name> <value>`).
    /// Cheap when nothing changed.
    pub fn retune(&mut self, tune: &Tune, materials: &mut Assets<StandardMaterial>, paints: &mut Assets<Paint>, marked: &mut Assets<MarkedMat>) {
        if self.tuned.as_ref() == Some(tune) {
            return;
        }
        let first = self.tuned.is_none();
        self.tuned = Some(tune.clone());
        if first && !self.plain_wet {
            return;
        }
        for (t, h) in self.tex.iter().enumerate() {
            let Some(mut m) = materials.get_mut(h) else { continue };
            match &self.maps[t] {
                Some(maps) => {
                    apply_maps(&mut *m, Some(maps), t, tune);
                    // a photographic ground (setts): damp like the generated ones at low quality
                    if self.plain_wet && is_ground(t) {
                        let wet = tune.wet.clamp(0.0, 1.0);
                        m.perceptual_roughness = 1.0 - 0.55 * wet;
                        let c = 1.0 - 0.4 * wet;
                        m.base_color = Color::linear_rgb(c, c, c);
                    }
                }
                None if chore_core::tex::shipped_png(t).is_none() => {
                    let mut k = tune.rough.get(&t).copied().unwrap_or(1.0);
                    if self.plain_wet && is_ground(t) {
                        // damp all over: darker and glossier, and that is all
                        let wet = tune.wet.clamp(0.0, 1.0);
                        k *= 1.0 - 0.55 * wet;
                        let c = 1.0 - 0.4 * wet;
                        m.base_color = Color::linear_rgb(c, c, c);
                    }
                    m.perceptual_roughness = if m.metallic_roughness_texture.is_some() { k } else { (self.rough0[t] * k).clamp(0.05, 1.0) };
                    m.reflectance = tune.ground_refl;
                    m.flip_normal_map_y = tune.nflip_gen > 0.5;
                }
                None => {}
            }
        }
        for ((t, rgb), h) in &self.tint {
            match h {
                MatHandle::Paint(h) => {
                    let base = materials.get(&self.tex[*t]).cloned().unwrap_or_default();
                    if let Some(mut m) = paints.get_mut(h) {
                        *m = paint_of(&base, *t, *rgb, tune);
                    }
                }
                MatHandle::Std(h) => {
                    let base = materials.get(&self.tex[*t]).cloned().unwrap_or_default();
                    if let Some(mut m) = materials.get_mut(h) {
                        let c = m.base_color;
                        *m = StandardMaterial { base_color: c, ..base };
                    }
                }
                // (tints are never these)
                MatHandle::Ground(_) | MatHandle::Foliage(_) | MatHandle::Water(_) | MatHandle::Character(_) | MatHandle::Marked(_) => {}
            }
        }
        for h in self.glass.values() {
            if let Some(mut m) = paints.get_mut(h) {
                *m = glass_of(tune);
            }
        }
        for (t, h) in &self.atlas_glass {
            let base = materials.get(&self.tex[*t]).cloned().unwrap_or_default();
            if let Some(mut m) = paints.get_mut(h) {
                *m = atlas_glass_of(&base, tune);
            }
        }
        for ((t, _), h) in &self.marked {
            let base = materials.get(&self.tex[*t]).cloned().unwrap_or_default();
            if let Some(mut m) = marked.get_mut(h) {
                m.base = marked_base(&base);
            }
        }
    }

    pub fn set_rough0(&mut self, t: usize, r: f32) {
        if self.rough0.len() <= t {
            self.rough0.resize(tex::T_COUNT, 1.0);
        }
        self.rough0[t] = r;
    }

    /// The mean colour of a generated texture (`mean`), if it was made here.
    pub fn mean(&self, t: usize) -> Option<[u8; 3]> {
        self.mean.get(t).copied().filter(|c| *c != [0; 3])
    }

    fn set_mean(&mut self, t: usize, mean: [u8; 3]) {
        if self.mean.len() <= t {
            self.mean.resize(tex::T_COUNT, [0; 3]);
        }
        self.mean[t] = mean;
    }
}

// ---------------------------------------------------------------------------------------------
// Images and mip chains
// ---------------------------------------------------------------------------------------------

fn srgb_to_linear_lut() -> [f32; 256] {
    let mut l = [0.0; 256];
    for (i, v) in l.iter_mut().enumerate() {
        let c = i as f32 / 255.0;
        *v = if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    }
    l
}

/// The sRGB byte for a linear value, by table (4096 steps of linear light).
fn linear_to_srgb_lut() -> Vec<u8> {
    (0..4097)
        .map(|i| {
            let v = i as f32 / 4096.0;
            let c = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
            (c * 255.0 + 0.5).clamp(0.0, 255.0) as u8
        })
        .collect()
}

/// Indices of the (up to) four texels of a level that one texel of the next level covers.
#[inline]
fn quad(x: usize, y: usize, w: usize, h: usize) -> [usize; 4] {
    let (x0, x1, y0, y1) = ((x * 2).min(w - 1), (x * 2 + 1).min(w - 1), (y * 2).min(h - 1), (y * 2 + 1).min(h - 1));
    [y0 * w + x0, y0 * w + x1, y1 * w + x0, y1 * w + x1]
}

/// Appends a box-filtered mip chain to level 0 of an RGBA8 texture. Colour (`srgb`) is averaged
/// as light, not as stored bytes, so thin bright lines do not go dark in the distance; data and
/// alpha are averaged as they are. Returns the data and the number of levels.
fn mip_chain(w: u32, h: u32, mut data: Vec<u8>, srgb: bool) -> (Vec<u8>, u32) {
    let (lut, back) = (srgb_to_linear_lut(), linear_to_srgb_lut());
    let (mut w, mut h, mut start, mut levels) = (w as usize, h as usize, 0usize, 1u32);
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let len = data.len();
        data.resize(len + nw * nh * 4, 0);
        let (src, dst) = data.split_at_mut(len);
        let src = &src[start..];
        for y in 0..nh {
            for x in 0..nw {
                let q = quad(x, y, w, h);
                let o = (y * nw + x) * 4;
                for k in 0..4 {
                    dst[o + k] = if srgb && k < 3 {
                        back[(q.iter().map(|i| lut[src[i * 4 + k] as usize]).sum::<f32>() * 1024.0 + 0.5) as usize]
                    } else {
                        ((q.iter().map(|i| src[i * 4 + k] as u32).sum::<u32>() + 2) / 4) as u8
                    };
                }
            }
        }
        start = len;
        w = nw;
        h = nh;
        levels += 1;
    }
    (data, levels)
}

/// `aniso`: how many samples along a surface seen at a slant. Colour and normal maps need
/// them to stay sharp on the road ahead; roughness is smooth and gets by on fewer, which is
/// most of what a third texture on every surface would otherwise cost.
fn sampler(nearest: bool, aniso: u16) -> ImageSampler {
    if nearest {
        return ImageSampler::nearest();
    }
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: aniso,
        ..default()
    })
}

fn finish(w: u32, h: u32, format: TextureFormat, data: Vec<u8>, levels: u32, nearest: bool, aniso: u16) -> Image {
    let mut img = Image::new_uninit(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, format, RenderAssetUsages::RENDER_WORLD);
    img.data = Some(data);
    img.texture_descriptor.mip_level_count = levels;
    img.sampler = sampler(nearest, aniso);
    img
}

/// An RGBA8 texture with mips. `srgb` for colour and emission, not for data.
pub fn image(w: u32, h: u32, rgba: Vec<u8>, srgb: bool, nearest: bool) -> Image {
    let format = if srgb { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm };
    let (data, levels) = if nearest { (rgba, 1) } else { mip_chain(w, h, rgba, srgb) };
    finish(w, h, format, data, levels, nearest, 8)
}

/// How much the normals under each texel of each mip level of a normal map spread: per level
/// (from level 1 down) its size and, per texel, the variance of the normals it averages
/// (`(1 - L) / L` for a mean vector of length L), stored x 400.
pub struct Spread(Vec<(usize, usize, Vec<u8>)>);

/// A two-channel normal map (x and y; the shader derives z) with mips, from RGBA8 (or any
/// 4-byte-per-texel data whose first two channels are x and y as `n * 0.5 + 0.5`). Each mip is
/// the mean of the unit vectors it covers, made unit again; how much shorter the mean was is
/// returned for the roughness map (`orm_image`).
pub fn normal_image(w: u32, h: u32, rgba: &[u8]) -> (Image, Spread) {
    let (w0, h0) = (w as usize, h as usize);
    let mut data = Vec::with_capacity(w0 * h0 * 8 / 3 + 16);
    let dec = |p: &[u8]| {
        let (x, y) = (p[0] as f32 / 127.5 - 1.0, p[1] as f32 / 127.5 - 1.0);
        [x, y, (1.0 - x * x - y * y).max(0.0).sqrt()]
    };
    for p in rgba.chunks_exact(4) {
        data.extend_from_slice(&[p[0], p[1]]);
    }
    let mut spread = Vec::new();
    // un-normalised mean vectors of the level above (none yet: level 0 is read from the bytes)
    let mut prev: Vec<[f32; 3]> = Vec::new();
    let (mut w, mut h, mut levels) = (w0, h0, 1u32);
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut cur = Vec::with_capacity(nw * nh);
        let mut var = Vec::with_capacity(nw * nh);
        for y in 0..nh {
            for x in 0..nw {
                let q = quad(x, y, w, h);
                let mut m = [0.0f32; 3];
                for i in q {
                    let v = if prev.is_empty() { dec(&rgba[i * 4..i * 4 + 2]) } else { prev[i] };
                    for k in 0..3 {
                        m[k] += v[k] * 0.25;
                    }
                }
                let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-4);
                data.push(((m[0] / l) * 127.5 + 128.0).clamp(0.0, 255.0) as u8);
                data.push(((m[1] / l) * 127.5 + 128.0).clamp(0.0, 255.0) as u8);
                var.push((((1.0 - l) / l).max(0.0) * 400.0).min(255.0) as u8);
                cur.push(m);
            }
        }
        spread.push((nw, nh, var));
        prev = cur;
        w = nw;
        h = nh;
        levels += 1;
    }
    (finish(w0 as u32, h0 as u32, TextureFormat::Rg8Unorm, data, levels, false, 8), Spread(spread))
}

/// A roughness (green) / metallic (blue) map with mips, from RGBA8. The red channel (ambient
/// occlusion in the delivered maps) is kept for `occlusion_texture`. Every level's roughness is
/// raised by the spread of the normal map's normals over the same area, where the normal map has
/// a level of that size.
pub fn orm_image(w: u32, h: u32, rgba: Vec<u8>, spread: Option<&Spread>) -> Image {
    let (mut data, levels) = mip_chain(w, h, rgba, false);
    if let Some(Spread(sp)) = spread {
        let (mut lw, mut lh, mut o) = (w as usize, h as usize, 0usize);
        for _ in 0..levels {
            if let Some((_, _, var)) = sp.iter().find(|(sw, sh, _)| *sw == lw && *sh == lh) {
                for (i, v) in var.iter().enumerate() {
                    if *v == 0 {
                        continue;
                    }
                    let g = &mut data[o + i * 4 + 1];
                    let r = *g as f32 / 255.0;
                    // variance of the normals widens the highlight: alpha^2 + 2 sigma^2, capped
                    let a2 = (r * r * r * r + (2.0 * *v as f32 / 400.0).min(0.35)).min(1.0);
                    *g = (a2.sqrt().sqrt() * 255.0 + 0.5) as u8;
                }
            }
            o += lw * lh * 4;
            lw = (lw / 2).max(1);
            lh = (lh / 2).max(1);
        }
    }
    finish(w, h, TextureFormat::Rgba8Unorm, data, levels, false, 2)
}

/// Does any texel cut through (alpha under a half)?
fn has_cutout(rgba: &[u8]) -> bool {
    rgba.chunks_exact(4).any(|p| p[3] < 128)
}

pub fn make_palette(mats: &mut Mats, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    let (w, h, rgba) = chore_core::meshgen::palette_rgba();
    let pal = images.add(image(w, h, rgba, true, true));
    let base = StandardMaterial { base_color_texture: Some(pal.clone()), perceptual_roughness: 0.88, reflectance: 0.35, ..default() };
    mats.solid = materials.add(base.clone());
    // car paint and glass: smooth enough to carry the sky
    mats.gloss = materials.add(StandardMaterial { perceptual_roughness: 0.42, reflectance: 0.4, clearcoat_perceptual_roughness: 0.15, ..base.clone() });
    // emission ignores the camera's exposure, so lights read the same at noon and at night
    let lit = StandardMaterial { emissive_texture: Some(pal), emissive: LinearRgba::WHITE, emissive_exposure_weight: 0.0, ..base };
    mats.glow = materials.add(lit.clone());
    mats.car_lamp = materials.add(lit.clone());
    mats.lamp = materials.add(lit);
    // light column: a strip of texture that is bright at the foot (v = 1) and gone by the top,
    // added to what is behind it and seen from both sides
    let rows = 64u32;
    let mut px = Vec::with_capacity(rows as usize * 4);
    for y in 0..rows {
        let v = (y as f32 + 0.5) / rows as f32;
        let k = (v * v * 255.0) as u8;
        px.extend_from_slice(&[k, k, k, 255]);
    }
    let mut img = image(1, rows, px, false, true);
    img.sampler = ImageSampler::linear();
    mats.beam = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.3, 0.18, 0.04),
        base_color_texture: Some(images.add(img)),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
}

/// The material for a generated texture (`tex::generate`).
pub fn make_generated(t: usize, mats: &mut Mats, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> (Handle<StandardMaterial>, bool) {
    let o = tex::generate(t);
    let cut = tex::cuts(&o);
    let rough = tex::generated_rough(t, o.rough);
    mats.set_rough0(t, rough);
    mats.set_mean(t, tex::mean_colour(&o.rgba));
    let mut m = StandardMaterial {
        perceptual_roughness: rough,
        reflectance: 0.5,
        alpha_mode: if cut { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque },
        ..default()
    };
    if let Some(n) = &o.normal {
        // the game's own quads carry tangents whose bitangent runs down the image (`Geo::quad_n`)
        // and these maps are made to match, so no flip here either
        let (img, spread) = normal_image(o.w, o.h, n);
        m.normal_map_texture = Some(images.add(img));
        // roughness: the uniform value, the texels that have their own (panes, damp tarmac), and
        // the spread of the normals in the far mips
        let mut px = Vec::with_capacity((o.w * o.h * 4) as usize);
        let uniform = (rough * 255.0) as u8;
        for i in 0..(o.w * o.h) as usize {
            let r = match o.rough_map.as_ref().map(|r| r[i]) {
                Some(r) if r > 0 => r,
                _ => uniform,
            };
            px.extend_from_slice(&[255, r, 0, 255]);
        }
        m.metallic_roughness_texture = Some(images.add(orm_image(o.w, o.h, px, Some(&spread))));
        m.perceptual_roughness = 1.0;
    }
    m.base_color_texture = Some(images.add(image(o.w, o.h, o.rgba, true, false)));
    let lit = o.emission.is_some();
    if let Some(e) = o.emission {
        m.emissive_texture = Some(images.add(image(o.w, o.h, e, true, false)));
        m.emissive = LinearRgba::WHITE;
        m.emissive_exposure_weight = 0.0;
    }
    (materials.add(m), lit)
}

/// What the bake says of a generated texture (`ktx2/gen/index.txt`, `tex::baked_entry`): what
/// `make_generated` would otherwise work out from its pixels.
#[derive(Clone, Copy, Debug)]
pub struct Baked {
    pub rough: f32,
    pub mean: [u8; 3],
    pub cut: bool,
    pub lit: bool,
    pub normal: bool,
}

impl Baked {
    /// Its files, `<name><part>.<family>.ktx2`, in the order `make_baked` takes them
    /// (`tex::baked_parts`).
    pub fn parts(&self) -> Vec<&'static str> {
        let mut p = vec![""];
        if self.normal {
            p.extend(["_n", "_r"]);
        }
        if self.lit {
            p.push("_e");
        }
        p
    }
}

/// Parses `ktx2/gen/index.txt`: a line a texture, `<name> <fingerprint> <w>x<h> rough=<r>
/// mean=<rrggbb>[ cut][ lit][ normal]` and its files' hashes.
pub fn parse_baked(text: &str) -> HashMap<String, Baked> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let name = w.next()?.to_string();
            let mut b = Baked { rough: f32::NAN, mean: [0; 3], cut: false, lit: false, normal: false };
            for t in w {
                if let Some(r) = t.strip_prefix("rough=") {
                    b.rough = r.parse().ok()?;
                } else if let Some(m) = t.strip_prefix("mean=") {
                    let v = u32::from_str_radix(m, 16).ok()?;
                    b.mean = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
                }
                b.cut |= t == "cut";
                b.lit |= t == "lit";
                b.normal |= t == "normal";
            }
            (!b.rough.is_nan()).then_some((name, b))
        })
        .collect()
}

/// The material for a generated texture from its baked files (`files`, in the order of
/// `Baked::parts`): the same as `make_generated` makes, with the images block-compressed and
/// their mips made by `tools/maps` (`gen.rs`).
pub fn make_baked(t: usize, b: &Baked, files: &[Vec<u8>], mats: &mut Mats, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Result<(Handle<StandardMaterial>, bool), String> {
    let formats = mats.formats;
    mats.set_rough0(t, b.rough);
    mats.set_mean(t, b.mean);
    let mut m = StandardMaterial {
        perceptual_roughness: b.rough,
        reflectance: 0.5,
        alpha_mode: if b.cut { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque },
        ..default()
    };
    let mut f = files.iter();
    let mut next = || f.next().ok_or_else(|| "a baked file is missing".to_string());
    m.base_color_texture = Some(images.add(ktx2(next()?, true, formats, 8)?));
    if b.normal {
        m.normal_map_texture = Some(images.add(ktx2(next()?, false, formats, 8)?));
        m.metallic_roughness_texture = Some(images.add(ktx2(next()?, false, formats, 2)?));
        m.perceptual_roughness = 1.0;
    }
    if b.lit {
        m.emissive_texture = Some(images.add(ktx2(next()?, true, formats, 8)?));
        m.emissive = LinearRgba::WHITE;
        m.emissive_exposure_weight = 0.0;
    }
    Ok((materials.add(m), b.lit))
}

fn decode(png: &[u8], srgb: bool) -> Result<(u32, u32, Vec<u8>), String> {
    let decoded = Image::from_buffer(png, ImageType::Extension("png"), CompressedImageFormats::NONE, srgb, ImageSampler::linear(), RenderAssetUsages::RENDER_WORLD).map_err(|e| format!("{e}"))?;
    let (w, h) = (decoded.texture_descriptor.size.width, decoded.texture_descriptor.size.height);
    let want = if srgb { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm };
    if decoded.texture_descriptor.format != want {
        return Err(format!("unexpected pixel format {:?}", decoded.texture_descriptor.format));
    }
    Ok((w, h, decoded.data.ok_or("no pixels")?))
}

/// Sets a shipped atlas's material up with its maps, or as it was drawn before there were any
/// (`gfx maps 0`: one roughness, no relief).
fn apply_maps(m: &mut StandardMaterial, maps: Option<&Maps>, t: usize, tune: &Tune) {
    match maps.filter(|_| tune.maps > 0.5) {
        Some(maps) => {
            m.normal_map_texture = Some(maps.normal.clone());
            m.flip_normal_map_y = tune.nflip > 0.5;
            m.metallic_roughness_texture = Some(maps.orm.clone());
            // the map's values are the material's: these only multiply them
            m.perceptual_roughness = 1.0;
            m.metallic = 1.0;
            m.reflectance = 0.5;
            // the red channel is the raw occlusion bake; the colour already has it multiplied in
            // (not the horse's: its red is the markings mask, `marks.wesl`)
            m.occlusion_texture = (tune.ao > 0.5 && maps_name(t) != Some("horse")).then(|| maps.orm.clone());
        }
        None => {
            m.normal_map_texture = None;
            m.metallic_roughness_texture = None;
            m.occlusion_texture = None;
            m.perceptual_roughness = chore_core::tex::shipped_rough(t);
            m.metallic = 0.0;
            m.reflectance = 0.35;
        }
    }
}

/// The material for an atlas baked in Blender, from the bytes of its colour PNG, and whether the
/// atlas has window glass in it. Its maps are added by `add_maps` when they have been decoded.
/// `ktx`: the bytes are a compressed copy (`TexFamily`) and these are what `tools/maps` found in
/// its texels; otherwise they are the PNG, and that is looked at here.
pub fn make_shipped(t: usize, bytes: &[u8], ktx: Option<(KtxFlags, CompressedImageFormats)>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Result<(Handle<StandardMaterial>, bool), String> {
    let (img, cut, glass) = match ktx {
        Some((flags, formats)) => (ktx2(bytes, true, formats, 8)?, flags.cut, flags.glass),
        None => {
            let (w, h, rgba) = decode(bytes, true)?;
            let cut = has_cutout(&rgba);
            // glass (a good few texels well above nothing and under a half) rather than a
            // cut-out. The glass is a surface of its own (`Mat::Glass`, `atlas_glass_of`), so the
            // atlas's own material is opaque: the panes' alpha, spread by the mips over the edges
            // of the parts next to them in the atlas, must not make the solid body see-through
            let glass = cut && rgba.chunks_exact(4).filter(|p| (24..128).contains(&p[3])).count() > 64;
            (image(w, h, rgba, true, false), cut, glass)
        }
    };
    let alpha_mode = if cut && !glass { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque };
    // A vehicle is a shell, lined only round the seats: through its see-through windows the
    // inside of the shell (a van's load space, the sills and wheel arches, the underside under
    // the seats) is seen from behind, and culled it would leave holes onto the road below. So a
    // vehicle's atlas, and the paint made from it, is drawn from both sides.
    let both = tex::is_car(t);
    let mut m = StandardMaterial {
        base_color_texture: Some(images.add(img)),
        alpha_mode,
        double_sided: both,
        cull_mode: if both { None } else { Some(bevy::render::render_resource::Face::Back) },
        ..default()
    };
    apply_maps(&mut m, None, t, &Tune::default());
    Ok((materials.add(m), glass))
}

/// Decodes the normal map and the occlusion / roughness / metallic map of a Blender-built atlas
/// (`<name>_n.png`, `<name>_r.png`: linear data), or loads their compressed copies (each `true`
/// in `ktx`: their mips were made, and the roughness's roughened, by `tools/maps`). A roughness
/// map with material IDs in its red is always a PNG.
pub fn make_maps(normal: &[u8], orm: &[u8], ktx: [bool; 2], formats: CompressedImageFormats, images: &mut Assets<Image>) -> Result<Maps, String> {
    let (normal, spread) = if ktx[0] {
        (ktx2(normal, false, formats, 8)?, None)
    } else {
        let (w, h, n) = decode(normal, false)?;
        let (img, spread) = normal_image(w, h, &n);
        (img, Some(spread))
    };
    if ktx[1] {
        return Ok(Maps { normal: images.add(normal), orm: images.add(ktx2(orm, false, formats, 2)?), id: None });
    }
    let (w, h, r) = decode(orm, false)?;
    let id = crate::character::id_image(w, h, &r).map(|i| images.add(i));
    Ok(Maps { normal: images.add(normal), orm: images.add(orm_image(w, h, r, spread.as_ref())), id })
}

/// Gives the material of texture `t` its maps.
pub fn add_maps(mats: &mut Mats, t: usize, maps: &Maps, materials: &mut Assets<StandardMaterial>) {
    mats.maps[t] = Some(maps.clone());
    if let Some(mut m) = materials.get_mut(&mats.tex[t]) {
        apply_maps(&mut *m, Some(maps), t, &Tune::default());
    }
}

/// The name (without `_n.png` / `_r.png`) of the maps that go with a shipped atlas: the coat
/// variants of the horse share the piebald's (the sheep's and the stray dogs' coats likewise), and
/// the beacon and the photograph have none.
pub fn maps_name(t: usize) -> Option<&'static str> {
    let file = chore_core::tex::shipped_png(t)?;
    match file.strip_suffix(".png")? {
        "prop_beacon" | "photo_grandad" => None,
        n if n.starts_with("horse_") => Some("horse"),
        n if n.starts_with("sheep_") => Some("sheep"),
        // (the stray dogs' coats: the running dog's maps)
        n if n.starts_with("hound_") => Some("hound"),
        n => Some(n),
    }
}
