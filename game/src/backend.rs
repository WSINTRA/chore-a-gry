//! The Fyrox side of drawing: materials and textures for the ids in `chore_core::gfx::Mat`, and
//! `Backend::apply`, which mirrors the core's scene description into the Fyrox scene graph.
use chore_core::gfx::{Changes, Mat, Mesh, Scene as CoreScene, WaterKind};
use chore_core::meshgen::palette_rgba;
use chore_core::tex;
use fyrox::graph::prelude::*;
use fyrox::{
    asset::untyped::ResourceKind,
    core::{algebra::{Matrix4, Vector3}, color::Color, math::TriangleDefinition, pool::Handle, uuid::Uuid},
    material::{Material, MaterialResource},
    resource::texture::{
        TextureImportOptions, TextureKind, TextureMagnificationFilter, TextureMinificationFilter, TexturePixelKind, TextureResource,
        TextureResourceExtension,
    },
    scene::{
        base::BaseBuilder,
        mesh::{
            buffer::{TriangleBuffer, VertexBuffer},
            surface::{SurfaceBuilder, SurfaceData, SurfaceResource},
            vertex::{AnimatedVertex, StaticVertex},
            MeshBuilder,
        },
        node::Node,
        pivot::PivotBuilder,
        Scene,
    },
};
use std::collections::HashMap;
use std::sync::Weak;

fn tex_raw(w: u32, h: u32, bytes: Vec<u8>, nearest: bool) -> TextureResource {
    let t = TextureResource::from_bytes(Uuid::new_v4(), TextureKind::Rectangle { width: w, height: h }, TexturePixelKind::RGBA8, bytes, ResourceKind::Embedded).expect("texture");
    {
        let mut d = t.data_ref();
        d.set_minification_filter(if nearest { TextureMinificationFilter::Nearest } else { TextureMinificationFilter::Linear });
        if nearest {
            d.set_magnification_filter(TextureMagnificationFilter::Nearest);
        }
    }
    t
}

/// Wraps RGBA pixels in a 32-bit BMP so the engine's image loader builds the mip chain for us.
fn bmp(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(122 + rgba.len());
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&(122 + rgba.len() as u32).to_le_bytes());
    b.extend_from_slice(&[0; 4]);
    b.extend_from_slice(&122u32.to_le_bytes());
    b.extend_from_slice(&108u32.to_le_bytes());
    b.extend_from_slice(&(w as i32).to_le_bytes());
    b.extend_from_slice(&(h as i32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&32u16.to_le_bytes());
    b.extend_from_slice(&3u32.to_le_bytes());
    b.extend_from_slice(&(rgba.len() as u32).to_le_bytes());
    b.extend_from_slice(&2835i32.to_le_bytes());
    b.extend_from_slice(&2835i32.to_le_bytes());
    b.extend_from_slice(&[0; 8]);
    for m in [0x00ff_0000u32, 0x0000_ff00, 0x0000_00ff, 0xff00_0000] {
        b.extend_from_slice(&m.to_le_bytes());
    }
    b.extend_from_slice(b" niW");
    b.extend_from_slice(&[0; 48]);
    for y in (0..h as usize).rev() {
        for px in rgba[y * w as usize * 4..(y + 1) * w as usize * 4].chunks_exact(4) {
            b.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
        }
    }
    b
}

fn tex_mip(w: u32, h: u32, rgba: Vec<u8>) -> TextureResource {
    let opts = TextureImportOptions::default()
        .with_minification_filter(TextureMinificationFilter::LinearMipMapLinear)
        .with_magnification_filter(TextureMagnificationFilter::Linear)
        .with_anisotropy(8.0);
    match TextureResource::load_from_memory(Uuid::new_v4(), ResourceKind::Embedded, &bmp(w, h, &rgba), opts) {
        Ok(t) => t,
        Err(_) => tex_raw(w, h, rgba, false),
    }
}

/// Import options for a shipped normal map: mip-mapped, repeating, sharp at a slant.
fn opts_for_maps() -> TextureImportOptions {
    TextureImportOptions::default()
        .with_minification_filter(TextureMinificationFilter::LinearMipMapLinear)
        .with_magnification_filter(TextureMagnificationFilter::Linear)
        .with_anisotropy(8.0)
}

fn flat_tex(v: u8) -> TextureResource {
    tex_raw(1, 1, vec![v, v, v, 255], true)
}

