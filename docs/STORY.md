# Chore-A-Gry: story and how it becomes play

This is the plan for turning the story into a game: who it is about, what happens, what the
player does at each beat, and what has to be built (missions, dialogue, cut scenes, performance,
sound) to make it land. It is a working document. Sections marked **Decide** need the author's
call; sections marked **Build** are work for the backlog (`harness/tasks/`).

The scenes themselves are written as text files in `story/` and built into the game by the
story pipeline: `docs/STORY_PIPELINE.md` says how.

## 1. The story in one page

**Ladjo** is a Romani man in his thirties from Skelby, a worn North East coastal town. He grew up
on the Whinney Garth estate, never of it: stared at in shops, moved on by the muskra's, written up
in the *Skelby Gazette* every time a verge is left untidy. He is known and a little feared, because
his people are fighters and he has had to be one. All he wants is to be left alone to breed his
horses and live quietly out in the tem (the countryside) with his varder.

The game opens on the morning he walks out of prison after a sentence for something he did not
do. He was set up by the man who runs the town's drugs, **Skin and Bone Mallone**, who wanted him
out of the way. Ladjo comes home to an estate where his name is dirt, his horses are scattered,
and Mallone's lads are waiting to see whether he has learned his lesson.

He tries to get by in gorjer society by honest graft and wheeling and dealing. He meets an old
Romani man, **Abraham**, the Puro, who starts to teach him the language he was never given: Romanes. With
the words comes the history: where his people came from, the long road across Europe, what was
done to them in the war and before it and since. For the first time Ladjo has somewhere to stand.

Then Mallone takes his daughter, **Sophi**, to bring Ladjo to heel. Ladjo gives himself up in exchange
for her, so that she and her father can get away to the secret atching-place the families keep in
the hills. Held at Mallone's warehouse on the staithe, he has to find his own way out, fight and
run back through the estates that made him, and get out of town for good. The game ends on the
moor road at first light, with the camp fire, the old man, his daughter, and his horses.

## 2. What the game is saying

