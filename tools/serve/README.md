# Serving the game to a play-tester

`serve.mjs` serves `executor-wasm/` the way `python3 -m http.server` does, plus brotli and gzip
copies made ahead of time. Use it when someone plays over Tailscale Funnel. The relay moves about
1 MB/s, so a raw first load took minutes. Node only, with no packages.

    node tools/serve/serve.mjs                  # http://127.0.0.1:4173, from any directory
    node tools/serve/serve.mjs --quiet          # no line per request
    node tools/serve/serve.mjs --precompress    # make the compressed copies and exit
    # --host, --port, --root <executor-wasm>, --cache <dir>

What it does:

- **Serves only what the page fetches.** That is `index.html`, the page's scripts and style sheets beside it (`main.js`, `beta.js`,
  `styles.css` ...), `pkg/`,
  `pkg-webgpu/`, `assets/`, `assets-webgpu/`, `data/`, `music/`, `title/` (the title screen's picture), `voice/manifest.json` and
  `voice/takes/`. It follows the links in `executor-wasm/`. It refuses `..`, dotfiles, directory
  listings and anything else in the folder or the repository. It generates `music/index.json` the
  way the harness does, so the radio asks only for tracks that are present.
- **Compressed copies.** It makes copies of wasm, js, json, css, html and txt files of 1 KB or more:
  brotli at quality 11 (quality 9 above 48 MB, where 11 takes 14 times as long for 3% less) and
  gzip at level 9 (none above 64 MB). A copy is kept only if it saves 5%. Images (the WebGPU client's
  `.ktx2` textures among them: block-compressed and zstd-packed, sent as `image/ktx2`), audio and
  the `.hwm.z` meshes are compressed already, so they get no copies. Neither client downloads the plain
  `.hwm` meshes, so they get none either. The copies live in `~/Library/Caches/chore-a-gry-serve`
  (`$XDG_CACHE_HOME/chore-a-gry-serve` if that is set), outside the repository. They take about
  85 MB, 70 MB of which is the WebGL wasm. Each copy is checked against its file's size and mtime.
  After a rebuild the server sends the raw file and remakes the copy in the background: about 15 s
  for the WebGL wasm and 50 s for the WebGPU wasm. Copies of deleted files are removed at start-up.
- **Encoding.** It picks br, then gzip, then the raw file by `Accept-Encoding`, and sets
  `Content-Encoding` and `Vary: Accept-Encoding`. `.wasm` is sent as `application/wasm`, so
  streaming compilation works.
- **Caching.** Responses carry an ETag (size and mtime) and Last-Modified, and conditional requests
  get 304s. The page, its scripts and both builds are `no-cache`: they are checked every time, so a
  rebuild is never half-seen. Models, textures, music and takes are `max-age=300`.
- **Ranges.** Single byte ranges come from the raw file. The radio reads a 64 KB tail of each track
  rather than the whole track.

## With Tailscale Serve and Funnel

Funnel already proxies `https://<machine>.<tailnet>.ts.net/` to `http://127.0.0.1:4173`. Stop the
Python server and start this one on the same port. Tailscale's settings do not change. The relay
passes `Content-Encoding` through, so the play-tester's browser gets the brotli copies.

    cd ~/Development/3d_game/heatwave
    nohup node tools/serve/serve.mjs >> /tmp/chore-serve.log 2>&1 &
    pkill -f tools/serve/serve.mjs              # to stop it

Measured on 2026-11-25 from a fresh headless Chromium with nothing cached, in bytes on the wire
before the game is ready:

| client | python http.server | serve.mjs |
|---|---|---|
| WebGL (default) | 154.7 MB | 73.1 MB |
| WebGPU (`?client=webgpu`) | 166.4 MB | 95.7 MB |

Of the savings, 44.6 MB is music: Python ignores `Range`, so the radio downloaded every track
whole. The rest comes from the wasm. The remaining WebGPU bytes are mostly PNG textures (72.5 MB), which do not compress. A full fetch
of each wasm through Funnel took 35 s before and 2.6 s after (WebGPU), and 111 s before and 50 s
after (WebGL).
