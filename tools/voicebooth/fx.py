"""Voice post-production presets: re-make a scene's takes through EQ / compression chains for A/B.

    python tools/voicebooth/fx.py 01-out                 # every recorded take of the scene, every preset
    python tools/voicebooth/fx.py 01-out --take 01-out.n0 --preset C-eq-comp
    python tools/voicebooth/fx.py 01-out --spectra       # also draw a spectrum image per take and preset

Each take is made from its newest RAW upload (voice/raw/<take>.<stamp>.<ext>), never from the
already-processed voice/takes/<take>.opus, so nothing is processed twice. voice/takes/ and
voice/raw/ are only read. Output: voice/fx/<preset>/<take>.opus (mono, 48 kHz, Opus 64k voip, the
same encoding as the booth), plus voice/fx/index.json with what was measured.

Every preset starts from the same common stage (the booth's own 70 Hz high-pass and silence trim,
so every version of a take has the same length and the booth can switch between them at the same
playback position), then a gain to -23 LUFS so the compressor and de-esser thresholds mean the same
thing on a quiet take and a loud one, then the preset's chain, then a gain to TARGET_LUFS so the
comparison is not biased by volume.

The EQ follows https://www.musicguymixing.com/eq-for-voice-over/ (high-pass 80 Hz 24 dB/oct, cut
boom around 250 Hz, cut boxiness around 500 Hz, small presence boost around 5 kHz, de-ess 5-8 kHz,
low-pass 18-20 kHz 24 dB/oct); the article gives no compression or limiter settings, so those are
conventional voice-over values set from measurements of these takes (see PRESETS).
"""
import argparse
import datetime
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
SCRIPTS = REPO / "voice" / "scripts"
TAKES = REPO / "voice" / "takes"
RAW = REPO / "voice" / "raw"
FX = REPO / "voice" / "fx"
INDEX = FX / "index.json"

TARGET_LUFS = -18.0       # the booth's upload target; every preset is matched to it
STAGE_LUFS = -23.0        # level the preset chains see, so their thresholds are level-independent
TOLERANCE = 0.2           # re-trim the final gain until the encoded file is this close to TARGET_LUFS

# The booth's upload chain up to (not including) its loudnorm: 70 Hz high-pass, silence trimmed at both ends.
_TRIM = "silenceremove=start_periods=1:start_threshold=-50dB:start_silence=0.15"
# the record key's click: 500 ms fades on the raw recording's ends (as the booth does on upload)
_KEY_FADES = "afade=t=in:d=0.5,areverse,afade=t=in:d=0.5,areverse"
_EDGE_FADES = "afade=t=in:d=0.03,areverse,afade=t=in:d=0.03,areverse"  # no click at the cut ends
COMMON = f"{_KEY_FADES},highpass=f=70,{_TRIM},areverse,{_TRIM},areverse"

_EQ = [
    "highpass=f=80:poles=2", "highpass=f=80:poles=2",   # 80 Hz, 24 dB/oct (two 12 dB/oct stages)
    "equalizer=f=250:t=q:w=1.2:g=-3",                   # boom / mud
    "equalizer=f=500:t=q:w=1.4:g=-2.5",                 # boxiness
    "equalizer=f=5000:t=q:w=0.8:g=3",                   # presence / clarity
    "lowpass=f=18000:poles=2", "lowpass=f=18000:poles=2",
]
_COMP = "acompressor=threshold=-24dB:ratio=3:attack=10:release=150:knee=2:makeup=1"
# Split-band de-esser: only the band above 4.5 kHz is compressed, and only on sibilant peaks.
_DEESS = ("acrossover=split=4500:order=4th[lo][hi];"
          "[hi]acompressor=threshold=-32dB:ratio=3:attack=1:release=60:knee=1.5[hc];"
          "[lo][hc]amix=inputs=2:normalize=0")
_LIMIT = "alimiter=limit=-1.5dB:attack=5:release=50:level=0:latency=1"
# Without compression these takes peak up to 1.5 dB over full scale once matched to -18 LUFS (their
# peaks sit ~17 dB above their loudness), which would clip, so A, B and C get a ceiling that only
# touches those few peaks.
_CEIL = "alimiter=limit=-1dB:attack=2:release=30:level=0:latency=1"

