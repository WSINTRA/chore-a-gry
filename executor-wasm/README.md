## The web page and the Fyrox (WebGL2) entry point

This folder is both the Fyrox client's wasm crate (`src/lib.rs`, built into `pkg/`) and the web
page that both clients share (`index.html`, `main.js`, `styles.css`). The Bevy (WebGPU) client in
`../webgpu` is built into `pkg-webgpu/` here and chosen with `?client=webgpu`. `assets` is a link to
`../game/assets`, which the WebGPU client downloads its models and atlases from.

    rustup target add wasm32-unknown-unknown      # once
    cargo install wasm-pack                       # once
    wasm-pack build --target web --release        # the WebGL client -> pkg/
    (cd ../webgpu && wasm-pack build --target web --release --out-dir ../executor-wasm/pkg-webgpu)
    python3 -m http.server 4173 --bind 127.0.0.1  # then open http://127.0.0.1:4173

`node ../harness/hw.mjs build [--client webgpu]` and `node ../harness/hw.mjs serve` do the same.
