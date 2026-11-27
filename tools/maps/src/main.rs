//! Post-processes the delivered assets in `game/assets/` into what the WebGPU client downloads
//! from `game/assets-webgpu/` (served as `assets-webgpu/` beside the page). Nothing in
//! `game/assets/` is changed; the Blender bakes are not re-run.
//!
//!     cargo run --release --manifest-path tools/maps/Cargo.toml            # only what is out of date
//!     cargo run --release --manifest-path tools/maps/Cargo.toml -- --all   # everything
//!     cargo run --release --manifest-path tools/maps/Cargo.toml -- --full  # maps at the delivered size, occlusion kept (for comparing)
//!     cargo run --release --manifest-path tools/maps/Cargo.toml -- --surf  # only the photographic surface sets
//!     cargo run --release --manifest-path tools/maps/Cargo.toml -- --grade # only the colour grades
//!     cargo run --release --manifest-path tools/maps/Cargo.toml -- --ktx   # only the KTX2 copies (ktx.rs)
//!     cargo run --release --manifest-path tools/maps/Cargo.toml -- --gen   # only the generated textures (gen.rs)
//!     cargo run --release --manifest-path tools/maps/Cargo.toml -- --record # write down what every file is made from, make nothing
//!
//! "Out of date" is by content, not by time: `game/assets-webgpu/sources.txt` (`fresh.rs`) keeps a
//! hash of what each file was made from, and the core's tests fail when a delivered file no
//! longer matches it. Re-run this after every bake.
//!
//! What it writes, per model `<name>`:
//!
//! - `<name>_n.png`: the normal map, x and y only (blue is set to 255: the client derives z, and
//!   a constant channel costs nothing in a PNG), at the size in `normal_size`. Halving averages
//!   the four vectors and makes the result unit length again.
//! - `<name>_r.png`: roughness in green and metallic in blue as delivered; red (the ambient
//!   occlusion bake) is set to 255, because the client does not bind it (the occlusion is already
//!   multiplied into the colour, see assets/MAPS.md and harness/tasks/webgpu.md, G10) and it is the
//!   noisiest, worst-compressing channel of the three. At the size in `orm_size`.
//! - `<name>.hwm.z`: the mesh file, zlib-compressed (the static server does not compress).
//! - a model baked with an ID pass (`<name>_id.png`, the skinned characters: `ids.rs`) gets its
//!   material ID in the red of `<name>_r.png` instead, and a fourth channel: see `ids.rs`.
//! - a model baked with a markings mask (`<name>_mk.png`, the horse: assets/MAPS.md, "Markings")
//!   gets the mask in the red of `<name>_r.png` instead, halved to its size.
//! - `skin_lut.png`: the skin's scattering table (`ids.rs`), compiled into the WebGPU client.
//!
//! The colour atlases are downloaded as delivered (`assets/<name>.png`).
//!
//! Then it block-compresses the colour atlases and these maps into KTX2 files beside them
//! (`ktx.rs`: BC7/BC5 and ASTC, in `game/assets-webgpu/ktx2/`), which the client prefers to the
//! PNGs where the GPU can sample them.
//!
//! It bakes the textures the game generates in code (`map/src/tex.rs`) into KTX2 files of the
//! same two families (`gen.rs`, in `game/assets-webgpu/ktx2/gen/`), which the client downloads in
//! place of generating them at start-up. Re-run it after changing `tex.rs`: the core's test
//! `the_baked_textures_are_what_generate_makes` fails until you do.
//!
//! It writes the colour grades the WebGPU client compiles in (`grade.rs`: `grade_neutral.png`,
//! `grade_print.png`).
//!
//! It also makes the files of the photographic surface sets in `assets/textures/<set>/`
//! (`surf.rs`; assets/MAPS.md, "Photographic surfaces"): `game/assets/surf_<set>.png` and
//! `game/assets-webgpu/surf_<set>_n.png`, `_r.png`.
mod fresh;
mod gen;
mod grade;
mod ids;
mod ktx;
mod surf;

use image::{codecs::png::{CompressionType, FilterType, PngEncoder}, ExtendedColorType, ImageEncoder};
use std::{fs, io::Write, path::{Path, PathBuf}};

/// Longest side of the shipped normal map for a model, given the delivered one.
fn normal_size(name: &str, delivered: u32) -> u32 {
    match name {
        // seen from a few metres in play; the close-up harness shots at 2048 and 1024 could not
        // be told apart (harness/tasks/webgpu.md, G10)
        "player" | "vardo" | "horse" | "trees" => delivered.min(1024),
        // bodywork is smooth: the map carries seat cloth, tyre and trim grain, rounded edges
        _ if name.starts_with("car_") => delivered.min(512),
        // a flock is seen across a field: the fleece's lumps hold at a quarter of a metre a texel
        "sheep" => delivered.min(256),
        _ => delivered,
    }
}