- **A satire with a straight heart.** The title sends up the car-theft crime genre ("steal a
  horse"). The joke is on the genre and on the town's prejudice, never on Ladjo's people. The
  player who expects a criminal power fantasy gets a man who wants to be left in peace and a
  world that will not let him.
- **Prejudice is the antagonist as much as Mallone.** Mallone is one man. The Gazette headlines,
  the shopkeeper who watches his hands, the stop-and-search, the "no travellers" sign on the pub
  door are the weather Ladjo lives in. The game should make the player feel that weather through
  systems, not speeches (section 6).
- **Language is the way home.** Every Romanes word Ladjo learns changes what the player can read,
  hear and do. By the end the game speaks to the player partly in Romanes and they understand it.
- **Violence costs.** He can fight, and the game lets him, but the story rewards getting out,
  getting others out, and walking away.

### Representation rules (for everyone who writes or builds for this)

1. Ladjo and the Romani characters are written from inside: specific, funny, proud, flawed
   people, not symbols. No mysticism, no fortune-telling as plot machinery, no "noble outsider".
2. Slurs are heard in the world because the world uses them, but sparingly, from characters the
   story does not excuse, and never as a punchline. The narration, menus and HUD never use them.
   **Decide:** the exact line, with the author.
3. Crime is never explained by ethnicity. Ladjo's record is a frame-up; Mallone and his gang are
   gorjers; honest work is always available and usually the better choice.
4. History is told plainly and accurately, with sources, and through people (the Puro's own
   family) more than statistics. See the note in section 9.
5. Romanes is used correctly and consistently, from the word list the project is given, with
   the spelling variants families really use; where we are unsure we ask rather than invent.
6. Before release, have Romani readers and speakers review the script, the voices and the
   history. Budget time for their changes.

### The narrator

A narrator's voice frames the game: over the opening, between acts, and over the ending. The
narrator says plainly what the scenes show: that Gypsies and Travellers have a story, and that
part of it is putting up with this from the papers and from a good portion of the public (not
all of them, and the game shows the ones who are decent). The comment section under any
newspaper story about Travellers is the model for the town's background noise: Gazette letters
pages, phone-in radio, overheard remarks. The narrator carries the context so that characters do
not have to make speeches, and so abuse heard in the world is never left standing unanswered.

**Decided (2026-11-23): the narrator is Abraham,** old (older than in the story), telling these
tales as he travels the new world that came after the fall of the old one. The game we play is
his telling, years later: he did not see the first scenes (he says so: Ladjo told him those parts),
he is in the middle ones, and he tells the ending and Mallone's epilogue to whoever will sit down
by the fire for it. His narration keeps the job above (the Travellers' story, the abuse from the
papers and the public, answered) in his own voice: warm, dry, plain about facts, never a lecture.
In the cast he is `narrator` ("The Puro, years on"), recorded by the same actor as Abraham under
the voice `abraham-old`.

The frame is established lightly: a few lines at the open of scene 01, the close of beat 12 and
the epilogue, and here and there a past tense that gives it away ("there was a mast on Raven Howe
in them days... it's gone now. So are the aeroplanes"; the Gazette's "last front page"). The fall
itself is never explained.

> **For the author to expand:** what the fall of the old world was, when, how long after the
> story Abraham is telling it, what the "new world" he travels looks like, who listens to him
> (the epilogue has children by a fire), and whether the frame is ever shown rather than heard.
> The scenes only hint; nothing in them commits to an answer.

### Mayhem

The genre lets the player run riot, and the game keeps that freedom because the satire needs it:
the player arrives expecting a rampage. But the world answers in character. Hurting ordinary
people brings the muskra's down harder on him than on anyone else, puts "GYPSY THUG" on the
Gazette's front page, shuts doors on the estate that would have hidden him in act three, and
makes Abraham go quiet. Story scenes never require killing and Ladjo never kills in one; fists
are the default, guns are rare and ruinous. A player who rampages can still finish the story,
with a harder road back and a colder welcome.

**Two narrators** (built 2026-11-25, DRAFT lines): the game keeps a record of the player's run
(`core/src/record.rs`), and before Mallone's epilogue (`12-the-papers`) the Gazette's own
write-up of it comes out, four to six front pages, slanted and often wrong (the fight on The
Green a "feud", Mallone a "respected businessman", the honest work never mentioned), and old
Abraham answers each at the fire with what happened. Where the player did real harm the page is
near enough right and the answer is rueful, not a whitewash: what he answers is only the reason
the paper gives (his people).

## 3. People

| Who | What they are | How they are played |
| --- | --- | --- |
| **Ladjo** | Protagonist. Romanichal, thirties, flat cap, waistcoat, red diklo. Horseman, bare-knuckle fighter, just out of prison. Dry, guarded, gentle with animals and old people. | The player. Speaks little at first, more as the game goes on; his Romanes starts at a handful of words. |
| **Abraham**, the Puro | An old Romani man living quietly in town: a horse-dealer in his day (a groiéngro), a widower. Teacher, conscience, the mentor of the journey. | Found at the allotments or Fair Field. Lessons are walks and jobs done together. |
| **Sophi**, his daughter | Works in town, passes as gorjer when she has to, tired of both worlds. Sharp, practical, not waiting to be rescued. | Ally before she is hostage: gives jobs, drives, argues with Ladjo. During the exchange and after it she acts (see 4, beat 9). |
| **Skin and Bone Mallone** | Runs Skelby's drugs from Beckfoot. Heavy-set (decided 2026-11-23: a big, soft-handed man who has never missed a dinner), soft-spoken, respectable front (scrap, skips, a boxing club). The nickname is ironic and kept: it is for what he leaves of you, not for him (Abraham says so, beat 9). Framed Ladjo because Ladjo would not sell for him and beat one of his lads. | Rarely seen until the third act; present through his men, his vans, his name on skips. The model (`person_mallone`) is a big man in his fifties, broad and soft: a full, fleshy face with small eyes and a thin mouth, short greying hair, a thick neck, a belly under a good pale blue shirt, a charcoal suit whose jacket no longer meets over it and a camel overcoat open over all of it; a gold chain at the throat, a heavy gold watch and a gold signet ring. |
| **Garbo** (Steve Garbit) | Mallone's lieutenant (decided 2026-11-23). Grew up on the Garth with Ladjo; friendly, soft, leans on other people's property. Mallone calls him Steven. At the viaduct he will not fight for him. | The offer (beat 3), the exchange (beat 9), the viaduct (beat 11). Cast id `garbo`, the `lieutenant` model. |
| **Mallone's lads** | A pool of henchmen; the two who burn the trap and grab Ladjo at the exchange are not named yet. | Territory, pursuit cars, the warehouse. |
| **The muskra's** | The police: mostly indifferent, some hostile, one decent sergeant (**Decide** whether he matters). | The existing heat system, plus stop-and-search and being moved on. |
| **The estate** | Neighbours who know him: some loyal, some afraid, some who shopped him. | Job givers, gossip, doors that open or shut with his standing. |
| **The cob and the mare** | His horse and the neighbour's. More horses come back to him through the story. | The trap, the Gry job, the end goal. |

**The name.** *Ladjo* echoes "ladged": embarrassed, shamed. It is the name the world hung on him.
Abraham notices it at their first meeting, and what Ladjo is called by the end is part of the
story (the author to decide whether Abraham gives him another name or he keeps it and owns it).

**The charge.** He was sent down for stealing a horse: his own, which Mallone's people had taken.
The title is the charge sheet.

## 4. The journey, beat by beat

The shape follows the hero's journey. Each beat lists **Play** (what the player does with systems
that exist or are planned), **Scene** (cut scene or staged moment), **Words** (Romanes introduced,
spelled as in the project's Lav wordbook) and **Where** (places in `map/data/`).

**Act one: the estate**

1. **Out.** *Ordinary world.* Ladjo walks out of the prison gate with a carrier bag. No lift.
   - Play: a walk and a bus ride into Skelby that teaches moving, looking, and being looked at.
     First stop-and-search within sight of home.
   - Scene: gate, release, the long road; titles over the bus window.
   - Where: a prison gate on the Coast Road north of town (**Build**: new landmark), bus to the
     bus station, on foot to Whinney Garth.
2. **The Green.** *The call.* His varder is where he left it, weathered; the cob is gone, the mare
   next door is thin. A neighbour tells him who has been asking after him.
   - Play: put the camp right (small chores: fire, water, feed), find the cob (the existing
     "Someone's chored the gry" job becomes this story mission), first drive of the trap.
   - Scene: the wagon door; a Gazette front page blowing across the grass ("TRAVELLERS: THE MESS
     THEY LEAVE BEHIND").
   - Words: gry, varder, yog, pani, kushti.
3. **Graft.** *Refusal of the call.* He will not go near Mallone. He tries to earn straight.
   - Play: the job board opens (scrap, hay, chippy, lifts). Prejudice systems switch on: some
     boards will not serve him, the supermarket guard follows him, pay is docked "for the risk".
   - Scene: Garbo, Mallone's lieutenant, leans on the trap and makes the offer: sell for us or leave town.
   - Words: gorjer, muskra, poshes, bickin, kin.
4. **The old man.** *Meeting the mentor.* At Pigeon Bank allotments, or on Fair Field, an old man
   corrects Ladjo's one Romanes phrase and laughs at him.
   - Play: lessons as shared work: leading a horse to water, mending harness, a walk over the
     fields naming what they see (the word appears in the world over the thing). Each lesson
     ends with something practical learned (reading patrin trail-signs, calling the horse).
   - Scene: the first story the Puro tells, over tea: the road out of India.
   - Words: the family, animal, nature and movement sets, a few at a time (section 5).

**Act two: the road**

5. **Crossing over.** *Threshold.* Mallone's lads burn the trap or run the cob onto the main road.
   Ladjo fights, wins, and now it is war whether he wants it or not.
   - Play: first proper fight (bare-knuckle, section 6), first chase with Mallone's cars.
   - Words: kóraméngro, trash, pogger.
6. **Tests, allies, enemies.** A run of missions that open the town and its people:
   the daughter gets him work at the market; a horse fair where he wins back a mare; a coursing
   meet where he hears what Mallone is moving and where; a night taking a family's wagon out past
   a police line; a Gazette reporter he can feed the truth or thump.
   - Play: the existing job types, given story dress and consequences; standing with the estate
     rises or falls on how he does them.
   - Scene: the Puro's second story, at the fair field at dusk: the war, told through his own
     mother's family (section 9).
   - Words: the rest of the wordbook themes; the HUD starts to change language.
7. **The approach.** He decides to get everyone out: horses, wagon, the old man. He scouts the
   moor road and the atching-place the families keep.
   - Play: a long drive with the trap over Skelby Moor; reading patrin to find the hidden lane.
   - Where: a secret camp in a fold of the hills beyond Raven Howe (**Build**: new place).
8. **The ordeal.** Mallone takes the daughter from the market. The price is Ladjo.
   - Play: a frantic search that ends at a phone box with Mallone's voice on the line.
   - Scene: the call; the Puro, for once, with nothing to say.
9. **The exchange.** Ladjo walks into the warehouse on the staithe and hands himself over. She is
   let go. On her way out she leaves him the thing that makes the escape possible: she is part of
   how he gets out, not only why he went in. **Decided (2026-11-23): a key.** In the scuffle when
   Mallone's men grab Ladjo, one of them drops the store room's key; Sophi sees it, picks it up and,
   hugging Ladjo goodbye for them all to see, gets it into his coat. He uses it to get out of the
   store room (beat 10).
   - Play: a walk the player must choose to make, unarmed, through Mallone's men; no fail state
     except turning back.
   - Scene: the exchange itself; Mallone in person; the door shutting.
   - Where: Mallone's warehouse at the docks on Skel Beck staithe (**Build**: docks, warehouse
     interior).
   - Interlude, played as Sophi (`09-the-horsebox`, draft; added 2026-11-25 from the creative
     review): while he is in the store room she takes a horsebox off a farmer at Gill Head,
     loads his cob and Maureen's mare on The Green, gets past a constable on Garth Road because
     she passes ("Do I look like I'd know?"), and drives up to the camp. It goes between 9 and
     10, not after 10: Maureen's "not two hours since" in 11 puts it near midnight, and the
     police are only the estate's weather until Mallone's tip-off.

**Act three: out**

10. **The warehouse.** *Reward by wits.* Held in a store room among the product.
    - Play: escape as a set piece: get free, move through the building without being seen, start
      a fire or free the dogs or drop a load as a diversion, fight only when cornered, take a
      vehicle or go over the water.
11. **The road back.** Mallone's whole crew and, thanks to a tip-off, the muskra's, between the
    docks and the moor. The estates he grew up in are the gauntlet.
    - Play: the game's full chase vocabulary: on foot through ginnels and back lanes, a stolen
      car, the trap, hiding with neighbours who will or will not open the door depending on how
      he treated them in act two.
    - Scene: Mallone on the viaduct, the last confrontation. It is a bare-knuckle fight and Ladjo
      wins it. He does not kill him. He leaves him on the road and goes home.
    - Epilogue (after the credits begin, told by the narrator over Gazette front pages; extended
      2026-11-23): Mallone flies to his villa in Spain to let the bruises heal. When he flies home
      he is arrested at the airport as a heroin distributor; for once the paper prints the right
      man's name. He is jailed; after five years he is released, becomes a born-again Christian
      and then brands himself a prophet; later he is caught up again in a scam selling access to
      political leaders, with foreign dignitaries in on it. The satire is aimed at Mallone and at
      politicians selling access; the dignitaries are corrupt officials like any others: no named
      country, no accents, no stereotype or caricature (of Africans or anyone), and nothing is said
      against the faith itself, only against the man selling it. Written as `12-the-papers` (after
      the homecoming, where the credits begin).
12. **Home.** *Return.* The moor road at first light. Patrin on the gatepost. The fire, the old man
    and his daughter, the horses on the hill.
    - Play: the last drive, unhurried; the HUD entirely in Romanes; then free roam from the camp,
      with horse breeding as the long game.
    - Scene: the Puro greets him in Romanes and he answers without thinking.

## 5. Learning Romanes as a game system

The word list is the project's Lav wordbook (279 words in twelve themes; spellings and
alternates as given there, for example *gry* horse, *varder* wagon, *chor* to steal, *muskra*
policeman, *gorjer* non-Gypsy, *puro* old, *tem* countryside, *patrin* leaf, *yog* fire or gun,
*kushti bak* good luck, *rokker* to talk, *dik* to look, *jin* to know, *atch* to stay).

