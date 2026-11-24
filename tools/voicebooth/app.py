"""Voice booth: record the story's takes from the browser.

Lists every scene's takes from voice/scripts/, shows the scene's audition video (if
harness/cutscenes.mjs has rendered it) with each line's window, records from the microphone in
the page, and hands each recording to ffmpeg, which writes voice/takes/<take>.opus (mono, 48 kHz,
Opus 64 kb/s, high-passed, silence trimmed at both ends, loudness-normalised). The raw upload is
kept in voice/raw/ (ignored by git), and a take that is recorded again moves to voice/raw/old/.

    pip install -r tools/voicebooth/requirements.txt
    python tools/voicebooth/app.py          # http://127.0.0.1:4180/

A take that tools/voicebooth/fx.py has re-made through its post-production presets
(voice/fx/<preset>/<take>.opus) gets a Compare row on the page to A/B them.

Afterwards run the story pipeline (node harness/story.mjs) so voice/manifest.json lists the new
takes and the game plays them.
"""
import datetime
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

from fastapi import FastAPI, File, HTTPException, UploadFile
from fastapi.responses import FileResponse, HTMLResponse
from fastapi.staticfiles import StaticFiles

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fx  # noqa: E402  (the post-production presets; stdlib only)
REPO = HERE.parent.parent
SCRIPTS = REPO / "voice" / "scripts"
TAKES = REPO / "voice" / "takes"
RAW = REPO / "voice" / "raw"
CUTS = REPO / "harness" / "out" / "cutscenes"
AUDIO_EXT = (".opus", ".wav", ".ogg", ".mp3", ".m4a", ".flac")
# 500 ms fades on the raw recording's own ends take out the click of the record key (pressed
# before speaking, released after), then a 30 ms fade on the trimmed take's ends so its cut
# edges do not click. areverse lets the fade-out be written without knowing the length.
FADE_S = 0.5
KEY_FADES = f"afade=t=in:d={FADE_S},areverse,afade=t=in:d={FADE_S},areverse"
EDGE_FADES = "afade=t=in:d=0.03,areverse,afade=t=in:d=0.03,areverse"
TAKE_RE = re.compile(r"^[0-9]{2}-[a-z0-9-]+\.[a-z0-9_-]+$")


def parse_script(path: Path):
    text = path.read_text(encoding="utf-8")
    head = text.split("\n", 1)[0]
    m = re.match(r'VOICE SCRIPT: (\S+) "([^"]*)" \(act (\d+), beat (\d+)\)', head)
    scene = {"id": path.stem, "title": m.group(2) if m else path.stem,
             "act": int(m.group(3)) if m else 0, "beat": int(m.group(4)) if m else 0,
             "draft": "DRAFT" in head, "takes": []}
    for block in re.split(r"\n\s*\n", text):
        fields = {}
        for line in block.split("\n"):
            km = re.match(r"^(take|speaker|line|romanes|note)\s{2,}(.*)$", line)
            if km:
                fields[km.group(1)] = km.group(2).strip()
        if "take" in fields:
            sp = fields.get("speaker", "")
            sm = re.match(r"^(.*?) \(([^)]*)\)$", sp)
            fields["speaker_name"], fields["voice"] = (sm.group(1), sm.group(2)) if sm else (sp, sp)
            scene["takes"].append(fields)
    return scene


def recorded(take: str):
    for ext in AUDIO_EXT:
        p = TAKES / f"{take}{ext}"
        if p.exists():
            return p
    return None


def timings(scene_id: str):
    j = CUTS / f"{scene_id}.json"
    if not j.exists():
        return {}
    try:
        return {l["take"]: {"start": l["start"], "end": l["end"]} for l in json.loads(j.read_text())["lines"]}
    except (KeyError, ValueError):
        return {}


def fx_versions(take: str, index=None):
    """The fx presets made for a take: [{id, name, words, chain, url, lufs, true_peak}], and whether they are
    stale (made from an older raw upload than the take's newest one)."""
    if index is None:
        try:
            index = json.loads(fx.INDEX.read_text())
        except (OSError, ValueError):
            index = {}
    entry = index.get(take, {})
    out = []
    for pid, p in fx.PRESETS.items():
        f = fx.FX / pid / f"{take}.opus"
        if not f.exists():
            continue
        m = entry.get("presets", {}).get(pid, {})
        out.append({"id": pid, "name": p["name"], "words": p["words"], "chain": fx.chain_text(pid),
                    "url": f"/api/takes/{take}/fx/{pid}?v={int(f.stat().st_mtime)}",
                    "lufs": m.get("lufs"), "true_peak": m.get("true_peak")})
    raw = fx.newest_raw(take)
    stale = bool(out) and (raw is None or entry.get("raw") != raw.name)
    return out, stale


def scenes():
    return [parse_script(p) for p in sorted(SCRIPTS.glob("*.txt"))]


app = FastAPI(title="Voice booth")
if CUTS.exists():
    app.mount("/cutscenes", StaticFiles(directory=CUTS), name="cutscenes")


@app.get("/", response_class=HTMLResponse)
def page():
    return (HERE / "booth.html").read_text(encoding="utf-8")


@app.get("/api/scenes")
def list_scenes():
    out = []
    for s in scenes():
        n = sum(1 for t in s["takes"] if recorded(t["take"]))
        out.append({k: s[k] for k in ("id", "title", "act", "beat", "draft")} | {"takes": len(s["takes"]), "recorded": n})
    return out


