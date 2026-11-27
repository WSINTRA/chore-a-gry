//! The textures the game generates in code (`map/src/tex.rs`, `tex::generate`), baked into
//! block-compressed KTX2 files (harness/tasks/performance.md, PF16), so that the WebGPU client
//! downloads them instead of making them on its main thread at start-up (3.8 s) and keeps them at
//! a byte a texel on the GPU instead of four. `tex.rs` stays the source: this runs its generators.
//!
//! Every texture `tex::generated` lists is baked, so one added to `tex.rs` is picked up by the
//! next run; until then the client generates it at start-up and the core's test
//! `tex::tests::the_baked_textures_are_what_generate_makes` fails, naming this tool. In
//! `game/assets-webgpu/ktx2/gen/`, per texture `<name>` and family (`bc`, `astc`, as `ktx.rs`):
//!
//! - `<name>.<family>.ktx2`: the colour (sRGB), mips averaged as light;
//! - `<name>_n.<family>.ktx2`, `<name>_r.<family>.ktx2`: where it has a normal map, the normal map
//!   (mips averaged as vectors) and the roughness map (green: the texels' own roughness or the
//!   texture's, every mip roughened by the spread of the normals under it), as the client's
//!   `make_generated` builds them;
//! - `<name>_e.<family>.ktx2`: where it glows, the emission (sRGB);
//! - `index.txt`: a line a texture, `tex::baked_entry` (what the client needs besides the files:
//!   size, roughness, mean colour, cut-out, lit, and the fingerprint of the generator's output it
//!   was made from) followed by `<file>=<FNV-1a 64 of its bytes>` for each file.
//!
//! A texture is baked again when its line would differ (the generator or its roughness changed)
//! or a file is missing or not the one baked; files of textures no longer generated are removed.
use crate::ktx::{encode, mips, normal_mips, roughen};
use chore_map::tex;
use ctt::Format;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn fnv(b: &[u8]) -> String {
    format!("{:016x}", b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x0100_0000_01b3)))
}

/// Bakes what is out of date (or everything, `all`). Returns the bytes written in each family
/// (BC, ASTC), over every baked texture.
pub fn run(root: &Path, all: bool) -> [u64; 2] {
    let dir = root.join("game/assets-webgpu/ktx2/gen");
    fs::create_dir_all(&dir).expect("ktx2/gen folder");
    let old: BTreeMap<String, String> = fs::read_to_string(dir.join("index.txt"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| Some((l.split(' ').next()?.to_string(), l.to_string())))
        .collect();
    let ids: Vec<usize> = tex::generated().collect();
    // (made in parallel: the generators are single-threaded and take a few seconds together)
    let t0 = std::time::Instant::now();
    let made: Vec<(usize, tex::TexOut)> = std::thread::scope(|sc| {
        let hs: Vec<_> = ids.iter().map(|t| sc.spawn(move || (*t, tex::generate(*t)))).collect();
        hs.into_iter().map(|h| h.join().expect("a generator panicked")).collect()
    });
    println!("generated {} textures in {:.1} s", made.len(), t0.elapsed().as_secs_f32());
    let mut lines = Vec::new();
    let mut keep = vec!["index.txt".to_string()];
    let mut totals = [0u64; 2];
    for (t, o) in &made {
        let (name, entry, parts) = (tex::name(*t), tex::baked_entry(*t, o), tex::baked_parts(o));
        let files: Vec<String> = parts.iter().flat_map(|p| ["bc", "astc"].map(|fam| format!("{name}{p}.{fam}.ktx2"))).collect();
        keep.extend(files.iter().cloned());
        let fresh = old.get(name).is_some_and(|l| {
            l.strip_prefix(&entry).is_some_and(|rest| {
                let had: BTreeMap<&str, &str> = rest.split_whitespace().filter_map(|w| w.split_once('=')).collect();
                files.iter().all(|f| had.get(f.as_str()).is_some_and(|h| fs::read(dir.join(f)).is_ok_and(|b| fnv(&b) == *h)))
            })
        });
        if all || !fresh {
            let t0 = std::time::Instant::now();
            bake(&dir, name, *t, o);
            println!("{name:32} {:>4} x {:<4} {:>5.1} s", o.w, o.h, t0.elapsed().as_secs_f32());
        }
        let mut line = entry;
        for f in &files {
            let b = fs::read(dir.join(f)).expect("a baked file");
            totals[f.ends_with(".astc.ktx2") as usize] += b.len() as u64;
            line += &format!(" {f}={}", fnv(&b));
        }
        lines.push(line);
    }
    // what is no longer generated goes
    for e in fs::read_dir(&dir).expect("ktx2/gen").filter_map(|e| e.ok()) {
        let f = e.file_name().to_string_lossy().to_string();
        if !keep.contains(&f) {
            fs::remove_file(e.path()).expect("remove");
            println!("removed ktx2/gen/{f}");
        }
    }
    lines.sort();
    let head = "# The generated textures (map/src/tex.rs) as baked by tools/maps (gen.rs): <tex::baked_entry> <file>=<FNV-1a 64 of its bytes> ...\n";
    fs::write(dir.join("index.txt"), head.to_string() + &lines.join("\n") + "\n").expect("index");
    totals
}

/// Writes the files of one texture, as the client's `make_generated` would build its images.
fn bake(dir: &Path, name: &str, t: usize, o: &tex::TexOut) {
    let (w, h) = (o.w as usize, o.h as usize);
    let write = |part: &str, levels: &Vec<(usize, usize, Vec<u8>)>, srgb: bool, alpha: bool, bc: Format, astc: Format| {
        fs::write(dir.join(format!("{name}{part}.bc.ktx2")), encode(levels, srgb, alpha, bc)).expect("write");
        fs::write(dir.join(format!("{name}{part}.astc.ktx2")), encode(levels, srgb, alpha, astc)).expect("write");
    };
    let alpha = o.alpha && o.rgba.chunks_exact(4).any(|p| p[3] < 255);
    write("", &mips(w, h, o.rgba.clone(), true), true, alpha, Format::BC7_SRGB_BLOCK, Format::ASTC_4x4_SRGB_BLOCK);
    if let Some(n) = &o.normal {
        let rgb: Vec<u8> = n.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
        let (levels, spread) = normal_mips(w, h, &rgb);
        write("_n", &levels, false, false, Format::BC5_UNORM_BLOCK, Format::ASTC_4x4_UNORM_BLOCK);
        // the roughness: the texels' own where they have one, else the texture's
        let uniform = (tex::generated_rough(t, o.rough) * 255.0) as u8;
        let px: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                let r = match o.rough_map.as_ref().map(|r| r[i]) {
                    Some(r) if r > 0 => r,
                    _ => uniform,
                };
                [255, r, 0, 255]
            })
            .collect();
        let mut levels = mips(w, h, px, false);
        roughen(&mut levels, &spread);
        write("_r", &levels, false, false, Format::BC7_UNORM_BLOCK, Format::ASTC_4x4_UNORM_BLOCK);
    }
    if let Some(e) = &o.emission {
        write("_e", &mips(w, h, e.clone(), true), true, false, Format::BC7_SRGB_BLOCK, Format::ASTC_4x4_SRGB_BLOCK);
    }
}