# id -> name, plain-words chain, `pre` (runs at STAGE_LUFS), `post` (runs after the gain to TARGET_LUFS).
PRESETS = {
    "A-original": {
        "name": "A · original",
        "words": "The raw take as recorded: the booth's 70 Hz high-pass and silence trim, nothing else. "
                 "Matched to -18 LUFS with a plain gain change (the booth's loudnorm is left out: it rides the level "
                 "and misses -18 by up to 5 LU on short lines); a -1 dB ceiling catches the few peaks that would clip.",
        "pre": [],
        "post": [_CEIL],
    },
    "B-eq": {
        "name": "B · EQ",
        "words": "EQ only, from the article: high-pass 80 Hz (steep), -3 dB at 250 Hz (boom, and the room hum), "
                 "-2.5 dB at 500 Hz (boxiness), +3 dB around 5 kHz (presence), low-pass 18 kHz. "
                 "Matched to -18 LUFS with a plain gain change; a -1 dB ceiling catches the few peaks that would clip.",
        "pre": _EQ,
        "post": [_CEIL],
    },
    "C-eq-comp": {
        "name": "C · EQ + comp",
        "words": "B's EQ, then a compressor: 3:1 above -24 dBFS, soft knee, 10 ms attack, 150 ms release "
                 "(about 2-3 dB off ordinary syllables, 6-7 dB off the loudest). Matched to -18 LUFS, "
                 "with the same -1 dB ceiling as B.",
        "pre": _EQ + [_COMP],
        "post": [_CEIL],
    },
    "D-broadcast": {
        "name": "D · broadcast",
        "words": "B's EQ, a de-esser (above 4.5 kHz only, 3:1 on sibilant peaks), C's compressor, then a "
                 "limiter holding peaks at -1.5 dB. Matched to -18 LUFS.",
        "pre": _EQ + [_DEESS, _COMP],
        "post": [_LIMIT],
    },
}

_RAW_RE = re.compile(r"^(?P<take>[0-9]{2}-[a-z0-9-]+\.[a-z0-9_-]+)\.(?P<stamp>[0-9]{8}-[0-9]{6})\.[a-z0-9]+$")


def chain_text(preset_id):
    """The full ffmpeg chain of a preset, with placeholders for the two measured gains."""
    p = PRESETS[preset_id]
    return ",".join([COMMON, "volume=<to -23 LUFS>"] + p["pre"] + ["volume=<to -18 LUFS>"] + p["post"])


def scene_takes(scene_id):
    path = SCRIPTS / f"{scene_id}.txt"
    if not path.exists():
        sys.exit(f"no script {path}")
    return re.findall(r"^take\s{2,}(\S+)\s*$", path.read_text(encoding="utf-8"), re.M)


def newest_raw(take):
    found = [(m.group("stamp"), p) for p in RAW.glob(f"{take}.*")
             if p.is_file() and (m := _RAW_RE.match(p.name)) and m.group("take") == take]
    return max(found)[1] if found else None


def ffmpeg(*args):
    res = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-y", *args], capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(f"ffmpeg failed: {res.stderr.strip()[-600:]}")
    return res.stderr


def measure(path):
    """Integrated loudness (LUFS), loudness range (LU), true peak (dBTP), sample peak (dBFS), seconds."""
    err = ffmpeg("-i", str(path), "-af", "aresample=48000,ebur128=peak=true+sample,"
                 "astats=measure_perchannel=none:measure_overall=Number_of_samples",
                 "-f", "null", "-")
    summ = err[err.rfind("Summary:"):]
    num = lambda pat, s=summ: float(re.search(pat, s).group(1))
    out = {"lufs": num(r"I:\s+(-?[\d.inf]+) LUFS"), "lra": num(r"LRA:\s+([\d.]+) LU"),
           "true_peak": num(r"True peak:\s+Peak:\s+(-?[\d.inf]+) dBFS"),
           "sample_peak": num(r"Sample peak:\s+Peak:\s+(-?[\d.inf]+) dBFS")}
    n = re.search(r"Number of samples:\s+(\d+)", err)
    out["seconds"] = round(int(n.group(1)) / 48000, 3) if n else None
    return out


def wav(src, dst, filters):
    ffmpeg("-i", str(src), "-ac", "1", "-ar", "48000", "-af", ",".join(filters) or "anull", "-c:a", "pcm_f32le", str(dst))


