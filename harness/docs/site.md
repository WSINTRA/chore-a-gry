# The building site's people and its hours

`core/src/site.rs` (the workmen, the sales negotiator, the night watchman and his dog, the
hours, the fittings), `core/src/render/sitegfx.rs` (the dog), `map/src/town/newbuild/spots.rs`
(`town::site_spots`: where the map stands them, the watchman's round, the fittings, the
ground the lads ride), `core/src/scramblers.rs` (the lads on the stripped ground when the works
are shut: `moto.md`). The place itself is the map's (`map/src/town/newbuild.rs`,
`harness/tasks/building-site/`); its dumpers are `plant.md`. Part of the harness's reference:
`harness/README.md`. Scenario `newbuild-night`.

The site is scenery and ambient life only: no theft, no suspicion, no story (the author,
2026-11-30; `harness/tasks/building-site/README.md`).

## Commands

| Command | Meaning |
| --- | --- |
| `site at <where> [k]` | him stood at a place of the site: `gate` (in the gateway), `hut` (5 m from the door of the watchman's hut, looking at it), `compound` (at the plant pen's way in), `office` (in the lane by the site office), `sales` (5 m in front of the negotiator's place at the sales cabin), `workman [k]` (5 m behind workman `k`'s place, looking the way he does: 0 is at the house going up nearest the gate, the last four are the compound's), `rec` (the middle of the lads' loop on the stripped ground) |
| `site fill` | the site's people put on and taken off by the hour now, in the camera's sight or not (as a new picture does: a `tp` is one, a `time` alone is not) |
| `site watch [dist]` | the watchman `dist` metres (12) in front of him, facing him, with his dog, his round begun again (back to his hut first): moved there if he is about, put there if not (whatever the hour; out of his hours he goes again when the people are next seen to) |

## Snapshot fields

`site_open` (the works are open: 08:00 to 17:00), `site_selling` (the sales cabin is open: 10:00
to 17:00, not on a Tuesday or a Wednesday of the story's days), `site_duty` (the watchman's
hours: 18:00 to 07:00), `site_on` (he is on the site, inside its boundary), `site_workmen` (the
workmen about now, a dozen at most), `site_negotiator` (the negotiator is at the cabin),
`site_watch` (the watchman: `""` not about, else `patrol`), `site_watch_d` (metres to him, -1),
`site_dog` (the dog is about).

## The hours

| | from | to |
| --- | --- | --- |
| the works: the workmen | 08:00 | 17:00 |
| the sales cabin: the negotiator | 10:00 | 17:00 |
| nobody | 17:00 | 18:00 |
| the lads on the stripped ground (`moto.md`), while it is light | 17:00 | 21:30 |
| the night watchman | 18:00 | 07:00 |

The game has no weekday of its own, only the story's days (Monday to Thursday and the Friday of
the fair, all working days), so the works are open every day; the cabin is shut on the story's
Tuesday and Wednesday and open on any other day. The gates are the map's scenery and stand open:
the site is shut by the clock only.

The people come on and go where the camera cannot see them (or at once in a new picture), within
200 m of the gate, and are let go beyond 250 m. They have ids of their own (12,000,000 up) and
take none of the simulation's random numbers. The workmen and the negotiator are people at a
place as the crowds are: each stands, or walks a few metres to and fro, steps out of a vehicle's
way, and runs from gunfire and comes back. One killed is not there again that day.

## The watchman

He walks a round from his hut by the gate: the gateway, the plant pen, the lane between the
cabins and the store to the site office and back, down Meadow Way to the last house with its
roof on, and home; his dog at his left heel. He stops a while at his hut's door and a moment at
each turn of the round, and goes on to the next leg if something is in his way. That is all he
does: he minds nobody, and nobody is called. Killed, he is not there again that night.

## The fittings

A copper hot-water cylinder stands in front of each house being roofed, and a drum of cable by
the first of them: props of the simulation (`PropKind::Cylinder`, `CableDrum`), put on their
spots when the ground there is made (and again when he comes back, if they went with it),
knocked over by a vehicle like any other prop. Scenery: F does nothing by them.