- **Words are found, then kept.** A word is first *heard* (in the Puro's speech, subtitled with
  the word highlighted), then *met* (it floats over the thing itself the next time Ladjo looks at
  one), then *used* (the player picks it in a short exchange). After that it is *known*.
- **Known words change the game's own language.** The HUD, job cards and map labels switch a
  word at a time: "Horse" becomes "Gry", "Police" becomes "Muskra's", "Money" becomes "Poshes".
  Subtitles of Romani speakers show known words untranslated and unknown ones glossed.
- **Words open things.** Patrin (bundles of twigs and leaves left at junctions) can be read once
  taught, and point to shortcuts, hidden grazing, safe houses and finally the camp. Romani
  characters trust him further the more he can say. Calling the cob by voice is a taught word.
- **Lessons are things done together.** No flashcards in the fiction: grooming, driving,
  bargaining at the fair, cooking on the yog. The wordbook itself is a pause-menu page that
  fills in, in the style of the Lav site.
- **Pace:** about 60 to 80 words across the story, the rest optional through side lessons.

**Build:** word state per save; highlighted subtitles; world labels; HUD string table with two
languages per entry; patrin props and their reading; the wordbook page.

## 6. Systems the story needs

What exists: open town with named places, jobs with stages and markers, reputation and money,
police heat, vehicles including the horse and trap, pedestrians, horses, coursing, time of day.

