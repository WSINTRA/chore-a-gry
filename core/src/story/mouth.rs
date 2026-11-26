//! Mouth tracks: how loud each recorded take is, every 10 ms, made once by the story pipeline
//! from `voice/takes/*` (`make`, with ffmpeg) and compiled in from `story/mouth/tracks.txt`.
//! While a take plays the page tells the game where it is (`hw.voicePos`), and the speaker's
//! jaw follows the track at that point, a little ahead (`face::track`; `harness/tasks/mouth.md`
//! M2, M7).
//!
//! Each take's loudness is scaled to its own range, from its noise floor (or 30 dB under its
//! peak, whichever is higher) to 2 dB under its peak, so a quiet take articulates as much as a
//! loud one. One printable character a frame, `'0'` (quiet) to `'o'` (its loudest): a line of
//! three seconds is about 300 bytes.
use std::collections::HashMap;
use std::sync::OnceLock;

/// Frames a second.
pub const RATE: f32 = 100.0;
/// How far ahead of the take's clock the mouth is read: in film the lips lead the sound a
/// little, and the jaw's own smoothing (`face::Rig::pose`) takes about as long again to follow.
pub const LEAD: f32 = 0.05;
/// Levels a frame (one character from `'0'`).
const LEVELS: u8 = 64;

const TRACKS: &str = include_str!("../../../story/mouth/tracks.txt");

fn tracks() -> &'static HashMap<&'static str, &'static [u8]> {
    static T: OnceLock<HashMap<&'static str, &'static [u8]>> = OnceLock::new();
    T.get_or_init(|| parse(TRACKS))
}

fn parse(text: &str) -> HashMap<&str, &[u8]> {
    text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(' ')).map(|(k, v)| (k, v.trim_end().as_bytes())).collect()
}

/// Is there a track for this take?
pub fn has(take: &str) -> bool {
    tracks().contains_key(take)
}

/// The take's loudness (0..1 of its own range) `secs` into it, or None with no track for it;
/// 0 before it starts and after it ends.
pub fn level(take: &str, secs: f32) -> Option<f32> {
    tracks().get(take).map(|t| sample(t, secs))
}

fn sample(t: &[u8], secs: f32) -> f32 {
    let at = secs * RATE;
    if !(0.0..=t.len() as f32).contains(&at) || t.is_empty() {
        return 0.0;
    }
    let i = at.floor() as usize;
    let f = at - i as f32;
    let v = |k: usize| t.get(k).map_or(0.0, |c| c.saturating_sub(b'0').min(LEVELS - 1) as f32 / (LEVELS - 1) as f32);
    v(i) * (1.0 - f) + v(i + 1) * f
}

/// Viseme tracks (`harness/tasks/mouth.md` M3): the mouth shapes Rhubarb Lip Sync hears in each
/// take, made offline by `harness/remote.sh lipsync` into `story/mouth/visemes.txt`, one line a
/// take: `<take> <hash of the recording> <time in 1/100 s><shape letter>...`.
const VISEMES: &str = include_str!("../../../story/mouth/visemes.txt");

/// How long the mouth takes to go from one shape to the next, centred on the change (M8: 60 to
/// 80 ms; the rig's own low-pass softens it a little more).
pub const BLEND: f32 = 0.07;

fn visemes() -> &'static HashMap<&'static str, Vec<(f32, char)>> {
    static V: OnceLock<HashMap<&'static str, Vec<(f32, char)>>> = OnceLock::new();
    V.get_or_init(|| parse_visemes(VISEMES))
}

fn parse_visemes(text: &str) -> HashMap<&str, Vec<(f32, char)>> {
    let mut out = HashMap::new();
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let mut it = l.split_whitespace();
        let (Some(id), Some(_hash), Some(t)) = (it.next(), it.next(), it.next()) else { continue };
        let mut keys = Vec::new();
        let mut num = 0u32;
        for c in t.chars() {
            match c {
                '0'..='9' => num = num * 10 + c.to_digit(10).unwrap_or(0),
                c if crate::face::Viseme::from_rhubarb(c).is_some() => {
                    keys.push((num as f32 / RATE, c));
                    num = 0;
                }
                _ => num = 0,
            }
        }
        out.insert(id, keys);
    }
    out
}

/// Is there a viseme track for this take?
pub fn has_visemes(take: &str) -> bool {
    visemes().contains_key(take)
}

/// The mouth's shape `secs` into the take, from its viseme track (None with no track): each
/// Rhubarb letter's `face::Viseme` (as far as `Viseme::amount` says), blended into the next over
/// `BLEND` about the change; at rest before the take and after its last shape.
pub fn viseme(take: &str, secs: f32) -> Option<crate::face::Shape> {
    visemes().get(take).map(|k| shape_at(k, secs))
}