/// All materials used by the game, the GPU meshes made so far and the Fyrox node of every node
/// in the core scene. Everything solid-coloured shares one palette material.
pub struct Backend {
    solid: MaterialResource,
    glow: MaterialResource,
    /// Palette colours with a polished finish (car paint, glass).
    gloss: MaterialResource,
    /// One material per generated texture, indexed by `tex::T_*`.
    tex: Vec<MaterialResource>,
    /// which of those emit light (lit windows, signs, the sky)
    lit: Vec<bool>,
    /// The colour textures of the atlases baked in Blender, by texture id: the variants below are
    /// made from them when first asked for.
    atlas: HashMap<usize, TextureResource>,
    /// a texture times a colour (car paint, bins), and a texture burnt black (wrecks)
    tint: HashMap<(usize, u32), MaterialResource>,
    burnt: HashMap<usize, MaterialResource>,
    /// open water, by kind (`WaterKind as usize`), and the water texture's colour and ripples
    water: [Option<MaterialResource>; 3],
    water_tex: (TextureResource, TextureResource),
    meshes: HashMap<u64, (Weak<chore_core::meshgen::MeshData>, SurfaceResource)>,
    nodes: Vec<Handle<Node>>,
}

impl Backend {
    pub fn new() -> Self {
        let mk = |m: Material| MaterialResource::new_ok(Uuid::new_v4(), ResourceKind::Embedded, m);
        let pal = {
            let (w, h, b) = palette_rgba();
            tex_raw(w, h, b, true)
        };
        // Roughness is always bound: the fallback of exactly 1.0 samples the edge of the engine's
        // BRDF table and tints shadowed surfaces red.
        let mut solid = Material::standard();
        solid.bind("diffuseTexture", pal.clone());
        solid.bind("roughnessTexture", flat_tex(225));
        let mut glow = Material::standard();
        glow.bind("diffuseTexture", pal.clone());
        glow.bind("roughnessTexture", flat_tex(225));
        glow.bind("emissionTexture", pal.clone());
        glow.set_property("emissionStrength", Vector3::new(1.6f32, 1.6, 1.6));
        let mut gloss = Material::standard();
        gloss.bind("diffuseTexture", pal);
        gloss.bind("roughnessTexture", flat_tex(70));
        let mut atlas = HashMap::new();
        let mut lit = vec![false; tex::T_COUNT];
        let tex = (0..tex::T_COUNT)
            .map(|t| {
                if let Some(bytes) = chore_core::meshgen::embedded_png(t) {
                    // atlas rendered or baked in Blender
                    let opts = TextureImportOptions::default()
                        .with_minification_filter(TextureMinificationFilter::LinearMipMapLinear)
                        .with_magnification_filter(TextureMagnificationFilter::Linear)
                        .with_anisotropy(4.0);
                    let mut m = Material::standard();
                    let png = TextureResource::load_from_memory(Uuid::new_v4(), ResourceKind::Embedded, bytes, opts).expect("shipped texture");
                    atlas.insert(t, png.clone());
                    m.bind("diffuseTexture", png);
                    // a photographic surface set also brings its normal map, made by tools/maps in
                    // the convention of the generated ones (assets/MAPS.md, "Photographic surfaces")
                    if let Some((_, normal)) = tex::photo_embedded(t) {
                        let n = TextureResource::load_from_memory(Uuid::new_v4(), ResourceKind::Embedded, normal, opts_for_maps()).expect("shipped normal map");
                        m.bind("normalTexture", n);
                    }
                    m.bind("roughnessTexture", flat_tex((chore_core::meshgen::shipped_rough(t) * 255.0) as u8));
                    return mk(m);
                }
                let o = tex::generate(t);
                let mut m = Material::standard();
                m.bind("diffuseTexture", tex_mip(o.w, o.h, o.rgba));
                if let Some(n) = o.normal {
                    m.bind("normalTexture", tex_mip(o.w, o.h, n));
                }
                if let Some(e) = o.emission {
                    lit[t] = true;
                    m.bind("emissionTexture", tex_mip(o.w, o.h, e));
                    let k = if t == tex::T_SKY { 1.25f32 } else { 1.7 };
                    m.set_property("emissionStrength", Vector3::new(k, k, k));
                }
                // the texels with a roughness of their own (open-textured tarmac, panes) keep it, as
                // on the WebGPU client: a flat 0.5 over the tarmac's strong normal map made the
                // road a field of glossy ripples at a slant
                let uniform = (o.rough.min(0.95) * 255.0) as u8;
                match &o.rough_map {
                    Some(r) => {
                        let px = r.iter().flat_map(|&v| {
                            let v = if v > 0 { v.min(242) } else { uniform };
                            [v, v, v, 255]
                        });
                        m.bind("roughnessTexture", tex_mip(o.w, o.h, px.collect()));
                    }
                    None => {
                        m.bind("roughnessTexture", flat_tex(uniform));
                    }
                }
                mk(m)
            })
            .collect();
        let water_tex = {
            let o = tex::generate(tex::T_WATER);
            let n = o.normal.unwrap_or_else(|| vec![128, 128, 255, 255].repeat((o.w * o.h) as usize));
            (tex_mip(o.w, o.h, o.rgba), tex_mip(o.w, o.h, n))
        };
        Self { solid: mk(solid), glow: mk(glow), gloss: mk(gloss), tex, lit, atlas, tint: HashMap::new(), burnt: HashMap::new(), water: [None, None, None], water_tex, meshes: HashMap::new(), nodes: vec![] }
    }