**Build, in rough order:**

1. **Story missions.** Extend `core/src/jobs.rs` from repeatable jobs to a scripted chain:
   prerequisites, one-off stages, fail and retry points, places unlocked or changed by progress,
   save and resume. Story state drives what the world shows (the burnt trap, the empty tether).
2. **Dialogue.** Lines with speaker, text, optional Romanes gloss, optional audio; subtitles with
   speaker colour; short reply choices; barks for passers-by. Stored as text files in the repo
   (one per scene) so writing does not need code.
3. **Cut scenes in the engine.** A scene file is a timeline: camera moves (the harness already
   has orbit and fixed cameras to build on), character marks and moves, poses and gestures,
   lines, sounds, time of day. Skippable; rendered from the same world so nothing looks pasted
   in. Every scene gets a harness scenario that plays it and saves a contact sheet for review.
4. **Performance.** Characters must be able to stand and talk: idle variety, turning to face a
   speaker, hand gestures, sitting on a step or a wagon shaft, leaning on a gate, holding a mug,
   leading a horse; faces need at least eye direction, blinks and a jaw for speech. This follows
   the skinned-character work.
5. **Prejudice as mechanics.** A standing value per place and person: shops that serve, watch or
   refuse; stop-and-search that costs time and can find what the player is carrying; being moved
   on from a verge; Gazette billboards and front pages that change with events (and get things
   wrong); pay docked or work withheld; the same act drawing more heat for him than for a gorjer.
   Always readable by the player as injustice, never as random punishment.
