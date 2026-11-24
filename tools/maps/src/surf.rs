//! Photographic surface sets (assets/MAPS.md, "Photographic surfaces"): every folder
//! `assets/textures/<set>/` that holds a `color.*` becomes three files the clients load in place
//! of a generated tiling texture:
//!
//! - `game/assets/surf_<set>.png`: the colour (sRGB), with the set's ambient occlusion multiplied
//!   in (`ao`), at `size` (default 512) on its longest side. The WebGL client compiles it in, the
//!   WebGPU client downloads it as it does the models' atlases.
//! - `game/assets-webgpu/surf_<set>_n.png`: the normal map in the convention of the game's own
//!   quads (`meshgen::Geo::quad_n`: green runs DOWN the image, as the generated maps have it), so
//!   the OpenGL-convention source (`normal.*`, green up, as ambientCG's `NormalGL` and Poly Haven's
//!   `nor_gl` are) has its green flipped. Blue holds the real z, because the WebGL client binds the
//!   file as it is (the WebGPU client ignores blue). At `size`.
//! - `game/assets-webgpu/surf_<set>_r.png`: R 255, G roughness (`rough.*`, times `rough`), B
//!   metallic (`metal.*`, or the constant `metal`), at most 256 on its longest side.
//!
//! Optional `set.txt` in the folder, `key = value` a line: `size`, `ao` (0..1, default 0.6),
//! `gain` (colour multiplier, default 1), `sat` (saturation, default 1), `nsize`, `rough` (roughness
//! multiplier, default 1), `metal` (default 0), `bump` (normal strength, default 1). Lines
//! starting with `#` are comments; anything else in it is left for people (source, notes).
//! `nsize` gives the normal map a size of its own (a smooth render needs less than brick).
use std::{collections::HashMap, fs, path::Path};

struct Img {
    w: u32,
    h: u32,
    /// linear floats, 3 a texel
    px: Vec<f32>,
}

fn srgb_to_lin(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
fn lin_to_srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

fn find(dir: &Path, stem: &str) -> Option<std::path::PathBuf> {
    ["jpg", "jpeg", "png"].iter().map(|e| dir.join(format!("{stem}.{e}"))).find(|p| p.exists())
}

/// Reads an image; `srgb` decodes colour to linear light, data stays as it is (0..1).
fn read(p: &Path, srgb: bool) -> Img {
    let im = image::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())).to_rgb8();
    let (w, h) = (im.width(), im.height());
    let px = im.into_raw().iter().map(|b| if srgb { srgb_to_lin(*b as f32 / 255.0) } else { *b as f32 / 255.0 }).collect();
    Img { w, h, px }
}

/// Halves until the longest side is at most `size` (box filter, in linear light for colour; a
/// normal map's vectors are renormalised after).
fn shrink(mut im: Img, size: u32, normal: bool) -> Img {
    while im.w.max(im.h) > size {
        let (nw, nh) = ((im.w / 2).max(1), (im.h / 2).max(1));
        let mut px = Vec::with_capacity((nw * nh * 3) as usize);
        for y in 0..nh {
            for x in 0..nw {
                let mut m = [0.0f32; 3];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = (((y * 2 + dy).min(im.h - 1) * im.w + (x * 2 + dx).min(im.w - 1)) * 3) as usize;
                    for k in 0..3 {
                        m[k] += im.px[i + k] * 0.25;
                    }
                }
                if normal {
                    let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-6);
                    m = [m[0] / l, m[1] / l, m[2] / l];
                }
                px.extend_from_slice(&m);
            }
        }
        im = Img { w: nw, h: nh, px };
    }
    im
}

fn settings(dir: &Path) -> HashMap<String, f32> {
    let mut s = HashMap::new();
    if let Ok(t) = fs::read_to_string(dir.join("set.txt")) {
        for line in t.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
            if let Some((k, v)) = line.split_once('=') {
                if let Ok(v) = v.trim().parse::<f32>() {
                    s.insert(k.trim().to_string(), v);
                }
            }
        }
    }
    s
}

fn newest(dir: &Path) -> std::time::SystemTime {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
        .max()
        .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
}

