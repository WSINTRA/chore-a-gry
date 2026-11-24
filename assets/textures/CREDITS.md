# Photographic texture sets: sources

Every set here is **CC0 1.0** (public domain dedication): no attribution is required, it is
given anyway. The files are the libraries' 1K JPEG downloads, re-encoded at quality 88 (the
normal maps without chroma subsampling); the 2K-8K originals are not kept. Each folder's
`source.json` records the same. How the sets become game textures: `assets/MAPS.md`,
"Photographic surfaces"; which slot each backs: `photo!` in `core/src/tex.rs`.

| folder | slot | library | asset | author(s) | licence |
|---|---|---|---|---|---|
| `brick_estate` | `T_BRICK` | Poly Haven | [Red Brick](https://polyhaven.com/a/red_brick) (`red_brick`) | Rob Tuytel | CC0 |
| `brick_english` | `T_BRICK_EB` | ambientCG | [Bricks 085](https://ambientcg.com/view?id=Bricks085) | Lennart Demes (ambientCG) | CC0 |
| `render` | `T_RENDER` | ambientCG | [Plaster 005](https://ambientcg.com/view?id=Plaster005) | Lennart Demes (ambientCG) | CC0 |
| `concrete_panels` | `T_PANEL` | Poly Haven | [Concrete](https://polyhaven.com/a/concrete) (`concrete`) | Rob Tuytel | CC0 |
| `concrete_blocks` | `T_BLOCK` | Poly Haven | [Concrete Wall 004](https://polyhaven.com/a/concrete_wall_004) | Dario Barresi, Charlotte Baglioni | CC0 |
| `corrugated_painted` | `T_CORRUG` | Poly Haven | [Corrugated Iron 03](https://polyhaven.com/a/corrugated_iron_03) | Charlotte Baglioni | CC0 |
| `corrugated_rusty` | `T_CORRUG_RUST` | Poly Haven | [Rusty Corrugated Iron](https://polyhaven.com/a/rusty_corrugated_iron) | Charlotte Baglioni | CC0 |
| `prison_stone` | `T_PRISON_STONE` | Poly Haven | [Sandstone Blocks 05](https://polyhaven.com/a/sandstone_blocks_05) | Rob Tuytel | CC0 |
| `quay_granite` | `T_QUAY_GRANITE` | Poly Haven | [Medieval Blocks 03](https://polyhaven.com/a/medieval_blocks_03) | Rob Tuytel | CC0 |
| `pantile` | `T_PANTILE` | ambientCG | [Roofing Tiles 007](https://ambientcg.com/view?id=RoofingTiles007) | Lennart Demes (ambientCG) | CC0 |
| `setts` | `T_COBBLE` | ambientCG | [Paving Stones 119](https://ambientcg.com/view?id=PavingStones119) | Lennart Demes (ambientCG) | CC0 |

Licences: Poly Haven, <https://polyhaven.com/license>; ambientCG, <https://docs.ambientcg.com/license/>.

Tried and not kept (they made no visible difference in the comparison shots, `assets/MAPS.md`): Poly Haven [Gravel Embedded Concrete](https://polyhaven.com/a/gravel_embedded_concrete) for `T_PEBBLE` (the council houses' pebbledash is painted into their facade atlas, and a photographic side wall only clashed with it) and Poly Haven [Grey Roof Tiles 02](https://polyhaven.com/a/grey_roof_tiles_02) for `T_SLATE` (the terraces' roofs are seen from below and far off).
