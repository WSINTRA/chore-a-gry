#!/bin/sh
# Re-run the whole maintainability analysis (read-only on the repo). Results in ./out/*.md|json.
#   REPO=/path/to/heatwave sh run_all.sh
set -e
cd "$(dirname "$0")"
# (each stops the run, saying why, when what it reads has moved: M29)
for s in modgraph surface pubcheck cohesion complexity contracts tests history dup docs score; do
  python3 -B $s.py > /dev/null
  echo "ok $s"
done
# the large dependency cycle has not grown (else this stops, naming the modules that joined: M26a)
python3 -B knot.py
# the simulation's people, vehicles and player are named directly outside sim/ at no more places
# than before, file by file (else this stops, naming the files; direct.txt: M34 (j))
python3 -B direct.py
# every module has its layer (else this stops, naming it); the upward edges
python3 -B ../metrics/layers.py > out/layers.md
head -1 out/layers.md
cat out/score.md
# rebuild REPORT.md: hand-written body + the freshly generated tables
if [ -f REPORT_body.md ]; then
  { cat REPORT_body.md; for s in score modgraph surface pubcheck cohesion complexity contracts tests history dup docs; do echo; cat out/$s.md; done; } > REPORT.md
fi