/// Makes the files of every set that is out of date (or all of them). Returns the bytes written
/// for colour, normal and roughness, over all sets.
pub fn run(root: &Path, all: bool) -> [u64; 3] {
    let src = root.join("assets/textures");
    let (assets, maps) = (root.join("game/assets"), root.join("game/assets-webgpu"));
    let mut sets: Vec<_> = fs::read_dir(&src).into_iter().flatten().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| find(p, "color").is_some()).collect();
    sets.sort();
    let mut total = [0u64; 3];
    for dir in sets {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let outs = [assets.join(format!("surf_{name}.png")), maps.join(format!("surf_{name}_n.png")), maps.join(format!("surf_{name}_r.png"))];
        let stale = outs.iter().any(|o| fs::metadata(o).and_then(|m| m.modified()).map(|t| t < newest(&dir)).unwrap_or(true));
        if all || stale {
            let s = settings(&dir);
            let get = |k: &str, d: f32| s.get(k).copied().unwrap_or(d);
            let size = get("size", 512.0) as u32;
            // colour, with the occlusion multiplied in and the set's own grade
            let mut col = read(&find(&dir, "color").unwrap(), true);
            if let Some(ao) = find(&dir, "ao") {
                let ao = read(&ao, false);
                assert_eq!((ao.w, ao.h), (col.w, col.h), "{name}: ao and colour differ in size");
                let k = get("ao", 0.6);
                for (c, a) in col.px.chunks_exact_mut(3).zip(ao.px.chunks_exact(3)) {
                    let m = 1.0 - k * (1.0 - a[0]);
                    c.iter_mut().for_each(|v| *v *= m);
                }
            }
            let (gain, sat) = (get("gain", 1.0), get("sat", 1.0));
            for c in col.px.chunks_exact_mut(3) {
                let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
                c.iter_mut().for_each(|v| *v = (l + (*v - l) * sat).max(0.0) * gain);
            }
            let col = shrink(col, size, false);
            let rgb: Vec<u8> = col.px.iter().map(|v| (lin_to_srgb(*v) * 255.0 + 0.5) as u8).collect();
            let a = crate::save(&outs[0], col.w, col.h, &rgb);
            // normal: decoded to vectors, strength, flipped to the game's convention
            let mut n = read(&find(&dir, "normal").unwrap_or_else(|| panic!("{name}: no normal map")), false);
            let bump = get("bump", 1.0);
            for t in n.px.chunks_exact_mut(3) {
                let (x, y) = ((t[0] * 2.0 - 1.0) * bump, -(t[1] * 2.0 - 1.0) * bump);
                let z = (t[2] * 2.0 - 1.0).max(0.05);
                let l = (x * x + y * y + z * z).sqrt();
                t.copy_from_slice(&[x / l, y / l, z / l]);
            }
            let n = shrink(n, get("nsize", size as f32) as u32, true);
            let rgb: Vec<u8> = n.px.iter().map(|v| (v * 127.5 + 127.5).round().clamp(0.0, 255.0) as u8).collect();
            let b = crate::save(&outs[1], n.w, n.h, &rgb);
            // roughness and metallic
            let r = find(&dir, "rough").map(|p| read(&p, false)).unwrap_or(Img { w: 1, h: 1, px: vec![0.9; 3] });
            let metal = find(&dir, "metal").map(|p| read(&p, false));
            let (rk, mk) = (get("rough", 1.0), get("metal", 0.0));
            let mut orm = Img { w: r.w, h: r.h, px: Vec::with_capacity(r.px.len()) };
            for (i, t) in r.px.chunks_exact(3).enumerate() {
                let m = metal.as_ref().map(|m| m.px[i * 3]).unwrap_or(mk);
                orm.px.extend_from_slice(&[1.0, (t[0] * rk).clamp(0.02, 1.0), m]);
            }
            let orm = shrink(orm, size.min(256), false);
            let rgb: Vec<u8> = orm.px.iter().map(|v| (v * 255.0 + 0.5) as u8).collect();
            let c = crate::save(&outs[2], orm.w, orm.h, &rgb);
            println!("surf_{name:24} colour {:>4} {a:>8}  normal {b:>8}  rough {c:>7} bytes", col.w);
        }
        for (k, o) in outs.iter().enumerate() {
            total[k] += fs::metadata(o).map(|m| m.len()).unwrap_or(0);
        }
    }
    total
}