/// Longest side of the shipped roughness / metallic map.
fn orm_size(name: &str, delivered: u32) -> u32 {
    match name {
        "player" | "vardo" | "horse" | "cart" | "trees" => delivered.min(512),
        _ if name.starts_with("car_") => delivered.min(512),
        _ => delivered.min(256),
    }
}

fn load(p: &Path) -> (u32, u32, Vec<u8>) {
    let im = image::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())).to_rgb8();
    (im.width(), im.height(), im.into_raw())
}

pub(crate) fn save(p: &Path, w: u32, h: u32, rgb: &[u8]) -> u64 {
    save_as(p, w, h, rgb, ExtendedColorType::Rgb8)
}

fn save_as(p: &Path, w: u32, h: u32, px: &[u8], kind: ExtendedColorType) -> u64 {
    let mut out = Vec::new();
    PngEncoder::new_with_quality(&mut out, CompressionType::Best, FilterType::Adaptive).write_image(px, w, h, kind).expect("png");
    fs::write(p, &out).expect("write");
    out.len() as u64
}

/// Halves an RGB image. Normal maps average as vectors (z rebuilt from x and y) and are made
/// unit length again; data averages as it is.
fn halve(w: u32, h: u32, px: &[u8], normal: bool) -> (u32, u32, Vec<u8>) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = Vec::with_capacity((nw * nh * 3) as usize);
    for y in 0..nh {
        for x in 0..nw {
            let at = |dx: u32, dy: u32| {
                let i = (((y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1)) * 3) as usize;
                [px[i] as f32, px[i + 1] as f32, px[i + 2] as f32]
            };
            let q = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
            if normal {
                let mut m = [0.0f32; 3];
                for t in q {
                    let (nx, ny) = (t[0] / 127.5 - 1.0, t[1] / 127.5 - 1.0);
                    m[0] += nx;
                    m[1] += ny;
                    m[2] += (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
                }
                let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-6);
                out.extend_from_slice(&[(m[0] / l * 127.5 + 127.5).round() as u8, (m[1] / l * 127.5 + 127.5).round() as u8, 255]);
            } else {
                for k in 0..3 {
                    out.push(((q[0][k] + q[1][k] + q[2][k] + q[3][k]) * 0.25).round() as u8);
                }
            }
        }
    }
    (nw, nh, out)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (all, full) = (args.iter().any(|a| a == "--all" || a == "--full"), args.iter().any(|a| a == "--full"));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (src, dst) = (root.join("game/assets"), root.join("game/assets-webgpu"));
    fs::create_dir_all(&dst).expect("output folder");
    let record = args.iter().any(|a| a == "--record");
    let mut made_from = fresh::Sources::load(&root, record);
    let ktx_only = args.iter().any(|a| a == "--ktx");
    if ktx_only {
        let k = ktx::run(&root, all, &mut made_from);
        made_from.save();
        println!("KTX2             PNG {:6.2} MB -> BC {:6.2} MB, ASTC {:6.2} MB", k[0] as f64 / 1e6, k[1] as f64 / 1e6, k[2] as f64 / 1e6);
        return;
    }
    let gen_line = |k: [u64; 2]| println!("generated        baked: BC {:6.2} MB, ASTC {:6.2} MB", k[0] as f64 / 1e6, k[1] as f64 / 1e6);
    if args.iter().any(|a| a == "--gen") {
        gen_line(gen::run(&root, all));
        return;
    }
    if args.iter().any(|a| a == "--grade") {
        println!("colour grades                  {:>8} bytes", grade::run(&dst));
        return;
    }
    let mut names: Vec<String> = fs::read_dir(&src).expect("game/assets").filter_map(|e| e.ok()?.file_name().into_string().ok()).collect();
    names.sort();
    let (mut before, mut after, mut made) = ([0u64; 3], [0u64; 3], 0);
    // `--surf`: only the photographic surface sets
    let surf_only = args.iter().any(|a| a == "--surf");
    for file in names.iter().filter(|_| !surf_only) {
        let (from, size) = (src.join(file), fs::metadata(src.join(file)).map(|m| m.len()).unwrap_or(0));
        let kind = if file.ends_with("_n.png") { 0 } else if file.ends_with("_r.png") { 1 } else if file.ends_with(".hwm") { 2 } else { continue };
        let derived = if kind == 2 { format!("{file}.z") } else { file.clone() };
        let to = dst.join(&derived);
        before[kind] += size;
        // the ID pass that goes into a roughness map (`ids.rs`)
        let id_src = src.join(file.replace("_r.png", "_id.png"));
        let ids = kind == 1 && !full && id_src.exists();
        // the markings mask that goes into a roughness map's red
        let mk_src = src.join(file.replace("_r.png", "_mk.png"));
        let mk = kind == 1 && !full && !ids && mk_src.exists();
        let deps: Vec<&Path> = std::iter::once(from.as_path()).chain(ids.then_some(id_src.as_path())).chain(mk.then_some(mk_src.as_path())).collect();
        let stale = made_from.stale(&derived, &deps);
        if (all && !record) || stale {
            made += 1;
            if full {
                made_from.forget(&derived);
            }
            if kind == 2 {
                let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
                z.write_all(&fs::read(&from).expect("read")).expect("zlib");
                fs::write(&to, z.finish().expect("zlib")).expect("write");
            } else {
                let name = &file[..file.len() - 6];
                let (mut w, mut h, mut px) = load(&from);
                let want = if full { u32::MAX } else if kind == 0 { normal_size(name, w.max(h)) } else { orm_size(name, w.max(h)) };
                while w.max(h) > want {
                    (w, h, px) = halve(w, h, &px, kind == 0);
                }
                // the channel the client does not read (kept by --full, so that `gfx ao 1` can
                // still show the occlusion bound)
                if !full || kind == 0 {
                    for t in px.chunks_exact_mut(3) {
                        t[if kind == 0 { 2 } else { 0 }] = 255;
                    }
                }
                if mk {
                    let (mut mw, mut mh, mut mp) = load(&mk_src);
                    while mw.max(mh) > w.max(h) {
                        (mw, mh, mp) = halve(mw, mh, &mp, false);
                    }
                    assert_eq!((mw, mh), (w, h), "{}: the markings mask is not the shape of the roughness map", mk_src.display());
                    for (t, m) in px.chunks_exact_mut(3).zip(mp.chunks_exact(3)) {
                        t[0] = m[0];
                    }
                }
                let bytes = if ids {
                    let (mut iw, mut ih, mut ip) = load(&id_src);
                    while iw.max(ih) > w.max(h) {
                        (iw, ih, ip) = ids::halve_ids(iw, ih, &ip);
                    }
                    assert_eq!((iw, ih), (w, h), "{}: the ID pass is not the shape of the roughness map", id_src.display());
                    save_as(&to, w, h, &ids::pack(&px, &ip), ExtendedColorType::Rgba8)
                } else {
                    save(&to, w, h, &px)
                };
                println!("{file:28} {w:>4} x {h:<4} {:>8} -> {bytes:>8} bytes", size);
            }
        }
        after[kind] += fs::metadata(&to).map(|m| m.len()).unwrap_or(0);
    }
    let mb = |b: u64| b as f64 / 1e6;
    println!("{made} files written to game/assets-webgpu/");
    println!("normal maps      {:6.2} MB -> {:6.2} MB", mb(before[0]), mb(after[0]));
    println!("roughness/metal  {:6.2} MB -> {:6.2} MB", mb(before[1]), mb(after[1]));
    println!("meshes           {:6.2} MB -> {:6.2} MB", mb(before[2]), mb(after[2]));
    let lut = dst.join("skin_lut.png");
    if all || !lut.exists() {
        let bytes = save(&lut, ids::LUT as u32, ids::LUT as u32, &ids::skin_lut());
        println!("skin_lut.png                   {} x {}  {bytes:>8} bytes", ids::LUT, ids::LUT);
    }
    if all || !dst.join("grade_print.png").exists() {
        println!("colour grades                  {:>8} bytes", grade::run(&dst));
    }
    let s = surf::run(&root, all);
    println!("surfaces         colour {:5.2} MB, normal {:5.2} MB, roughness {:5.2} MB", mb(s[0]), mb(s[1]), mb(s[2]));
    // (after the maps and surfaces, which it compresses)
    let k = ktx::run(&root, all && !record, &mut made_from);
    made_from.save();
    println!("KTX2             PNG {:6.2} MB -> BC {:6.2} MB, ASTC {:6.2} MB", mb(k[0]), mb(k[1]), mb(k[2]));
    if !surf_only && !record {
        gen_line(gen::run(&root, all));
    }
}
