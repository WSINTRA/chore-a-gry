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

The music in `assets/music/` (two EPs, the radio's and the story's tracks) is the author's own
work. Its licence is not stated here yet: until it is, it is not covered by the MIT licence.
That includes the busker's set in the market place, "Acoustic In Kitchen" by Will R. Simpson
(`assets/music/busker/acoustic-in-kitchen.opus`), the author's own acoustic recording, cleaned to
his approval; it is played by the busker only, not by the radio (`executor-wasm/main.js` `busker`).
**Open, and needed before the public beta:** the author to say on what terms the music goes out
with the game (for instance "all rights reserved, free to listen to in the game", or a Creative
Commons licence), here and in `game/assets/CREDITS.txt`, which for now says only "(c) the
author, not covered by the MIT licence".

The voices (`voice/takes/`) are the author's own recordings, under the same open question as the
music: say whether they are under the MIT licence with the code or kept like the music.

A new file from outside the project goes in one of the records above, with its author, page and
exact licence, in the commit that adds it.