@app.get("/api/scenes/{scene_id}")
def get_scene(scene_id: str):
    path = SCRIPTS / f"{scene_id}.txt"
    if not re.match(r"^[0-9]{2}-[a-z0-9-]+$", scene_id) or not path.exists():
        raise HTTPException(404, "no such scene")
    s = parse_script(path)
    tm = timings(scene_id)
    try:
        index = json.loads(fx.INDEX.read_text())
    except (OSError, ValueError):
        index = {}
    for t in s["takes"]:
        r = recorded(t["take"])
        t["recorded"] = r.name if r else None
        t["recorded_at"] = datetime.datetime.fromtimestamp(r.stat().st_mtime).isoformat(timespec="seconds") if r else None
        t["window"] = tm.get(t["take"])
        t["fx"], t["fx_stale"] = fx_versions(t["take"], index) if r else ([], False)
    s["video"] = f"/cutscenes/{scene_id}.mp4" if (CUTS / f"{scene_id}.mp4").exists() else None
    return s


@app.get("/api/takes/{take}/audio")
def take_audio(take: str):
    if not TAKE_RE.match(take):
        raise HTTPException(400, "bad take id")
    r = recorded(take)
    if not r:
        raise HTTPException(404, "not recorded")
    return FileResponse(r, headers={"Cache-Control": "no-store"})


@app.get("/api/takes/{take}/fx")
def take_fx(take: str):
    if not TAKE_RE.match(take):
        raise HTTPException(400, "bad take id")
    presets, stale = fx_versions(take)
    return {"take": take, "stale": stale, "target_lufs": fx.TARGET_LUFS, "presets": presets}


@app.get("/api/takes/{take}/fx/{preset}")
def take_fx_audio(take: str, preset: str):
    if not TAKE_RE.match(take) or preset not in fx.PRESETS:
        raise HTTPException(400, "bad take or preset id")
    f = fx.FX / preset / f"{take}.opus"
    if not f.exists():
        raise HTTPException(404, "not made: run tools/voicebooth/fx.py")
    return FileResponse(f, media_type="audio/ogg", headers={"Cache-Control": "max-age=3600"})  # url carries ?v=mtime


@app.post("/api/takes/{take}")
async def upload_take(take: str, audio: UploadFile = File(...)):
    if not TAKE_RE.match(take):
        raise HTTPException(400, "bad take id")
    script = SCRIPTS / f"{take.rsplit('.', 1)[0]}.txt"
    if not script.exists() or not any(t["take"] == take for t in parse_script(script)["takes"]):
        raise HTTPException(404, "no such take")
    RAW.mkdir(parents=True, exist_ok=True)
    stamp = datetime.datetime.now().strftime("%Y%m%d-%H%M%S")
    ext = {"audio/webm": ".webm", "audio/ogg": ".ogg", "audio/mp4": ".m4a", "audio/wav": ".wav"}.get(
        (audio.content_type or "").split(";")[0], ".webm")
    raw = RAW / f"{take}.{stamp}{ext}"
    with raw.open("wb") as f:
        shutil.copyfileobj(audio.file, f)
    return process(take, raw, stamp)


def process(take: str, raw: Path, stamp: str):
    """Run one raw recording through the booth's chain into voice/takes/<take>.opus; the take it
    replaces goes to voice/raw/old/."""
    out = TAKES / f"{take}.opus"
    tmp = TAKES / f".{take}.tmp.opus"
    trim = "silenceremove=start_periods=1:start_threshold=-50dB:start_silence=0.15"
    filters = f"{KEY_FADES},highpass=f=70,{trim},areverse,{trim},areverse,loudnorm=I=-18:TP=-1.5:LRA=11,{EDGE_FADES}"
    cmd = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", str(raw), "-ac", "1", "-ar", "48000",
           "-af", filters, "-c:a", "libopus", "-b:a", "64k", "-application", "voip", str(tmp)]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0 or not tmp.exists() or tmp.stat().st_size == 0:
        tmp.unlink(missing_ok=True)
        raise HTTPException(500, f"ffmpeg failed: {res.stderr.strip()[-400:]}")
    old = recorded(take)
    if old:
        (RAW / "old").mkdir(exist_ok=True)
        old.rename(RAW / "old" / f"{old.stem}.{stamp}{old.suffix}")
    tmp.rename(out)
    probe = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(out)],
                           capture_output=True, text=True)
    try:
        dur = round(float(probe.stdout.strip()), 2)
    except ValueError:
        dur = None
    return {"ok": True, "take": take, "file": out.name, "seconds": dur, "bytes": out.stat().st_size}


def reprocess(scene_id: str):
    """Re-run a scene's takes from their newest raw recording (after the chain changes)."""
    stamp = datetime.datetime.now().strftime("%Y%m%d-%H%M%S")
    for t in parse_script(SCRIPTS / f"{scene_id}.txt")["takes"]:
        raws = sorted(p for p in RAW.glob(f"{t['take']}.*") if p.is_file() and p.suffix in (".webm", ".ogg", ".m4a", ".wav"))
        if raws:
            print(process(t["take"], raws[-1], stamp))


if __name__ == "__main__":
    import sys
    if len(sys.argv) == 3 and sys.argv[1] == "--reprocess":
        reprocess(sys.argv[2])
    else:
        import uvicorn
        uvicorn.run(app, host="127.0.0.1", port=4180)
