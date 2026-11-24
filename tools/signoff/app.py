"""Story sign-off: serves SIGNOFF.md as a page with an approve / change / cut choice and a notes
box on every item, and saves each decision as it is made to story/signoff.json.

    pip install fastapi uvicorn
    python tools/signoff/app.py            # http://127.0.0.1:4178/

The page is rebuilt from SIGNOFF.md at start-up (node tools/signoff/tohtml.mjs).
"""
import datetime
import html
import json
import re
import subprocess
import tempfile
from pathlib import Path
from typing import Optional

from fastapi import FastAPI
from fastapi.responses import HTMLResponse, JSONResponse
from pydantic import BaseModel

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
SRC = HERE / "SIGNOFF.md"
STORE = REPO / "story" / "signoff.json"
MARK = "☐ approve ☐ change ☐ cut"


def strip_md(s: str) -> str:
    s = re.sub(r"[*`\"]", "", s)
    return re.sub(r"\s+", " ", s).strip()


def items_and_source():
    """Number every decision mark (not ones quoted in backticks) and find a label for each:
    the first cell of its table row, or the bold text before it on a paragraph line."""
    out, items, heading = [], [], ""
    for line in SRC.read_text(encoding="utf-8").split("\n"):
        if line.startswith("#"):
            heading = line.lstrip("# ").strip()
        if MARK in line and f"`{MARK}`" not in line:
            if line.lstrip().startswith("|"):
                cells = [strip_md(c) for c in line.strip().strip("|").split("|")]
                label = cells[0] + (" " + cells[1] if cells[0].isdigit() and len(cells) > 1 else "")
                line = re.sub(r"\|\s*\|\s*$", "|", line.rstrip())  # the empty notes cell
            else:
                m = re.match(r"\s*\*\*(.+?)\*\*", line)
                label = strip_md(m.group(1)) if m else strip_md(line.split(MARK)[0])
                line = re.sub(r"\.?\s*Notes:\s*_+", "", line)
            n = len(items)
            items.append({"id": f"i{n:03d}", "label": label, "section": heading})
            line = line.replace(MARK, f"SOMARK{n:03d}")
        out.append(line)
    return items, "\n".join(out)


def build_page():
    items, src = items_and_source()
    with tempfile.TemporaryDirectory() as d:
        md, page = Path(d) / "s.md", Path(d) / "s.html"
        md.write_text(src, encoding="utf-8")
        subprocess.run(["node", str(HERE / "tohtml.mjs"), str(md), str(page)], check=True, capture_output=True)
        text = page.read_text(encoding="utf-8")

    def widget(m):
        it = items[int(m.group(1))]
        k, lab = it["id"], html.escape(it["label"], quote=True)
        radios = "".join(
            f'<label class="c-{c}"><input type="radio" name="{k}" value="{c}">{c}</label>' for c in ("approve", "change", "cut")
        )
        return (f'<span class="so" data-k="{k}" data-label="{lab}">{radios}'
                f'<textarea rows="1" placeholder="notes / changed wording" data-notes="{k}"></textarea>'
                f'<span class="saved" aria-live="polite"></span></span>')

    text = re.sub(r"SOMARK(\d{3})", widget, text)
    text = text.replace("<title>Story Sign-off</title>", "<title>Story Sign-off</title>" + STYLE)
    text = text.replace("<main>", "<main>" + BAR, 1).replace("</body>", SCRIPT + "</body>")
    return items, text


STYLE = """<style>
.so{display:inline-flex;flex-wrap:wrap;gap:6px;align-items:center}
.so label{display:inline-flex;align-items:center;gap:3px;padding:2px 8px;border:1px solid var(--line);border-radius:12px;cursor:pointer;font-size:12.5px;white-space:nowrap;background:var(--panel)}
.so input{margin:0}
.so label.on.c-approve{background:#2e8b57;color:#fff;border-color:#2e8b57}
.so label.on.c-change{background:#d68910;color:#fff;border-color:#d68910}
.so label.on.c-cut{background:#c0392b;color:#fff;border-color:#c0392b}
.so textarea{flex:1 1 220px;min-width:180px;font-family:inherit;font-size:13px;line-height:1.4;padding:4px 6px;border:1px solid var(--line);border-radius:6px;background:var(--bg);color:var(--fg);resize:vertical}
.so .saved{font-size:11px;color:var(--mute);min-width:40px}
.bar{position:sticky;top:0;z-index:5;display:flex;flex-wrap:wrap;gap:8px 16px;align-items:center;padding:10px 14px;margin:-8px 0 16px;background:var(--panel);border:1px solid var(--line);border-radius:10px;font-size:14px}
.bar .prog{flex:1;height:8px;background:var(--code);border-radius:4px;overflow:hidden}.bar .prog span{display:block;height:100%;background:#2e8b57;width:0}
.bar a{color:var(--accent);white-space:nowrap}.bar #tally,.bar #count{white-space:nowrap}.bar .prog{min-width:160px}
td .so{min-width:300px}
</style>"""

