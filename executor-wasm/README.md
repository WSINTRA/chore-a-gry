## The web page

This folder is the game's web page (`index.html`, `main.js`, `styles.css`). The client (Bevy on
WebGPU, `../webgpu`) is built into `pkg-webgpu/` here. `assets` is a link to `../game/assets`,
which the client downloads its models and atlases from. `title/` is the picture behind the title
screen (a shot from scenario `harness/scenarios/title-still.hw`); `manifest.json` and `icons/`
(cut from that picture) are for a phone's "Add to Home screen" (`harness/docs/mobile.md`). (The folder's name is left from the retired
Fyrox client, whose wasm crate it also was.)

    rustup target add wasm32-unknown-unknown      # once
    cargo install wasm-pack                       # once
    (cd ../webgpu && wasm-pack build --target web --release --out-dir ../executor-wasm/pkg-webgpu)
    python3 -m http.server 4173 --bind 127.0.0.1  # then open http://127.0.0.1:4173

`node ../harness/hw.mjs build` and `node ../harness/hw.mjs serve` do the same.

`?dev=1` in the address (or `DEV` in `config.js`, locally only) turns on the developer's menu,
`dev.js`: F9 jumps to any story scene or stage, with the testing switches and dev saves
(`harness/docs/dev.md`). Without it the page has none of it.