    /// The materials for the hour (`dark` 0 by day .. 1 at night, `glow` 0..1 the dawn or dusk
    /// light low on the horizon). This renderer's sky is the painted morning dome: it is dimmed
    /// to a blue-black after dark and warmed at dawn and dusk (its albedo is the tint: the engine
    /// multiplies the emission by it). Lit windows are taken down a little after dark, so that
    /// against the night they glow warm rather than white.
    pub fn set_hour(&mut self, dark: f32, glow: f32) {
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
        let tint = mix(mix([1.0, 1.0, 1.0], [1.0, 0.8, 0.7], glow * (1.0 - dark)), [0.09, 0.11, 0.22], dark);
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        if let Some(m) = self.tex[tex::T_SKY].data_ref().as_loaded_mut() {
            m.set_property("diffuseColor", Color::from_rgba(c(tint[0]), c(tint[1]), c(tint[2]), 255));
        }
        let k = 1.7 - 0.4 * dark;
        for (t, m) in self.tex.iter().enumerate() {
            if t != tex::T_SKY && self.lit[t] {
                if let Some(m) = m.data_ref().as_loaded_mut() {
                    m.set_property("emissionStrength", Vector3::new(k, k, k));
                }
            }
        }
    }

    /// A material of atlas `t` multiplied by a colour. The shader multiplies before the texture
    /// is taken out of sRGB, so the colour is given in sRGB too.
    fn tinted(&self, t: usize, rgb: [f32; 3], rough: u8) -> MaterialResource {
        let mut m = Material::standard();
        if let Some(a) = self.atlas.get(&t) {
            m.bind("diffuseTexture", a.clone());
        }
        m.bind("roughnessTexture", flat_tex(rough));
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        m.set_property("diffuseColor", Color::from_rgba(c(rgb[0]), c(rgb[1]), c(rgb[2]), 255));
        MaterialResource::new_ok(Uuid::new_v4(), ResourceKind::Embedded, m)
    }

    fn material(&mut self, m: Mat) -> MaterialResource {
        match m {
            Mat::Solid => self.solid.clone(),
            Mat::Gloss => self.gloss.clone(),
            // lamps are simply lit, whatever the hour (the core shows car lamps and the far lamps
            // only after dark, and `apply` leaves the light columns out)
            Mat::Glow | Mat::Lamp | Mat::CarLamp | Mat::Beam => self.glow.clone(),
            // no blending here: the glass keeps its painted-on view of the interior
            Mat::Tex(t) | Mat::Glass(t) => self.tex[t].clone(),
            Mat::Tint(t, rgb) => {
                if let Some(m) = self.tint.get(&(t, rgb)) {
                    return m.clone();
                }
                let gain = tex::tint_gain(t).powf(1.0 / 2.2);
                let ch = |s: u32| ((rgb >> s) & 255) as f32 / 255.0 * gain;
                let m = self.tinted(t, [ch(16), ch(8), ch(0)], if tex::is_car(t) { 80 } else { 190 });
                self.tint.insert((t, rgb), m.clone());
                m
            }
            // open water: the water texture's ripples in each kind's colour, smooth enough for
            // the sun's glitter (no see-through here)
            Mat::Water(k) => {
                let i = k as usize;
                if let Some(m) = &self.water[i] {
                    return m.clone();
                }
                let c = match k {
                    WaterKind::Beck => [0x2a, 0x22, 0x17],
                    WaterKind::Harbour => [0x2e, 0x3b, 0x36],
                    WaterKind::Sea => [0x2c, 0x42, 0x48],
                }
                .map(|v| (v as f32 / 255.0 * 1.25 * 255.0) as u8);
                let mut m = Material::standard();
                m.bind("diffuseTexture", self.water_tex.0.clone());
                m.bind("normalTexture", self.water_tex.1.clone());
                m.bind("roughnessTexture", flat_tex(20));
                m.set_property("diffuseColor", Color::from_rgba(c[0], c[1], c[2], 255));
                let m = MaterialResource::new_ok(Uuid::new_v4(), ResourceKind::Embedded, m);
                self.water[i] = Some(m.clone());
                m
            }
            Mat::Burnt(t) => {
                if let Some(m) = self.burnt.get(&t) {
                    return m.clone();
                }
                let m = self.tinted(t, [0.3, 0.27, 0.25], 240);
                self.burnt.insert(t, m.clone());
                m
            }
        }
    }

