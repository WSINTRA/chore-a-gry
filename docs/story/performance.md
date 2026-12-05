# Performance

Part of the story pipeline's guide, `docs/STORY_PIPELINE.md` (the scene files' syntax is there).

Everybody in a scene, Ladjo included, acts on their own without being told: their head and eyes
turn to whoever is speaking (the speaker to whom he speaks to, Ladjo to the last to speak), within
what a neck allows and easing there, the eyes leading and the lids following them; they blink;
stood still they breathe and shift their weight; the speaker's jaw and lips move: with a
recording, to the mouth shapes Rhubarb heard in the take (`story/mouth/visemes.txt`: lips
pressed on m, b and p, rounded on oo and w, the lower lip tucked on f and v, blended over 70 ms),
read at the take's own clock 50 ms ahead, the jaw opening further on its loud syllables (its
loudness track); a take with no viseme track yet follows its loudness alone; with no recording,
the rhythm of the line's syllables. Shut before a take starts and after it ends. A scene says the rest:

| Word | Values | Where |
| --- | --- | --- |
| expression | `neutral wary warm amused angry afraid grief` (blended over a third of a second) | `cast ... face <e>`, `say ... face <e>`, timeline `face <cast> <e>` |
| gesture | held: `none pockets fold point mug reach wave explain search horse` (a hand on a horse's neck in front of him) `gate` (leaning on a gate, forearms on the rail) `reins` `phone` (a telephone receiver to his right ear: Ladjo has the receiver in his hand); played once and let go: `nod shake shrug tab` (lights a cigarette: the tab from his pocket to his lips, the lighter, the flame at 1.4 to 2.2 s, a drag, the tab out of his lips at 4 s and down by his side, 5 s in all; Ladjo has the tab and the lighter, and keeps the lit tab in his hand while the gesture is his) `cap` (tips his cap); and the actions, the whole body, knees and all: `examine peer kindle lift setdown` (a stage's `act` plays them with the walk-up and what they leave: [actions.md](actions.md)); and a trotting match's moments, `startcap stakein staketake stakepay paytake shakeon winarm losenod` (the notes and the cap in the hands; `winarm` and `losenod` up on a trap's box too: [harness/docs/trot.md](../../harness/docs/trot.md)). A gesture asked for while he walks waits until he stands, except `nod shake shrug tab cap`, which he does on the move; each is taken up and let go over about a third of a second | `cast ... gesture <g>`, `say ... gesture <g>`, timeline `gesture <cast> <g>` |
| hand pose | `auto` (what the gesture or what he holds wants) `relaxed fist point open reins mug pockets` | `cast ... hand <h>`, timeline `hand <cast> <h> [left\|right]` |
| pose | `stand sit` (a bench or a chair; also `sit-bench`) `lean sit-step` (a low step, forearms on his knees: put the mark on the step itself) `sit-bale` (a bale of hay: one is put under them if the scene has none there) `sit-seat` (up on a trap's box: put the mark on the seat) `sit-ground` (on the ground itself, knees up) | `cast ... pose <p>`, timeline `pose <cast> <p>` |
| look | a cast member, mark or vehicle; `ahead` (looks nowhere in particular); `auto` (back to the speaker) | timeline `look <cast> <at>` |

Ladjo's gestures, hands and poses apply only while the scene has control of him (cut scenes,
conversations); his face and his look apply whenever he is in a scene. A cast member cannot be
called by the name of an expression. All of this is drawn near the camera only: beyond 25 m the
face rests and the fingers hold still (`core/src/face.rs`, `core/src/gesture.rs`).