fn shape_at(keys: &[(f32, char)], secs: f32) -> crate::face::Shape {
    use crate::face::{Shape, Viseme};
    let of = |i: usize| keys.get(i).map_or(Shape::default(), |&(_, c)| Shape::mix(Shape::default(), Viseme::from_rhubarb(c).unwrap_or_default().shape(), Viseme::amount(c)));
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let of_at = |i: isize| if i < 0 { Shape::default() } else { of(i as usize) };
    // the shape in force: the last that began at or before `secs` (rest before the first)
    let n = keys.partition_point(|k| k.0 <= secs) as isize;
    // each change, from shape i-1 to i at keys[i], blends over BLEND about it; but the lips are
    // together for the whole of an A (m, b, p: a closure is short and must be seen), so the
    // blend into one ends as it begins and the blend out of one starts as it ends
    let window = |i: isize| {
        let t = keys[i as usize].0;
        let (from, to) = (if i > 0 { keys[i as usize - 1].1 } else { 'X' }, keys[i as usize].1);
        match (from.to_ascii_uppercase(), to.to_ascii_uppercase()) {
            (_, 'A') => (t - BLEND, t),
            ('A', _) => (t, t + BLEND),
            _ => (t - BLEND * 0.5, t + BLEND * 0.5),
        }
    };
    for i in [n + 1, n, n - 1] {
        if i < 0 || i as usize >= keys.len() {
            continue;
        }
        let (lo, hi) = window(i);
        if (lo..hi).contains(&secs) {
            return Shape::mix(of_at(i - 1), of_at(i), ease((secs - lo) / (hi - lo)));
        }
    }
    of_at(n - 1)
}

/// A take's track from its samples (mono, `sr` a second): the RMS over 20 ms about every 10 ms
/// in dBFS, scaled to the take's own range and quantised.
pub fn encode(pcm: &[f32], sr: u32) -> String {
    let hop = (sr as f32 / RATE) as usize;
    if hop == 0 || pcm.is_empty() {
        return String::new();
    }
    let n = pcm.len().div_ceil(hop);
    let db: Vec<f32> = (0..n)
        .map(|i| {
            let (a, b) = ((i * hop).saturating_sub(hop), ((i + 1) * hop).min(pcm.len()));
            let s: f32 = pcm[a..b].iter().map(|x| x * x).sum();
            20.0 * ((s / (b - a).max(1) as f32).sqrt() + 1e-6).log10()
        })
        .collect();
    let peak = db.iter().copied().fold(f32::MIN, f32::max);
    let mut sorted = db.clone();
    sorted.sort_by(f32::total_cmp);
    let floor = sorted[sorted.len() / 20];
    let lo = (floor + 6.0).max(peak - 30.0);
    let hi = (peak - 2.0).max(lo + 1.0);
    db.iter().map(|d| (b'0' + (((d - lo) / (hi - lo)).clamp(0.0, 1.0) * (LEVELS - 1) as f32).round() as u8) as char).collect()
}