6. **Mallone's organisation.** Turf (Beckfoot, the docks, two estates), lieutenants, pursuit cars,
   lookouts who phone ahead, a threat level separate from police heat.
7. **Fighting.** Bare-knuckle boxing as the core of hand-to-hand: stance, guard, jab, cross,
   slip; fair fights at the fair and behind the pub for money and standing; the same moves in
   street fights. Guns stay in the game but are rare, loud and bring everything down on him.
8. **Stealth and escape** for the warehouse: sight cones, noise, hiding places, distractions.
9. **Horses as the long game.** Stock that can be won, bought, bred and sold at the fair;
   grazing to find and keep; the camp growing as the reward.
10. **Places** to add to `map/data/`: the prison gate, the docks and warehouse (with an interior),
    the Puro's plot, the phone box of beat 8, safe houses, the hidden camp.

## 7. Sound and voice

- **Voices.** The author records every voice; there is no text-to-speech step. When a scene's
  lines are final, write a plain-text script per scene in `voice/scripts/` (one line per take:
  file name, speaker, the line, a respelling for any Romanes word, a delivery note), say it is
  ready, and the recordings come back into `voice/takes/`. Until a scene is recorded it plays
  with subtitles only.
- **Music.** The score is the author's own. Two EPs are in `assets/music/` (kept out of git;
  these are working copies, to be replaced by the original masters):
  *Tapes from the Trailer* (Take What Is Yours, North Wind Saviour, Arc Angel, Ugly on the
  Outside, Braindead Institution, Gigatronic Message) and *The Darkest Night* (Only Your Self To
  Blame, Im Outside, Darkest Night, The Boot That Kicks In Your Face, Really Sorry).
  First use: a car radio station that plays them in vehicles, then placing tracks against
  scenes. **Decided (2026-11-23):** the release (scene 01) is *North Wind Saviour*; the phone box
  (beat 8) *Gigatronic Message*; the escape (beat 10) *Darkest Night*; the homecoming (beat 12)
  *Only Your Self To Blame*. Still guesses from the titles, for the author to confirm or change:
  *Take What Is Yours* for the cob job (beat 2), *The Boot That Kicks In Your Face* for Mallone's
  motors (beats 5 and 11), *North Wind Saviour* again at the horse fair (beat 6, chosen before the
  release took it). `story/music.txt` lists the cues.
  **The rule (2026-11-24):** the score plays only over staged moments (cut scenes, conversations,
  narration) and fades two seconds after play comes back; otherwise music is the car radio's. A
  scene can hold a track over play on purpose (`music <cue> hold`: the release's, over the walk to
  the bus and the ride). So the cues sit on the staged moment nearest the beat: *Take What Is
  Yours* on Maureen's "You found him, then" (02), *The Boot...* over the trap burning (05) and the
  tip-off (11), *Gigatronic Message* over the call (08), *Darkest Night* over the dark of the store
  room (10), *Only Your Self To Blame* over the homecoming at the fire (12).
  Still needed: a road tune for the trap, fair-day music played in the world, and silence used
  on purpose.