def opus(src, dst):
    ffmpeg("-i", str(src), "-ac", "1", "-ar", "48000", "-c:a", "libopus", "-b:a", "64k", "-application", "voip", str(dst))


def make(take, raw, preset_id, tmp: Path):
    """Process one take through one preset; returns the measurements of the written .opus."""
    p = PRESETS[preset_id]
    common = tmp / f"{take}.common.wav"
    if not common.exists():
        wav(raw, common, [COMMON])
    stage_gain = STAGE_LUFS - measure(common)["lufs"]
    staged = tmp / f"{take}.{preset_id}.pre.wav"
    wav(common, staged, [f"volume={stage_gain:.3f}dB"] + p["pre"])
    gain = TARGET_LUFS - measure(staged)["lufs"]
    out = FX / preset_id / f"{take}.opus"
    out.parent.mkdir(parents=True, exist_ok=True)
    part = out.with_name(f".{take}.tmp.opus")
    for _ in range(5):
        final = tmp / f"{take}.{preset_id}.final.wav"
        wav(staged, final, [f"volume={gain:.3f}dB"] + p["post"] + [_EDGE_FADES])
        opus(final, part)
        m = measure(part)
        if abs(m["lufs"] - TARGET_LUFS) <= TOLERANCE:
            break
        gain += TARGET_LUFS - m["lufs"]      # the limiter / encoder moved it: correct and redo
    part.replace(out)
    m.update(stage_gain_db=round(stage_gain, 2), final_gain_db=round(gain, 2))
    return m


def spectrum(src, png):
    ffmpeg("-i", str(src), "-ac", "1", "-ar", "48000", "-lavfi",
           "showspectrumpic=s=1200x500:scale=log:fscale=log:legend=1:color=intensity", str(png))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("scene", help="scene id, e.g. 01-out")
    ap.add_argument("--take", action="append", help="only this take (repeatable)")
    ap.add_argument("--preset", action="append", choices=list(PRESETS), help="only this preset (repeatable)")
    ap.add_argument("--spectra", action="store_true", help="also write voice/fx/spectra/<take>.<preset>.png (and .raw.png)")
    a = ap.parse_args()

    takes = [t for t in scene_takes(a.scene) if not a.take or t in a.take]
    presets = a.preset or list(PRESETS)
    index = json.loads(INDEX.read_text()) if INDEX.exists() else {}
    rows = []
    with tempfile.TemporaryDirectory(prefix="voicefx-") as td:
        tmp = Path(td)
        for take in takes:
            raw = newest_raw(take)
            if not raw:
                continue
            before = measure(raw)
            entry = index.get(take, {})
            if entry.get("raw") != raw.name:
                entry = {"presets": {}}
            entry.update(raw=raw.name, raw_measure=before, made_at=datetime.datetime.now().isoformat(timespec="seconds"))
            print(f"{take}  raw {raw.name}: {before['lufs']:.1f} LUFS, TP {before['true_peak']:.1f} dBTP, "
                  f"LRA {before['lra']:.1f} LU, {before['seconds']} s")
            if a.spectra:
                (FX / "spectra").mkdir(parents=True, exist_ok=True)
                spectrum(raw, FX / "spectra" / f"{take}.raw.png")
            for pid in presets:
                m = make(take, raw, pid, tmp)
                entry["presets"][pid] = m
                rows.append((take, pid, m))
                print(f"   {pid:12s} {m['lufs']:6.1f} LUFS  TP {m['true_peak']:5.1f} dBTP  peak {m['sample_peak']:5.1f} dBFS  "
                      f"LRA {m['lra']:4.1f} LU  {m['seconds']} s")
                if a.spectra:
                    spectrum(FX / pid / f"{take}.opus", FX / "spectra" / f"{take}.{pid}.png")
            index[take] = entry
    FX.mkdir(parents=True, exist_ok=True)
    INDEX.write_text(json.dumps(index, indent=1, sort_keys=True) + "\n")
    bad = [(t, p, m["lufs"]) for t, p, m in rows if abs(m["lufs"] - TARGET_LUFS) > 0.5]
    print(f"{len(rows)} files, target {TARGET_LUFS} LUFS" + (f"; OFF TARGET: {bad}" if bad else "; all within ±0.5 LU"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
