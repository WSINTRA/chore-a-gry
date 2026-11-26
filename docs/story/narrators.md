# The two narrators

Part of the story pipeline's guide, `docs/STORY_PIPELINE.md` (the scene files' syntax is there). Used by 12-the-papers.

The game keeps a run record (`core/src/record.rs`: people
he hurt or killed and by what, police chases, arrests, cars wrecked, honest and horse jobs, the
fight on The Green, the fair, Mallone's van, the viaduct; saved with the game; harness `record`,
`harness/docs/record.md`), and the Skelby Gazette makes four to six front pages of it from
templates, slanted and often wrong (`RunRecord::pages`). `gazette <n> <secs>` puts up the run's
n-th page as `paper` does (nothing if it has fewer); `answer <n>` plays the line of the scene the
page's template chose for Abraham's answer, by what really happened. A scene with `answer` must
have a line for every key in `record::ANSWER_KEYS`, with no `if` or `then` (the checker says
which is missing). The effect `gazette` sets the flags `gazette.1` to `gazette.<n>` for the pages
the run has, so that stages showing the fifth and sixth can be `if gazette.5`; the generated
scenario sets up a six-page run first (`record demo chaotic`).
