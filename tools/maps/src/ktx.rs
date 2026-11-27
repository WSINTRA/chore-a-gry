//! Block-compressed copies of the textures the WebGPU client downloads (harness/tasks/gpu.md,
//! GP5), in `game/assets-webgpu/ktx2/`: KTX2 files, zstd-packed, with every mip level made here.
//! A PNG is ~4 bytes a texel on the GPU once decoded (2 for a normal map); these are 1, and the
//! client no longer decodes them or builds their mips in wasm at start-up.
//!
//! Two families, the client picks one by what the GPU can sample (`webgpu/src/mats.rs`,
//! `TexFamily`):
//! - `<stem>.bc.ktx2`: BC7 for colour and roughness/metallic, BC5 for normal maps (x and y; the
//!   shader rebuilds z). Desktop GPUs, and Apple silicon Macs.
//! - `<stem>.astc.ktx2`: ASTC 4 x 4 for all three (a normal map as x, y and z). Phones, tablets,
//!   and any GPU without BC.
//!
//! What is compressed: the colour atlases (`game/assets/<name>.png`, sRGB), and their normal and
//! roughness maps as `tools/maps` made them (`game/assets-webgpu/<name>_n.png`, `_r.png`). Not a
//! roughness map that carries a material ID in its red (`ids.rs`: the client reads the IDs with
//! a nearest sampler and they must not be blended into blocks). The textures the game generates
//! in code are baked by `gen.rs` with the same mips and encoder, into `ktx2/gen/`.
//! `ktx2/index.txt` lists the stems that have both files, a colour
//! atlas's followed by `cut` when it has cut-out texels (alpha under a half) and `glass` when
//! those are window glass (the client's `make_shipped` decides the same from a PNG's pixels).
//!
//! The mips are made as the client makes them for a PNG (`webgpu/src/mats.rs`: `mip_chain`,
//! `normal_image`, `orm_image`): colour averaged as light, normals averaged as vectors and made
//! unit again, and each mip of a roughness map roughened by how much the normals under it spread.
use ctt::encoders::Encoder;
use ctt::{AlphaMode, ColorSpace, Container, ConvertSettings, Format, FormatDesc, ImageRef, PipelineOutput, SurfaceRef, TargetFormat, TextureKind};
use std::fs;
use std::path::{Path, PathBuf};

fn srgb_to_linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn linear_to_srgb(v: f32) -> u8 {
    let c = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (c * 255.0 + 0.5).clamp(0.0, 255.0) as u8
}

#[inline]
fn quad(x: usize, y: usize, w: usize, h: usize) -> [usize; 4] {
    let (x0, x1, y0, y1) = ((x * 2).min(w - 1), (x * 2 + 1).min(w - 1), (y * 2).min(h - 1), (y * 2 + 1).min(h - 1));
    [y0 * w + x0, y0 * w + x1, y1 * w + x0, y1 * w + x1]
}

/// One RGBA8 level per mip, level 0 first.
pub(crate) type Levels = Vec<(usize, usize, Vec<u8>)>;

/// Box-filtered mips of RGBA8 (colour averaged as light when `srgb`).
pub(crate) fn mips(w: usize, h: usize, px: Vec<u8>, srgb: bool) -> Levels {
    let mut out = vec![(w, h, px)];
    loop {
        let (w, h, src) = out.last().unwrap();
        let (w, h) = (*w, *h);
        if w <= 1 && h <= 1 {
            break;
        }
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut dst = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                let q = quad(x, y, w, h);
                for k in 0..4 {
                    dst[(y * nw + x) * 4 + k] = if srgb && k < 3 {
                        linear_to_srgb(q.iter().map(|i| srgb_to_linear(src[i * 4 + k])).sum::<f32>() * 0.25)
                    } else {
                        ((q.iter().map(|i| src[i * 4 + k] as u32).sum::<u32>() + 2) / 4) as u8
                    };
                }
            }
        }
        out.push((nw, nh, dst));
    }
    out
}