BAR = """<div class="bar"><b id="count">0 / 0 decided</b><span class="prog"><span id="pbar"></span></span>
<span id="tally"></span><a href="/api/decisions" target="_blank">saved decisions (JSON)</a>
<a href="#" id="next">next undecided ↓</a></div>"""

SCRIPT = """<script>
const sos=[...document.querySelectorAll('.so')];
function tally(st){const v=Object.values(st);const d=v.filter(x=>x.choice).length;
 document.getElementById('count').textContent=d+' / '+sos.length+' decided';
 document.getElementById('pbar').style.width=(100*d/sos.length)+'%';
 const c=k=>v.filter(x=>x.choice===k).length;
 document.getElementById('tally').textContent='approve '+c('approve')+' · change '+c('change')+' · cut '+c('cut');}
let state={};
async function save(el){const k=el.dataset.k;const r=el.querySelector('input:checked');const notes=el.querySelector('textarea').value;
 const body={id:k,label:el.dataset.label,choice:r?r.value:null,notes};
 el.querySelectorAll('label').forEach(l=>l.classList.toggle('on',l.querySelector('input').checked));
 const s=el.querySelector('.saved');s.textContent='saving…';
 try{const res=await fetch('/api/decision',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(body)});
  if(!res.ok)throw 0;state[k]=body;s.textContent='saved';tally(state);}catch(e){s.textContent='not saved!';}}
sos.forEach(el=>{el.querySelectorAll('input').forEach(i=>i.addEventListener('change',()=>save(el)));
 let t;el.querySelector('textarea').addEventListener('input',()=>{clearTimeout(t);t=setTimeout(()=>save(el),600);});});
document.getElementById('next').addEventListener('click',e=>{e.preventDefault();const n=sos.find(el=>!(state[el.dataset.k]&&state[el.dataset.k].choice));if(n){n.scrollIntoView({block:'center'});n.querySelector('input').focus();}});
fetch('/api/decisions').then(r=>r.json()).then(d=>{state=d.decisions||{};sos.forEach(el=>{const x=state[el.dataset.k];if(!x)return;
 if(x.choice){const i=el.querySelector('input[value='+x.choice+']');if(i)i.checked=true;}
 el.querySelector('textarea').value=x.notes||'';el.querySelectorAll('label').forEach(l=>l.classList.toggle('on',l.querySelector('input').checked));});tally(state);});
</script>"""


class Decision(BaseModel):
    id: str
    label: str = ""
    choice: Optional[str] = None
    notes: str = ""


def load():
    if STORE.exists():
        return json.loads(STORE.read_text(encoding="utf-8"))
    return {"source": "tools/signoff/SIGNOFF.md", "decisions": {}}


ITEMS, PAGE = build_page()
app = FastAPI(title="Story sign-off")


@app.get("/", response_class=HTMLResponse)
def page():
    return PAGE


@app.get("/api/decisions")
def decisions():
    return JSONResponse(load())


@app.post("/api/decision")
def decide(d: Decision):
    if d.choice not in (None, "approve", "change", "cut"):
        return JSONResponse({"error": "choice must be approve, change or cut"}, status_code=400)
    known = {i["id"]: i for i in ITEMS}
    if d.id not in known:
        return JSONResponse({"error": "unknown item"}, status_code=404)
    data = load()
    data["decisions"][d.id] = {
        "label": known[d.id]["label"], "section": known[d.id]["section"],
        "choice": d.choice, "notes": d.notes,
        "at": datetime.datetime.now().isoformat(timespec="seconds"),
    }
    STORE.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return {"ok": True}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="127.0.0.1", port=4178)
