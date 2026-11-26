# Nothing in view changes

Part of the story pipeline's guide, `docs/STORY_PIPELINE.md` (the scene files' syntax is there).

Nothing pops in or out in view (`core/src/story/director/sight.rs`). A scene that follows on from
the last one, with Ladjo where it left him, puts out its cast, props and vehicles only where he
is not looking; the rest wait until their marks are out of sight, and someone a stage needs
before then walks in from out of sight. What a finished scene leaves in view stays until he looks
away. `put` on someone in view is a walk, finished once out of sight (in a cut scene it is at
once: the cut frames it, and someone knocked down is lifted off the floor onto the mark, for
the cut to pose: a man beaten in a `fight` sat up on the road with `pose <cast> sit-ground`). A cut scene, a `teleport` or a jump puts everything out at once. The
cob's tether (`flag cob.gone`, the gry job) changes only out of sight too, so set the flag before
he can see the wagon (01 sets it as it begins). The cob and trap he brings home on the gry job
stand where he got down until out of sight, and the cob is back on his tether only after that.

The hour never changes in view (`core/src/story/director/dip.rs`). A scene that follows on at
another hour (more than a quarter of an hour from the game's), or with `start <mark> teleport`,
begins under a dip to black (1 s out, held, 1.2 s in; after a take still playing has finished):
at black the hour is set, everything finished scenes and jobs left about goes, he is moved if the
scene says, and its cast, props and vehicles are put out at once. A `clock` outside a cut scene
waits for the next cut scene or dip; an hour or more gets a dip of its own, after any
conversation it was said in.