- **The town.** Gulls and surf at the front, the works hum, hooves and iron tyres, estate dogs,
  kids, ice-cream van, pub doors, rain. Prejudice should be audible too: a conversation that
  stops when he walks in.
- **Build:** a small audio layer beyond the current synthesised effects: streamed files, voice
  ducking music, positional one-shots, subtitles timed to audio.

## 8. Cut scenes and staging: the key scenes

| Scene | Where | What it must do | Staging notes |
| --- | --- | --- | --- |
| Release | Prison gate, dawn | Who he is, alone, in one minute | Long lens down the wall; gate; he stands; no one comes |
| The Green | Home | What he lost, what is left | Hand on the wagon's paint; the empty tether; the newspaper |
| The offer | Kerb outside the shops | Mallone's reach, Ladjo's refusal | Garbo leans on the trap; cob shifts; Ladjo never looks at him |
| First lesson | Allotments | The mentor, and warmth | Two men and a kettle; the word over the thing |
| The road out of India | Fireside | The first telling | Stay on the old man's face and hands; no flashback imagery |
| The war | Fair Field, dusk | The second telling | Names and places from his family; long silence after |
| The call | Phone box, night | The ordeal | One shot through the glass; Mallone only as a voice |
| The exchange | Warehouse | He gives himself up | Wide, slow; she passes him; the thing she leaves him |
| The viaduct | Skelby Viaduct | Last confrontation | Town lights below, moor dark behind him |
| Home | The camp, first light | He answers in Romanes | Fire, horses on the skyline, end on the road |