/// A normal map's mips as RGBA8 (x, y, z, 255), each the mean of the unit vectors it covers made
/// unit again; and, per level from 1, the spread of those vectors (`(1 - L) / L` x 400, as the
/// client's `normal_image`).
pub(crate) fn normal_mips(w: usize, h: usize, rgb: &[u8]) -> (Levels, Vec<(usize, usize, Vec<u8>)>) {
    let dec = |p: &[u8]| {
        let (x, y) = (p[0] as f32 / 127.5 - 1.0, p[1] as f32 / 127.5 - 1.0);
        [x, y, (1.0 - x * x - y * y).max(0.0).sqrt()]
    };
    let enc = |v: [f32; 3]| [(v[0] * 127.5 + 128.0).clamp(0.0, 255.0) as u8, (v[1] * 127.5 + 128.0).clamp(0.0, 255.0) as u8, (v[2] * 127.5 + 128.0).clamp(0.0, 255.0) as u8, 255];
    let lvl0: Vec<u8> = rgb.chunks_exact(3).flat_map(|p| { let v = dec(p); [p[0], p[1], enc(v)[2], 255] }).collect();
    let mut levels = vec![(w, h, lvl0)];
    let mut spread = Vec::new();
    let mut prev: Vec<[f32; 3]> = rgb.chunks_exact(3).map(dec).collect();
    let (mut w, mut h) = (w, h);
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let (mut cur, mut px, mut var) = (Vec::with_capacity(nw * nh), Vec::with_capacity(nw * nh * 4), Vec::with_capacity(nw * nh));
        for y in 0..nh {
            for x in 0..nw {
                let mut m = [0.0f32; 3];
                for i in quad(x, y, w, h) {
                    for k in 0..3 {
                        m[k] += prev[i][k] * 0.25;
                    }
                }
                let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-4);
                px.extend_from_slice(&enc([m[0] / l, m[1] / l, m[2] / l]));
                var.push((((1.0 - l) / l).max(0.0) * 400.0).min(255.0) as u8);
                cur.push(m);
            }
        }
        spread.push((nw, nh, var));
        levels.push((nw, nh, px));
        prev = cur;
        w = nw;
        h = nh;
    }
    (levels, spread)
}

/// Raises each mip's roughness (green) by the spread of the normals over the same texels.
pub(crate) fn roughen(levels: &mut Levels, spread: &[(usize, usize, Vec<u8>)]) {
    for (lw, lh, data) in levels.iter_mut() {
        let Some((_, _, var)) = spread.iter().find(|(sw, sh, _)| sw == lw && sh == lh) else { continue };
        for (i, v) in var.iter().enumerate() {
            if *v == 0 {
                continue;
            }
            let g = &mut data[i * 4 + 1];
            let r = *g as f32 / 255.0;
            let a2 = (r * r * r * r + (2.0 * *v as f32 / 400.0).min(0.35)).min(1.0);
            *g = (a2.sqrt().sqrt() * 255.0 + 0.5) as u8;
        }
    }
}

fn load_rgba(p: &Path) -> (usize, usize, Vec<u8>) {
    let im = image::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())).to_rgba8();
    (im.width() as usize, im.height() as usize, im.into_raw())
}

fn load_rgb(p: &Path) -> (usize, usize, Vec<u8>) {
    let im = image::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())).to_rgb8();
    (im.width() as usize, im.height() as usize, im.into_raw())
}

#[derive(Clone, Copy)]
enum Kind {
    Colour,
    Normal,
    Orm,
}

/// Encodes the levels into a zstd-packed KTX2 of `format`.
pub(crate) fn encode(levels: &Levels, srgb: bool, alpha: bool, format: Format) -> Vec<u8> {
    let surfaces: Vec<SurfaceRef> = levels.iter().map(|(w, h, d)| SurfaceRef { data: d, width: *w as u32, height: *h as u32, depth: 1, stride: *w as u32 * 4, slice_stride: 0 }).collect();
    let image = ImageRef {
        surfaces: vec![surfaces],
        kind: TextureKind::Texture2D,
        desc: FormatDesc {
            format: if srgb { Format::R8G8B8A8_SRGB } else { Format::R8G8B8A8_UNORM },
            color_space: if srgb { ColorSpace::Srgb } else { ColorSpace::Linear },
            alpha: if alpha { AlphaMode::Straight } else { AlphaMode::Opaque },
        },
    };
    let settings = ConvertSettings {
        format: Some(TargetFormat::Compressed { format, encoder: Encoder::Auto }),
        container: Container::ktx2_zstd(19),
        mipmap: false,
        allow_discarding_alpha: true,
        ..Default::default()
    };
    match ctt::convert(image, settings).unwrap_or_else(|e| panic!("{format:?}: {e}")) {
        PipelineOutput::Encoded(b) => b,
        PipelineOutput::Raw(_) => unreachable!("asked for a KTX2 file"),
    }
}

