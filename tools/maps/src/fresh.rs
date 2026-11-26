//! What each file in `game/assets-webgpu/` was made from: `game/assets-webgpu/sources.txt`, one
//! line per derived file, `<derived> <source>=<hash> [<source>=<hash> ...]`, the derived file's
//! path under `game/assets-webgpu/` and each source's path under the repository with a hash of
//! its bytes (FNV-1a, 64 bits, in hex).
//!
//! `tools/maps` remakes a file when it is missing or a source's hash differs from the one written
//! beside it, not by modification times (a git checkout gives every file the time it was checked
//! out). The core's test `meshgen::tests::the_webgpu_assets_are_made_from_the_delivered_ones`
//! reads the same file and fails, naming this tool, when a bake has changed `game/assets/` and
//! the maps were not made again.
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

pub const FILE: &str = "sources.txt";

/// FNV-1a over the file's bytes. (The core's test computes the same.)
pub fn hash(p: &Path) -> String {
    let b = fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for x in b {
        h = (h ^ x as u64).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

pub struct Sources {
    root: PathBuf,
    /// what the file said when the run began
    old: HashMap<String, String>,
    /// what it will say: the old lines, with those of the files looked at in this run replaced
    new: BTreeMap<String, String>,
    hashes: HashMap<PathBuf, String>,
    /// `--record`: write down what every file is made from without making anything
    record: bool,
}

impl Sources {
    pub fn load(root: &Path, record: bool) -> Sources {
        let t = fs::read_to_string(root.join("game/assets-webgpu").join(FILE)).unwrap_or_default();
        let old: HashMap<String, String> = t.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(' ')).map(|(d, s)| (d.to_string(), s.to_string())).collect();
        Sources { root: root.to_path_buf(), new: old.iter().map(|(k, v)| (k.clone(), v.clone())).collect(), old, hashes: HashMap::new(), record }
    }

    fn line(&mut self, sources: &[&Path]) -> String {
        let mut parts = vec![];
        for s in sources {
            let h = self.hashes.entry(s.to_path_buf()).or_insert_with(|| hash(s)).clone();
            let rel = s.strip_prefix(&self.root).unwrap_or(s).to_string_lossy().replace('\\', "/");
            parts.push(format!("{rel}={h}"));
        }
        parts.join(" ")
    }

    /// Whether `derived` (a path under `game/assets-webgpu/`) must be made again from `sources`:
    /// it is missing, or what it was made from has changed. Writes down what it is made from now,
    /// for when the run ends (the caller makes it if this says so). With `--record`, never.
    pub fn stale(&mut self, derived: &str, sources: &[&Path]) -> bool {
        let line = self.line(sources);
        let missing = !self.root.join("game/assets-webgpu").join(derived).exists();
        let changed = self.old.get(derived) != Some(&line);
        self.new.insert(derived.to_string(), line);
        !self.record && (missing || changed)
    }

    /// Forgets what `derived` was made from, so that the next run makes it again (`--full` writes
    /// maps that are not the shipped ones).
    pub fn forget(&mut self, derived: &str) {
        self.new.remove(derived);
    }

    /// Writes the file, leaving out the derived files that no longer exist.
    pub fn save(&self) {
        let dir = self.root.join("game/assets-webgpu");
        let mut out = String::from("# What each file here was made from (tools/maps/src/fresh.rs): <file> <source>=<FNV-1a 64 of its bytes> ...\n");
        for (d, s) in self.new.iter().filter(|(d, _)| dir.join(d).exists()) {
            out += &format!("{d} {s}\n");
        }
        fs::write(dir.join(FILE), out).expect("sources.txt");
    }
}
