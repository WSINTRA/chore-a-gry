#!/bin/sh
# Puts the built game up at https://choreagry.com/ (beta B13). Run it on the build machine, in a
# work folder that has just been built, through harness/remote.sh so the folder is this checkout:
#
#   CAG_SLOT=play harness/remote.sh build --client webgpu --no-test
#   CAG_SLOT=play harness/remote.sh sh 'sh tools/deploy/deploy.sh'
#
# It stages exactly the files tools/serve/serve.mjs serves (the page, its scripts and styles, the
# build, the models and textures, the music, the recorded takes and the voice manifest; never the
# raw recordings, the scripts or .git), writes music/index.json (which serve.mjs makes on the fly),
# puts a gzip copy beside each file nginx should send compressed (gzip_static: the wasm goes from
# 32 MB to about 9), and sends it to the server with rsync: everything but the page first, the page
# last, so a player never gets a new page with an old build. The server's nginx site
# (/etc/nginx/conf.d/choreagry.com.conf) is set up once by hand; tools/deploy/README.md has it.
set -eu
HOST=${CAG_DEPLOY_HOST:-choreagry.com}
DEST=${CAG_DEPLOY_DIR:-/var/www/choreagry}
STAGE=${CAG_DEPLOY_STAGE:-$HOME/eggbox/cag-deploy/stage}
SRC=executor-wasm

[ -f "$SRC/pkg-webgpu/chore_client_bg.wasm" ] || { echo "no build in $SRC/pkg-webgpu: build first" >&2; exit 1; }
mkdir -p "$STAGE"

# the files the page asks for (serve.mjs: FILES, PAGE_FILE, DIRS); -L copies what the links point at
rsync -aL --delete --delete-excluded \
  --include '/index.html' --include '/manifest.json' --include '/*.js' --include '/*.css' \
  --include '/pkg-webgpu/***' --include '/assets/***' --include '/assets-webgpu/***' \
  --include '/data/***' --include '/music/***' --include '/title/***' --include '/icons/***' \
  --include '/voice/' --include '/voice/manifest.json' --include '/voice/takes/***' \
  --exclude '.*' --exclude '*' \
  "$SRC/" "$STAGE/"

# the music's list (as serve.mjs's musicIndex makes it)
node -e '
const fs = require("fs"), path = require("path");
const root = process.argv[1], list = [];
const walk = (d, rel) => { let l; try { l = fs.readdirSync(d, { withFileTypes: true }) } catch (e) { return }
  for (const f of l) { if (f.name.startsWith(".")) continue; const full = path.join(d, f.name);
    if (fs.statSync(full).isDirectory()) walk(full, rel + f.name + "/");
    else if (/\.(opus|ogg|mp3|m4a|flac|wav)$/i.test(f.name)) list.push(rel + f.name) } };
walk(path.join(root, "music"), "");
fs.writeFileSync(path.join(root, "music", "index.json"), JSON.stringify(list));
' "$STAGE"

# gzip copies for nginx's gzip_static (serve.mjs's COMPRESS list)
find "$STAGE" -type f \( -name '*.html' -o -name '*.js' -o -name '*.mjs' -o -name '*.css' -o -name '*.json' \
  -o -name '*.registry' -o -name '*.wasm' -o -name '*.txt' -o -name '*.svg' \) -print | while read -r f; do
  if [ ! -f "$f.gz" ] || [ "$f" -nt "$f.gz" ]; then gzip -9 -k -f "$f"; fi
done

# up: all but the page, then the page
rsync -a --delete --chmod=D2755,F644 --exclude '/index.html' --exclude '/index.html.gz' "$STAGE/" "$HOST:$DEST/"
rsync -a --chmod=F644 "$STAGE/index.html" "$STAGE/index.html.gz" "$HOST:$DEST/"
echo "deployed $(du -sh "$STAGE" | cut -f1) to https://$HOST/"