/// Writes what is out of date (or everything, `all`). Returns the bytes of PNG it stands in for
/// and of the KTX2 files (each family), for the summary.
pub fn run(root: &Path, all: bool, made_from: &mut crate::fresh::Sources) -> [u64; 3] {
    let (assets, web) = (root.join("game/assets"), root.join("game/assets-webgpu"));
    let out = web.join("ktx2");
    fs::create_dir_all(&out).expect("ktx2 folder");
    let mut jobs: Vec<(String, Kind, PathBuf, Option<PathBuf>)> = Vec::new();
    let mut names: Vec<String> = fs::read_dir(&assets).expect("game/assets").filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|f| f.ends_with(".png")).collect();
    names.sort();
    for f in &names {
        let stem = &f[..f.len() - 4];
        if stem.ends_with("_n") || stem.ends_with("_r") || stem.ends_with("_id") || stem.ends_with("_mk") {
            continue;
        }
        jobs.push((stem.to_string(), Kind::Colour, assets.join(f), None));
    }
    let mut maps: Vec<String> = fs::read_dir(&web).expect("game/assets-webgpu").filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|f| f.ends_with("_n.png")).collect();
    maps.sort();
    for f in &maps {
        let name = &f[..f.len() - 6];
        let (n, r) = (web.join(f), web.join(format!("{name}_r.png")));
        // (a roughness map with the material IDs in its red stays a PNG, and so does its normal
        // map, whose spread the client needs to roughen it)
        if assets.join(format!("{name}_id.png")).exists() {
            continue;
        }
        jobs.push((format!("{name}_n"), Kind::Normal, n.clone(), None));
        if r.exists() {
            jobs.push((format!("{name}_r"), Kind::Orm, r, Some(n)));
        }
    }
    let mut totals = [0u64; 3];
    let mut index = Vec::new();
    let flags = |px: &[u8]| {
        let cut = px.chunks_exact(4).any(|p| p[3] < 128);
        let glass = cut && px.chunks_exact(4).filter(|p| (24..128).contains(&p[3])).count() > 64;
        format!("{}{}", if cut { " cut" } else { "" }, if glass { " glass" } else { "" })
    };
    for (stem, kind, src, normal) in &jobs {
        let (bc, astc) = (out.join(format!("{stem}.bc.ktx2")), out.join(format!("{stem}.astc.ktx2")));
        let deps: Vec<&Path> = std::iter::once(src.as_path()).chain(normal.as_deref()).collect();
        let stale = made_from.stale(&format!("ktx2/{stem}.bc.ktx2"), &deps) | made_from.stale(&format!("ktx2/{stem}.astc.ktx2"), &deps);
        if all || stale {
            let t0 = std::time::Instant::now();
            let (levels, alpha, srgb) = match kind {
                Kind::Colour => {
                    let (w, h, px) = load_rgba(src);
                    let alpha = px.chunks_exact(4).any(|p| p[3] < 255);
                    (mips(w, h, px, true), alpha, true)
                }
                Kind::Normal => {
                    let (w, h, px) = load_rgb(src);
                    (normal_mips(w, h, &px).0, false, false)
                }
                Kind::Orm => {
                    let (w, h, px) = load_rgba(src);
                    let mut levels = mips(w, h, px, false);
                    if let Some(n) = normal {
                        let (nw, nh, npx) = load_rgb(n);
                        roughen(&mut levels, &normal_mips(nw, nh, &npx).1);
                    }
                    (levels, false, false)
                }
            };
            let (bc_fmt, astc_fmt) = match (kind, srgb) {
                (Kind::Normal, _) => (Format::BC5_UNORM_BLOCK, Format::ASTC_4x4_UNORM_BLOCK),
                (_, true) => (Format::BC7_SRGB_BLOCK, Format::ASTC_4x4_SRGB_BLOCK),
                (_, false) => (Format::BC7_UNORM_BLOCK, Format::ASTC_4x4_UNORM_BLOCK),
            };
            fs::write(&bc, encode(&levels, srgb, alpha, bc_fmt)).expect("write");
            fs::write(&astc, encode(&levels, srgb, alpha, astc_fmt)).expect("write");
            println!("{stem:32} {:>4} x {:<4} {:>5.1} s", levels[0].0, levels[0].1, t0.elapsed().as_secs_f32());
        }
        let size = |p: &Path| fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        let tag = if matches!(kind, Kind::Colour) { flags(&load_rgba(src).2) } else { String::new() };
        totals[0] += size(src);
        totals[1] += size(&bc);
        totals[2] += size(&astc);
        index.push(format!("{stem}{tag}"));
    }
    fs::write(out.join("index.txt"), index.join("\n") + "\n").expect("index");
    totals
}
