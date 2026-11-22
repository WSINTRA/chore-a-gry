# Recorded takes

One audio file per take, named exactly as the take in `voice/scripts/` (for example
`01-out.l1.wav`; `.ogg`, `.opus`, `.mp3`, `.m4a` and `.flac` also do). Run the story pipeline
(`node harness/story.mjs`) after adding takes: it lists them in `voice/manifest.json`, which is
what the game plays from, and counts them in the status table. A line with no take plays with
subtitles only.