    fn surface(&mut self, m: &Mesh) -> SurfaceResource {
        if let Some((_, s)) = self.meshes.get(&m.id) {
            return s.clone();
        }
        let t: Vec<TriangleDefinition> = m.t.iter().map(|t| TriangleDefinition(t.0)).collect();
        let buffer = if m.w.is_empty() {
            let v: Vec<StaticVertex> = m.v.iter().map(|v| StaticVertex { position: v.position, tex_coord: v.tex_coord, normal: v.normal, tangent: v.tangent }).collect();
            VertexBuffer::new(v.len(), v).unwrap()
        } else {
            // a skinned mesh: each vertex names up to four of its surface's bones
            let v: Vec<AnimatedVertex> = m.v.iter().zip(&m.w).map(|(v, w)| AnimatedVertex { position: v.position, tex_coord: v.tex_coord, normal: v.normal, tangent: v.tangent, bone_weights: w.weight.map(|x| x as f32 / 255.0), bone_indices: w.bone }).collect();
            VertexBuffer::new(v.len(), v).unwrap()
        };
        let data = SurfaceData::new(buffer, TriangleBuffer::new(t));
        let s = SurfaceResource::new_ok(Uuid::new_v4(), ResourceKind::Embedded, data);
        self.meshes.insert(m.id, (std::sync::Arc::downgrade(m), s.clone()));
        s
    }

    /// Brings the Fyrox scene up to date with the core's scene description.
    pub fn apply(&mut self, core: &mut CoreScene, scene: &mut Scene) {
        let Changes { removed, created, relinked, dirty } = core.take_changes();
        let none = Handle::<Node>::NONE;
        for h in &removed {
            let i = h.0 as usize;
            if i < self.nodes.len() && self.nodes[i] != none {
                // children come before their parents in the list, so each is still there
                if scene.graph.is_valid_handle(self.nodes[i]) {
                    scene.graph.remove_node(self.nodes[i]);
                }
                self.nodes[i] = none;
            }
        }
        if !removed.is_empty() {
            self.meshes.retain(|_, (w, _)| w.strong_count() > 0);
        }
        for h in &created {
            let Some(n) = core.get(*h) else { continue };
            // (a light column needs blending, which these materials do not do)
            // A bone of a skinned mesh carries its inverse bind pose (a move by minus its bind
            // pivot), which Fyrox only lets a node be given as it is built. A skinned surface is
            // drawn where its bones (their world transforms times those) put each vertex,
            // whatever its own node's transform; that one only places the rest-pose bounds the
            // mesh is culled by.
            let base = match n.bind {
                Some(p) => BaseBuilder::new().with_inv_bind_pose_transform(Matrix4::new_translation(&-p)),
                None => BaseBuilder::new(),
            };
            let node = if n.surfs.iter().all(|s| s.1 == Mat::Beam) {
                PivotBuilder::new(base).build(&mut scene.graph).to_base()
            } else {
                let surfs: Vec<_> = n.surfs.iter().filter(|s| s.1 != Mat::Beam).map(|(d, m)| (d.clone(), *m)).collect();
                let shadows = n.shadows;
                // (the bones were made before the skinned node, so their handles are known)
                let bones: Vec<Handle<Node>> = n.skin.as_ref().map_or(vec![], |s| s.bones.iter().map(|b| self.nodes.get(b.0 as usize).copied().unwrap_or(none)).collect());
                let s = surfs.into_iter().map(|(d, m)| SurfaceBuilder::new(self.surface(&d)).with_material(self.material(m)).with_bones(bones.clone()).build()).collect();
                MeshBuilder::new(base.with_cast_shadows(shadows)).with_surfaces(s).build(&mut scene.graph).to_base()
            };
            let i = h.0 as usize;
            if self.nodes.len() <= i {
                self.nodes.resize(i + 1, none);
            }
            self.nodes[i] = node;
        }
        for h in &relinked {
            if let Some(p) = core.get(*h).and_then(|n| n.parent) {
                scene.graph.link_nodes(self.nodes[h.0 as usize], self.nodes[p.0 as usize]);
            }
        }
        for h in created.iter().chain(&dirty) {
            let Some(n) = core.get(*h) else { continue };
            let node = &mut scene.graph[self.nodes[h.0 as usize]];
            node.local_transform_mut().set_position(n.pos).set_rotation(n.rot).set_scale(n.scale);
            node.set_visibility(n.visible);
        }
    }
}