Everything else is staged in play: conversations while walking or driving, with the camera
drifting to a framed two-shot and control never fully taken away.

## 9. History in the game: getting it right

The Puro tells two histories. They need care.

- **Origins.** Linguistic and genetic evidence places Romani origins in northern India, with
  migration west beginning roughly a thousand years ago, reaching Europe in the Middle Ages and
  Britain by the early 1500s. Romanes carries the proof in its words.
- **Persecution before and after the war.** Centuries of expulsion laws, enslavement (in the
  Romanian principalities until the 1850s), forced settlement and removal of children. In Britain:
  the Egyptians Acts, and in living memory evictions and the loss of stopping places.
- **The genocide** (called *Porajmos* or *Samudaripen*). Roma and Sinti were murdered by Nazi
  Germany and by allied and collaborating states: in camps including Auschwitz-Birkenau, by
  shooting in the occupied East, in the Ustaša camps in Croatia, and by deportation and neglect
  elsewhere. Estimates of the dead range from about 200,000 to 500,000. That is commonly put at a
  quarter to a half of Europe's Roma; in some countries (the Czech lands, Croatia, Estonia) almost
  the whole community was destroyed. Recognition came late: West Germany acknowledged it as
  genocide only in 1982.

**Decide:** the outline that started this document says nearly 80% of Europe's Roma were killed.
That is higher than most historians' estimates for Europe as a whole, though true or worse for
particular countries. Because the game's argument is that this history is ignored, its figures
must be ones nobody can wave away. Suggested line for the Puro: he gives no percentage; he names
the people in his family who did not come back and says "in some places, nobody did".

## 10. Making it: order of work

1. **Vertical slice (beats 1 to 4).** Prison gate to the first lesson, about twenty minutes:
   story-mission chain, dialogue with subtitles, three cut scenes, ten words with HUD switching,
   stop-and-search, one prejudiced shop, a recording script for the slice's lines.
   It proves every new system once.
2. **Act one complete,** with the offer scene and Mallone's first move.
3. **Fighting and Mallone's organisation,** then act two missions one at a time.
4. **Docks, warehouse and stealth,** then act three.
5. **Horses as the long game** and post-story free roam.
6. **Review** by Romani readers and speakers at the end of steps 1, 3 and 5.

Each step becomes tasks in `harness/tasks/story.md` with a scenario that plays the content and a
"fixed when" line, like everything else in the project.

## 11. Open questions for the author

1. Whether Ladjo keeps his name at the end or is given another.
2. Names for Mallone's other lads (the two who burn the trap and grab him at the exchange), and
   whether there is a decent sergeant.
3. The music for the scenes the author has not placed (section 7: the guesses there, the moor
   drive of beat 7, the chase of beat 11, the epilogue).
4. How far the HUD goes into Romanes.
5. Who reviews for the community, and when.
6. The fall of the old world that the narrator's frame hints at (the note in section 2).

Settled: Abraham and Sophi; the charge was stealing back his own horse; "ladged" means
embarrassed and the echo is meant; mayhem is allowed and answered by the world; the music is the
author's. Settled 2026-11-23: the narrator is Abraham, old, telling it years later in the world
after the old one fell; Mallone's lieutenant is Garbo (Steve Garbit); Sophi leaves him a key;
Mallone is heavy-set (the nickname ironic); his ending (beaten on the viaduct, Spain, arrested at
the airport, five years, a prophet, the cash-for-access scam); four tracks placed (section 7);
voices are recorded as `.opus` files in `voice/takes/` (the pipeline takes `.wav .ogg .opus .mp3
.m4a .flac`).
