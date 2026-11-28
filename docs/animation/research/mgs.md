# Metal Gear Solid: movement and action animation (research notes for `docs/animation/report.html`)

Research into techniques only; nothing of the series' animations, characters or look is to be
copied. Gathered 2026-11-27 by web search. Tags: **F** documented and the page was opened (read
through a summariser: re-check a verbatim quote before printing it); **F-snippet** documented but
only a search excerpt was seen (the page blocked fetching); **I** inference from observing the
games, not verified against a source.

Documented technical material on Konami's gameplay animation is thin: no GDC or CEDEC session on
Fox Engine locomotion, IK, the camera or the player controller was found. Best documented: the
official controls (Konami's Ground Zeroes web manual), MGS4's skeleton and motion counts (CEDEC
2008 via GAME Watch), the mocap history (Kojima's own posts) and CQC's origin (Konami's MGS3 site).
Timings, cancel rules and camera offsets are inference.

## 1. Stances and posture

- MGS2: slow walk for silence on noisy floors, hanging from walkways, railing vaults, lockers. F https://en.wikipedia.org/wiki/Metal_Gear_Solid_2:_Sons_of_Liberty
- MGS2 added height as a design element ("so you could crawl into a duct"), Kojima at GO3. F https://www.gamedeveloper.com/game-platforms/go3-kojima-talks-i-metal-gear-i-history-future
- MGS3 (2004) had no crouch-walk; it arrived with MGS4 (2008). F https://www.techradar.com/gaming/consoles-pc/metal-gear-solid-master-collection-volume-1-on-pc-now-has-crouch-walking-thanks-to-modders
- MGS3 "stalking": the d-pad moves Snake silently and very slowly, used to approach for CQC. F https://samurai-gamers.com/metal-gear-solid-3-snake-eater/cqc-controls-and-guide/
- MGS3 needed a new collision engine for uneven ground; fitting mocap to walking over mounds was a stated problem. F https://en.wikipedia.org/wiki/Metal_Gear_Solid_3:_Snake_Eater
- MGS2/3: X cycles stand and crouch, moving while crouched drops to prone, X while running rolls: a three-state machine with no crouched locomotion; analogue tilt gives about three speed tiers; transitions are short and committed. I
- MGS4: X tap crouches, hold goes prone; X while running rolls; slight tilt is a quiet walk. F https://www.ludo.guide/guide/metal-gear-solid-master-collection-vol-2/metal-gear-solid-master-collection-vol-2-part-1
- MGS4: Snake has about 1,700 motions, MGS3 about 1,200. F https://game.watch.impress.co.jp/docs/20081203/3dmg4.htm
- Peace Walker: MGS4's crouch-walk and shoulder aim; no moving while prone or on a wall. F https://en.wikipedia.org/wiki/Metal_Gear_Solid:_Peace_Walker
- MGSV: one button to "switch between standing, crouching, and crawling"; L3 dashes; Quick Dive "evade in the direction specified by the left stick"; a lower stance is harder to spot and you can move in any stance. F https://www.konami.com/mg/mgs5/gz/webmanual/ps4/en/p0050.html , https://www.konami.com/mg/mgs5/gz/webmanual/ps4/en/p0060.html
- MGSV reviews: fluid transitions between stances and speeds; responsive and agile yet with weight when sprinting, crouching, crawling. F https://www.flickeringmyth.com/metal-gear-solid-v-ground-zeroes-review/ , https://www.slugmag.com/?p=19223
- MGSV: sprint from a crouch stands him up; sprint or stick from prone is a quick stand; the dive is the one committed transition and ends prone; most transitions can be redirected by locomotion input almost at once. I
- No documented transition timings or interrupt rules for any game of the series were found.

## 2. Contextual actions and cover

- MGS1's wall-press "cinematic view": "the camera pulls down when you push against a wall". F https://www.gamedeveloper.com/game-platforms/go3-kojima-talks-i-metal-gear-i-history-future
- MGS2: fire from the corner-press, hang, vault railings, lockers. F (Wikipedia, above)
- MGSV: one context button ("climbing up something or unlocking a door"); ledge hang by leaning toward it. F Konami GZ manual p0050, p0060
- MGSV cover has no button: "taking cover is context sensitive with no button press needed". F flickeringmyth, slugmag (above). Players found the automatic attach intrusive at times. F-snippet https://steamcommunity.com/app/287700/discussions/0/523897023724507937
- MGSV cover is "soft": attaches from sustained stick pressure toward a surface, lets go when the stick moves away, adapts to stance. I

## 3. CQC

- Konami's MGS3 site: CQC from military adviser Motosada Mori; it shaped posture, throws, walking and awareness, so the adviser influenced locomotion as well as the fighting. F https://www.konami.com/mg/archive/mgs3/english/system_cqc.html
- Mori supplied movement reference for MGS1, which was entirely hand-keyed. F https://www.gameanim.com/2024/06/02/interview-with-metal-gear-solid-1998-motion-director-so-toyota/
- Kojima on the origin and the capture ("we applied CQC for real"). F https://gameranx.com/updates/id/447097/article/hideo-kojima-looks-back-at-metal-gear-solid-3-snake-eater
- MGS3: "the context, button pressure, and analog stick movement determine the action". F (Wikipedia MGS3, above)
- MGS4 moved CQC to the fire button. F-snippet https://www.gamesradar.com/metal-gear-solid-4-in-depth-details/4
- MGSV: "CQC will be used if no weapon is aimed"; hold-ups; interrogation on the right stick. F Konami GZ manual p0050, https://www.konami.com/mg/mgs5/gz/webmanual/ps4/en/p0080.html
- Two characters are synced as paired animations (the victim aligned to the attacker, both play matched clips); MGSV simplified to tap / stick+button / hold with generous snap ranges. I

## 4. Camera

- MGS1: overhead, first-person and the wall-press view. F (GO3 talk, above)
- MGS3 kept the fixed overhead camera; Subsistence added "a fully 3D, user-controlled camera". F (Wikipedia MGS3)
- MGS4: free third-person camera, over-the-shoulder aim, first-person toggle. F https://en.wikipedia.org/wiki/Metal_Gear_Solid_4:_Guns_of_the_Patriots
- MGSV: R3 swaps shoulder; a button toggles shoulder and first-person while aiming. F Konami GZ manual p0050
- General framing principle (not about MGSV): wider with legs visible when moving, closer and off-centre when shooting. F https://gamedeveloper.com/design/camera-evolution-in-third-person-games
- MGSV's camera sits lower and closer when crouched or prone, pulls back and widens a little in a sprint, frames him off-centre so the space ahead shows. I
- No documented MGSV camera parameters were found.

## 5. Responsiveness versus realism

- MGSV: 60 fps on PS4/Xbox One, 30 on PS3/360. F https://www.gameinformer.com/b/news/archive/2013/09/20/metal-gear-solid-5-current-gen-versus-next-gen-performance-detailed.aspx
- MGS4 targeted 30 fps average. F (GAME Watch, above)
- MGSV's controls were reworked so that players of shooters "can get in smoothly". F https://www.4gamer.net/games/239/G023932/20140224059/
- Reflex Mode. F Konami GZ manual p0060
- No source says 60 fps was chosen for control response; no community frame data on start, stop, turn or cancel timings was found.
- MGSV favours input over animation fidelity: he moves in the stick's direction within a few frames, turns on the spot quickly, stops with a very short settle; weight is carried by lean, gear and the camera, not by input delay; committed actions are few and short. I

## 6. Animation technology

- MGS1: no mocap, "it's all done by hand" in Softimage; over 3,000 motions; individual motions "linked together by the program". F (gameanim.com interview, above)
- Optical mocap first on MGS2. F https://www.videogamer.com/?p=1125445 , https://80.lv/articles/hideo-kojima-recalls-experimenting-with-motion-capture-in-metal-gear-solid-2
- MGS4 (CEDEC 2008): 115 bones a main character (36 face, 32 fingers, 47 body); only 21 body bones driven by motion data, the other 26 auxiliary bones at elbows, knees and the like computed at run time to fix the skin. F https://game.watch.impress.co.jp/docs/20081203/3dmg4.htm
- Fox Engine has an animation editor in its tool suite (GDC 2013; the talk itself was about rendering). F https://www.4gamer.net/games/209/G020941/20130329004/
- Jonathan Cooper (29 May 2019): "Speaking of the recognisable MGSV animation system, here are some of the tools used in the Fox Engine"; Fox Frames was the main animation tool, with retargeting and real-time playback control. F (tweet text read through api.fxtwitter.com) https://x.com/GameAnim/status/1133833437888958464
- The rest of that thread (a Motion Event Editor tagging frames; "the Motion Graph Editor is a fairly robust finite state machine, allowing for control over the various blends and transitions"; a mocap-heavy pipeline through MotionBuilder; "multiple animations for the same action parametrically blended") is F-snippet: the thread and its archive copy could not be opened. Unverified.
- Not documented anywhere found: foot IK on slopes and stairs, prone alignment to the ground, hand IK for weapons, upper-body aim layering, ragdoll blending. Observed: feet planted on slopes, the prone body pitched to the ground, aiming as an upper-body layer in every stance, authored hit reactions by body region. I

## Summary table

| Game | Year | Movement | Documented technology |
| --- | --- | --- | --- |
| MGS1 | 1998 | overhead camera, wall-press view | hand-keyed, 3,000+ motions linked by code (F) |
| MGS2 | 2001 | stand/crouch/prone, roll, hang, vault, first-person aim, hold-ups | first optical mocap (F) |
| MGS3 | 2004 | CQC, stalking, speed tiers, no crouch-walk, fixed camera | new collision for uneven ground; ~1,200 motions (F) |
| MGS3 Subsistence | 2005 | free 3D camera | (F) |
| MGS4 | 2008 | crouch-walk, tap/hold stance, shoulder aim | 21 driven body bones + 26 derived; ~1,700 motions; 30 fps (F) |
| MGSV | 2014/15 | stance cycle, dash, dive, one context button, buttonless cover, Reflex Mode | 60 fps (F); Fox Frames (F); motion graph state machine, parametric blends (F-snippet) |

## Lessons for a small project (all inference)

1. Three stances, each with full locomotion: a stance is a state you move in.
2. One stance button (tap and hold) and one committed "emergency" verb; everything else is cancelled by moving.
3. Sprint always wins: it promotes the posture itself.
4. Context from the stick's intent (push toward a wall to take cover), with a little hysteresis.
5. Input first, animation catches up: weight through lean, secondary motion and the camera, not start-up delay.
6. A small state machine with continuous parameters inside each state, and frame-tagged events.
7. Drive few bones and derive the rest (21 driven, 26 derived in MGS4).
8. The camera follows stance and intent: lower and closer crouched, wider sprinting, off-centre.
9. Paired actions as snap-and-play: a generous range, both actors aligned, a short readable outcome.
10. Ground posture and locomotion in one real reference, for a consistent silhouette across states.