/// The story pipeline: a track for every take in `voice/takes` (decoded by ffmpeg), written to
/// `story/mouth/tracks.txt`. Without ffmpeg the file is left as it is.
pub fn make(root: &std::path::Path, takes: &[String]) -> Result<usize, String> {
    use std::process::Command;
    const SR: u32 = 16000;
    let mut out = String::from("# Mouth tracks (core/src/story/mouth.rs), made by the story pipeline from voice/takes: do not edit.\n# <take> <loudness every 10 ms, scaled to the take's own range, '0' quiet to 'o' its loudest>\n");
    let mut n = 0;
    let mut seen = std::collections::BTreeMap::new();
    for f in takes {
        let Some((id, ext)) = f.rsplit_once('.') else { continue };
        if !["wav", "ogg", "opus", "mp3", "m4a", "flac"].contains(&ext) || f.contains('/') {
            continue;
        }
        let r = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(root.join("voice/takes").join(f)).args(["-ac", "1", "-ar", &SR.to_string(), "-f", "f32le", "-"]).output().map_err(|e| format!("ffmpeg: {e}"))?;
        if !r.status.success() {
            return Err(format!("ffmpeg could not read voice/takes/{f}: {}", String::from_utf8_lossy(&r.stderr)));
        }
        let pcm: Vec<f32> = r.stdout.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        seen.insert(id.to_string(), encode(&pcm, SR));
    }
    for (id, t) in seen {
        out.push_str(&format!("{id} {t}\n"));
        n += 1;
    }
    let p = root.join("story/mouth/tracks.txt");
    std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::write(p, out).map_err(|e| e.to_string())?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Five syllables a second with a short closure between them, at a quiet or a loud level.
    fn speech(gain: f32) -> Vec<f32> {
        (0..16000).map(|i| {
            let t = i as f32 / 16000.0;
            let syl = (t * 5.0).fract();
            let env = if syl < 0.7 { (syl / 0.7 * std::f32::consts::PI).sin() } else { 0.0 };
            gain * env * (t * 2.0 * std::f32::consts::PI * 180.0).sin() + 1e-4 * ((i * 7919 % 13) as f32 - 6.0)
        }).collect()
    }

    #[test]
    fn a_track_opens_on_each_syllable_and_shuts_between_them_quiet_or_loud() {
        for gain in [0.05, 0.6] {
            let t = encode(&speech(gain), 16000);
            assert_eq!(t.len(), 100, "one frame every 10 ms");
            let b = t.as_bytes();
            // the middle of a syllable (0.07 s in) and its closure (0.17 s in)
            for k in 0..5 {
                assert!(sample(b, k as f32 * 0.2 + 0.07) > 0.85, "gain {gain}: syllable {k} {t}");
                assert!(sample(b, k as f32 * 0.2 + 0.175) < 0.3, "gain {gain}: closure {k} {t}");
            }
            assert_eq!(sample(b, -0.1), 0.0);
            assert_eq!(sample(b, 1.2), 0.0);
        }
    }

    #[test]
    fn a_viseme_track_reads_and_blends_about_each_change() {
        use crate::face::{Shape, Viseme};
        let v = parse_visemes("# x\n01-out.l1 3fa2c1d0 0X10A20D40E60X\n");
        let k = &v["01-out.l1"];
        assert_eq!(k, &vec![(0.0, 'X'), (0.1, 'A'), (0.2, 'D'), (0.4, 'E'), (0.6, 'X')]);
        let mbp = Viseme::Closed.shape();
        let ah = Viseme::Open.shape();
        // held in the middle of a shape; at rest before the take and after its last shape
        assert_eq!(shape_at(k, 0.15), mbp);
        assert_eq!(shape_at(k, -0.5), Shape::default());
        assert_eq!(shape_at(k, 0.9), Shape::default());
        // an A (lips together) is held for the whole of its time: the blend into it ends as it
        // begins, the blend out of it starts as it ends
        assert_eq!(shape_at(k, 0.1), mbp);
        assert_eq!(shape_at(k, 0.1999), mbp);
        assert!((shape_at(k, 0.1 - BLEND / 2.0).press - 0.5).abs() < 1e-4);
        assert_eq!(shape_at(k, 0.1 - BLEND - 0.001), Shape::default());
        assert_eq!(shape_at(k, 0.2 + BLEND + 0.001), ah);
        // any other change: half way at it, all the way BLEND/2 either side
        let mid = shape_at(k, 0.4);
        assert!((mid.jaw - (ah.jaw + Shape::mix(Shape::default(), Viseme::Round.shape(), Viseme::amount('E')).jaw) / 2.0).abs() < 1e-4, "{mid:?}");
        assert_eq!(shape_at(k, 0.4 - BLEND / 2.0 - 0.001), ah);
        // and smoothly: no step bigger than a 10 ms frame's share of the change
        let mut last = shape_at(k, 0.0);
        for i in 1..700 {
            let s = shape_at(k, i as f32 * 0.001);
            assert!((s.press - last.press).abs() < 0.04 && (s.jaw - last.jaw).abs() < 0.04, "at {} ms", i);
            last = s;
        }
    }

    #[test]
    fn every_take_has_a_viseme_track() {
        let manifest = include_str!("../../../voice/manifest.json");
        let start = manifest.find("\"takes\"").unwrap();
        let end = start + manifest[start..].find('}').unwrap();
        let mut n = 0;
        for l in manifest[start..end].lines().skip(1) {
            if let Some(id) = l.trim().strip_prefix('"').and_then(|s| s.split_once('"')).map(|s| s.0) {
                assert!(has_visemes(id), "no viseme track for {id}: run harness/remote.sh lipsync");
                assert!(viseme(id, 0.5).is_some());
                n += 1;
            }
        }
        assert!(n > 100, "{n} takes read from the manifest");
        // and every track reads, from the take's start (07-the-approach.d1's recording is a
        // 0.28 s blip, so its track is rest alone)
        assert!(visemes().values().all(|k| k.first().is_some_and(|f| f.0 == 0.0)), "a viseme track that does not start with the take");
        assert!(visemes().values().filter(|k| k.len() >= 2).count() + 1 >= visemes().len());
    }

    #[test]
    fn the_compiled_tracks_read() {
        let p = parse("# x\n01-out.l1 0o0\n");
        assert_eq!(p["01-out.l1"], b"0o0");
        assert!((sample(p["01-out.l1"], 0.01) - 1.0).abs() < 1e-6);
        assert!((sample(p["01-out.l1"], 0.015) - 0.5).abs() < 1e-3);
        // every take the manifest lists has one (the pipeline makes them together)
        let manifest = include_str!("../../../voice/manifest.json");
        let start = manifest.find("\"takes\"").unwrap();
        let end = start + manifest[start..].find('}').unwrap();
        for l in manifest[start..end].lines().skip(1) {
            if let Some(id) = l.trim().strip_prefix('"').and_then(|s| s.split_once('"')).map(|s| s.0) {
                assert!(has(id), "no mouth track for {id}: run the story pipeline (node harness/story.mjs)");
            }
        }
    }
}
