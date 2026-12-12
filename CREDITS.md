# Licence and credits

The code, the scripts, the story and the models, textures and scenes made by this project are
under the MIT licence (`LICENSE`).

Some files come from other people and keep their own licences. The MIT licence does not cover
them:

| What | Where | Licence | Record |
|---|---|---|---|
| Third-party models (Blendswap), re-baked | `game/assets/bs_*`, `game/assets-webgpu/bs_*` | CC0 and CC-BY, each as its page states | `assets/blendswap/CREDITS.md`; the CC-BY credits ship with the game in `game/assets/CREDITS.txt` |
| Photographic texture sets (Poly Haven, ambientCG) | `assets/textures/`, `game/assets/surf_*`, `game/assets-webgpu/surf_*` | CC0 1.0 | `assets/textures/CREDITS.md` |
| The Rust libraries compiled into the client (Bevy, wgpu and about 330 more) | `executor-wasm/pkg-webgpu/chore_client_bg.wasm` | MIT, Apache-2.0, BSD, Zlib and others, each its own | `game/assets/THIRD-PARTY.txt`, shipped with the game (made by `tools/notices/notices.mjs`; re-run it when `webgpu/Cargo.lock` changes) |

What the player sees: the credits screen (title and pause menu, "Credits"; `executor-wasm/beta.js`)
shows `game/assets/CREDITS.txt`, which names everything above, and links `THIRD-PARTY.txt`. A new
credit goes in `CREDITS.txt` too. The audit for the public beta, file by file:
`harness/tasks/beta.md`, "Licences and credits".

The music in `assets/music/` (the two EPs, "Tapes from the Trailer" and "The Darkest Night", the
radio's and the story's cues) is the author's own original work. That
includes the busker's set in the market place, "Acoustic In Kitchen" by Will R. Simpson
(`assets/music/busker/acoustic-in-kitchen.opus`), the author's own acoustic recording, cleaned to
his approval; it is played by the busker only, not by the radio (`executor-wasm/main.js` `busker`).
The voice recordings (`voice/takes/`) are the author's own work too.

**The music and the voice recordings are dedicated to the public domain under CC0 1.0**
(https://creativecommons.org/publicdomain/zero/1.0/): anyone may use them for anything, with no
credit needed. This covers only the music and the voices: the code, the story and the art keep their own terms (above).

The photograph in the frame by the fire at the camp, Raven Gill (`game/assets/photo_grandad.png`,
and its compressed copies `game/assets-webgpu/ktx2/photo_grandad.*.ktx2`), is the author's family
photograph: the author’s grandfather as a young Romani man. It is used in the game with the author's permission.
It is **not** covered by the MIT licence or by the CC0 dedication above: it may not be reused
without the author's permission.
It is shown only as that framed photograph (`map/src/town/photo_frame.rs`), as it is: padded to
the texture's size, not retouched, cropped or resampled (the compressed copies are
block-compressed as every texture is).

A new file from outside the project goes in one of the records above, with its author, page and
exact licence, in the commit that adds it.
