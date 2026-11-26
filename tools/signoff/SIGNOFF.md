# Chore-A-Gry: draft story content for the author's sign-off

*Compiled 2026-11-23 from `docs/STORY.md`, `story/cast.txt`, `story/words.txt`, `story/lav-wordbook.txt`, `story/rules.txt`, `story/music.txt`, `story/scenes/*.txt`, `voice/scripts/*.txt` and the story tasks in `harness/TASKS.md` (S10–S25). No files were changed.*

---

## 1. Summary

**What needs sign-off.** All 15 scene files are marked `draft` ("every line here is a first draft for the author to revise"). None of the voice takes has been recorded (every script says "0 recorded"). Before recording, this document collects the items that need the author's own decision:

1. **Romanes** (section 2). There are 57 spoken lines with Romanes words and 23 HUD objective texts. Each word's spelling, gloss and the respelling guessed for the voice script are given, with flags where a phrase was composed, a word was inflected the English way, or a gloss goes beyond the Lav wordbook. Section 2 also has a glossary of the beats 7–12 words. The glossary is laid out so that it can go straight to the Romani readers and speakers who will review the script (rule 6).
2. **Sensitive draft lines** (section 3). These are the prejudice and abuse spoken by characters, the narrator's answers to it, Mallone's epilogue and the Gazette headlines, and the "years on" frame.
3. **Garbo's backstory** (section 4). The drafter wrote it, not the author. Section 4 also lists the other cast the drafter added.
4. **Other drafter decisions** (section 5). These cover staging, music, history, plot mechanics and inconsistencies found while collecting this document.

**How to use it.** Each item has a take id (`scene.line`, for example `08-the-ordeal.b4`), which is the name in `voice/scripts/<scene>.txt` and of the file in `voice/takes/`. Mark each item **approve**, **change** or **cut**, and write any change on its notes line. In tables, the decision cell is `☐ approve ☐ change ☐ cut` and the last cell is for notes.

The voice scripts are generated from the scene files ("Do not edit: edit the scene and run the pipeline"), so make changes in `story/scenes/<scene>.txt` and then rerun the pipeline.

**Key:**
- **[COMPOSED]**: a phrase built by the drafter from separate wordbook words.
- **[INFLECTED]**: a Romanes word with an English ending (-s, -ed, -'s).
- **[GLOSS+]**: the meaning used goes beyond what the Lav wordbook gives.
- **[NOT IN LAV]**: the word is not in the Lav wordbook.
- **[UNMARKED]**: Romanes-derived but not marked `{id}`, so it gets no gloss and no respelling.
- **[CHECK]**: a question for the author or the reviewers.

---

## 2. Romanes lines

### 2.1 Notes for Romani reviewers

- The project's reference is the Lav wordbook (angloromani.com, read 2026-11-21), copied into `story/lav-wordbook.txt`. `story/words.txt` lists the only words a scene may use.
- Words marked `source docs` in `words.txt` come from `docs/STORY.md`. They have not yet been checked against the wordbook (task S4).
- The words added for beats 7–12 are marked `source lav`. Their respellings are, in the file's own words, "guesses for the author and the Romani reviewers to correct". All the respellings below, including those for beats 1–6, were written by the drafter. None came from a speaker.
- The game's dialogue mixes Romanes words into North East English, as Angloromani does. Rule 5 asks that where we are unsure, we ask rather than invent. Every [COMPOSED], [INFLECTED] and [GLOSS+] flag below is a question for the reviewers.

### 2.2 Spoken lines, in scene order

Format of the Romanes column: *word as written* (wordbook entry, theme): gloss. Respelling: as in the voice script.

#### 02-the-green

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 02-the-green.l1 | Ladjo | "Where's the gry, Maureen?" | gry (Gry, Animals): horse | GRY, to rhyme with dry | | ☐ approve ☐ change ☐ cut | |
| 02-the-green.l5 | Ladjo | "He's sound, though. kushti lad." | kushti (Kushti, People): good / nice / fine | KUSH-tee, the u as in push | | ☐ approve ☐ change ☐ cut | |
| 02-the-green.m8 | Maureen | "Somebody chored him, then." | chored, from chor (Chor, Actions): to steal | none (not marked) | [UNMARKED] [INFLECTED]. It is not glossed and has no respelling. It may be intended as estate slang. | ☐ approve ☐ change ☐ cut | |

#### 03-graft

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 03-graft.o5 | Ladjo | "The last time I said no to him, the muskras came for me in the morning." | muskras (Muskra, People): policeman | MUSK-ra | [INFLECTED] English plural -s | ☐ approve ☐ change ☐ cut | |
| 03-graft.a4 | Ladjo | "I'll earn my poshes straight. Same as I always did." | poshes (Poshes, Numbers & Time): money | POSH-iz | | ☐ approve ☐ change ☐ cut | |
| 03-graft.a5 | Ladjo | "And tell him I don't sell for gorjers. Not his sort." | gorjers (Gorjer, People): non-Gypsy | GOR-jer | [INFLECTED] plural -s. [CHECK] "Not his sort" mirrors Mallone's "Your sort" in 11-the-viaduct.w4. | ☐ approve ☐ change ☐ cut | |

#### 04-the-old-man

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 04-the-old-man.k2 | Ladjo | "kushti bak, old man." | kushti bak (Kushti bak, Feelings): good luck. This is a phrase in the wordbook. | KUSH-tee BAK | | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.k6 | Abraham | "Ladjo. Like ladged. Ashamed. Somebody wanted you that way." | ladged: ashamed, embarrassed | LADJD | [NOT IN LAV]. It is in words.txt (source docs) and is the premise of the hero's name. | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.k8 | Abraham | "We'll see. I'm Abraham. Up here they call me the puro. It means old, which I am." | puro (Puro / Pooro, People): old | POO-ro | [GLOSS+] used as a noun, "the old man" (words.txt from docs; the wordbook gives only the adjective). Variant spelling *pooro*. | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.k9 | Abraham | "The kettle's on the yog. Sit." | yog (Yog, Nature): fire / gun | YOG, to rhyme with dog | | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.w1 | Abraham | "First lesson. dik. Look." | dik (Dik, Actions): to look / see | DIK | | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.w2 | Abraham | "That's pani in the butt. That's yog under the kettle. And I'm the puro." | pani (Pan / Pani · Pauni · Parni, Nature): water / rain; yog: fire; puro: old | PAH-nee; YOG; POO-ro | puro [GLOSS+] as above | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.w3 | Ladjo | "pani. yog." | pani; yog | PAH-nee; YOG | | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.w4 | Abraham | "Now rokker. Talk. Say something with them in." | rokker (Rokker, Actions): to talk | ROCK-er | | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.w5 | Ladjo | "The yog's going out." | yog: fire | YOG | | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.w6 | Abraham | "It is. Fetch us some pani for the kettle, then." | pani: water | PAH-nee | | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.w7 | Abraham | "You'll not jin it all in a day. Nobody does." | jin (Jin, Actions): to know / understand | JIN | | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.t3 | Abraham | "kushti." | kushti: good | KUSH-tee | | ☐ approve ☐ change ☐ cut | |

#### 05-crossing-over

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 05-crossing-over.b3 | Ladjo | "Where's the gry?" | gry: horse | GRY | | ☐ approve ☐ change ☐ cut | |
| 05-crossing-over.b6 | Ladjo | "My dadus fought on this green. His dadus before him." | dadus (Dad / Dadrus · Dadus, Family): father | DAD-us | | ☐ approve ☐ change ☐ cut | |
| 05-crossing-over.l1 | Ladjo | "They can pogger the trap. They'll not have the gry." | pogger (Pogger, Actions): to beat / break; gry | POG-er; GRY | | ☐ approve ☐ change ☐ cut | |
| 05-crossing-over.m2 | Maureen | "Your dadus was a kóraméngro an' all. Never went looking for it either." | dadus; kóraméngro (Kóraméngro, People): boxer | DAD-us; KOR-a-MENG-ro | [GLOSS+] words.txt has "fighter, boxer". [CHECK] Maureen, a gorjer neighbour, uses Romanes. Is that plausible? | ☐ approve ☐ change ☐ cut | |
| 05-crossing-over.l2 | Ladjo | "Keep the gry in with your mare." | gry | GRY | | ☐ approve ☐ change ☐ cut | |
| 05-crossing-over.n3 | Narrator | "He wasn't trash, he told himself. He was angry, and that was worse." | trash (Trash, Feelings): **fear** (noun). The wordbook gives *Trashd* for frightened / afraid. | TRASH | **[CHECK] [GLOSS+]** The adjective use may want *trashd*. Heard aloud, "He wasn't trash" also sounds like the English insult ("Gypsy trash"), spoken by the narrator. Consider rewording. | ☐ approve ☐ change ☐ cut | |

#### 06-market-day

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 06-market-day.s1 | Sophi | "You'll be Ladjo. My dadus says you've been up the allotments drinking all his tea." | dadus: father | DAD-us | | ☐ approve ☐ change ☐ cut | |
| 06-market-day.s3 | Sophi | "bickin. Selling. You'll hate it. It pays." | bickin (Bickin, Actions): to sell | BIK-in | words.txt glosses it "selling" | ☐ approve ☐ change ☐ cut | |
| 06-market-day.r4 | Sophi | "And don't thump anybody. dadus says you thump people." | dadus | DAD-us | | ☐ approve ☐ change ☐ cut | |
| 06-market-day.p4 | Sophi | "Go and kin yourself something hot. I'll tell dadus you behaved." | kin (Kin, Actions): to buy; dadus | KIN; DAD-us | | ☐ approve ☐ change ☐ cut | |

#### 06-the-horse-fair

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 06-the-horse-fair.f1 | Abraham | "That's your grasni in his shafts, Ladjo. I'd know her in the dark." | grasni (Grasni, Animals): mare | GRASS-nee | | ☐ approve ☐ change ☐ cut | |
| 06-the-horse-fair.a3 | Abraham | "Your dadus was a kóraméngro on this field. You box like him. You drop your right like him, an' all." | dadus; kóraméngro: boxer | DAD-us; KOR-a-MENG-ro | | ☐ approve ☐ change ☐ cut | |
| 06-the-horse-fair.a4 | Ladjo | "Come here, girl. Come on, my grasni." | grasni: mare | GRASS-nee | | ☐ approve ☐ change ☐ cut | |

#### 07-the-approach

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 07-the-approach.d1 | Ladjo | "I'm getting out, Abraham. Off the Garth. The grys, the varder. You an' all, if you'll come." | grys (Gry): horses; varder (Varder, Home): wagon | GRY; VAR-der | [INFLECTED] English plural "grys". Reviewers: is there a plural families use? | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.d5 | Abraham | "There's a place. The families have kept it since before you were born. Beyond Raven Howe, in a fold of the grígatem, where the moor drops to the gill." | grígatem (Grígatem, Nature): heath | GRIG-a-tem | [GLOSS+] words.txt has "heath, moor". The wordbook says heath; it also has *Griga*, heather. | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.d6 | Abraham | "Nobody writes it down. You find it by the patrin: leaves and twigs left at the turnings. You'll see them now you know to dik." | patrin (Patrin, Nature): leaf; dik: to look | PAT-rin; DIK | patrin [GLOSS+] The wordbook says only "leaf". The trail-sign sense comes from docs/STORY.md and should be confirmed. | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.d9 | Abraham | "Sophi'll fetch the rest of the stock up after, a few at a time. My chikni can get a horse into a van that wouldn't go in for me." | chikni (Chikni, Family): daughter | CHIK-nee | [CHECK] It is close to *Chikno* (son), so the recording needs care. It is heard only, never learned later. | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.d10 | Abraham | "Take the grasni. She knows a hill when she sees one." | grasni: mare | GRASS-nee | | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.a2 | Ladjo | "I stopped at every one of your patrin." | patrin: leaf / trail-sign (used as a plural) | PAT-rin | [GLOSS+] as above | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.h5 | Abraham | "So we keep this one to ourselves. Out in the tem, nobody counts you." | tem (Tem, Nature): countryside | TEM | | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.h6 | Ladjo | "Then I'll atch here. Me and the grys." | atch (Atch, Movement): to stay; grys | ATCH, to rhyme with catch; GRY | grys [INFLECTED] | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.h7 | Abraham | "kushti. Now go and fetch the rest of them before Mallone notices you've gone." | kushti: good | KUSH-tee | | ☐ approve ☐ change ☐ cut | |

#### 08-the-ordeal

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 08-the-ordeal.n2 | Narrator | "He looked till the rarti came down. The bus station, the pubs, every ginnel she might have run down. Nobody had seen a thing. In Skelby, nobody ever had." | rarti (Rarti, Numbers & Time): night | RAR-tee | | ☐ approve ☐ change ☐ cut | |
| 08-the-ordeal.s3 | Ladjo | "When she's out she'll come to you. Take the rest of the grys up the moor tonight. Don't wait for me." | grys | GRY | [INFLECTED] | ☐ approve ☐ change ☐ cut | |
| 08-the-ordeal.b6 | Ladjo | "Ta, Brenda." | none. "Ta" is English for thanks. | none | [CHECK] In the wordbook *Ta* means "and". It is unmarked and needs no change, but reviewers may want to know. The same applies to 11-the-road-back.m8, "Ta, Maureen." | ☐ approve ☐ change ☐ cut | |

#### 09-the-exchange

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 09-the-exchange.x6 | Ladjo | "kek." | kek (Kek, Everyday): no / not | KEK | This is the first time kek is heard. The header of 08 says "kek (heard)", but no line in 08 uses it. | ☐ approve ☐ change ☐ cut | |
| 09-the-exchange.x13 | Sophi | "dadus says kushti bak." | dadus; kushti bak (wordbook phrase) | DAD-us; KUSH-tee BAK | It calls back to 04.k3: "you say it to a man who's going". | ☐ approve ☐ change ☐ cut | |

#### 10-the-warehouse

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 10-the-warehouse.n3 | Narrator | "Ladjo sat in the dark among Mallone's product, and waited for the rarti to get old." | rarti: night | RAR-tee | | ☐ approve ☐ change ☐ cut | |

#### 11-the-road-back

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 11-the-road-back.n2 | Narrator | "So now it was the lot of them: Mallone's motors behind him, and the muskras in front, who believed every word." | muskras: policemen | MUSK-ra | [INFLECTED] | ☐ approve ☐ change ☐ cut | |
| 11-the-road-back.m4 | Ladjo | "The grys?" | grys | GRY | [INFLECTED] | ☐ approve ☐ change ☐ cut | |

#### 11-the-viaduct

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 11-the-viaduct.v7 | Ladjo | "jal avree, Mallone. Go home." | jal avree (Jal avree, Movement): go away. This is a phrase in the wordbook. | JAL a-VREE | The word is "learned" on 11-the-viaduct.n2, a narrator line that does not contain it. | ☐ approve ☐ change ☐ cut | |
| 11-the-viaduct.w2 | Ladjo | "kek." | kek: no | KEK | | ☐ approve ☐ change ☐ cut | |

#### 12-home

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 12-home.d2 | Ladjo | "You went back for the grys." | grys | GRY | [INFLECTED] | ☐ approve ☐ change ☐ cut | |
| 12-home.d6 | Sophi | "Get up on the trap. dadus has put a patrin on the stiggerus for you, like you'd not find us by now." | dadus; patrin; stiggerus (Stiggerus, Home): gate | DAD-us; PAT-rin; STIG-er-us | | ☐ approve ☐ change ☐ cut | |
| 12-home.d7 | Sophi | "I'll walk. Go slow, mind. The grasni's had a long night an' all." | grasni: mare | GRASS-nee | | ☐ approve ☐ change ☐ cut | |
| **12-home.h1** | Abraham | "kushti divvus, my chavo. av akai." | kushti: good; divvus (Divvus, Numbers & Time): day; chavo (Chavo, Family): boy; av akai (Av akai, Movement): come here, a phrase in the wordbook | KUSH-tee; DIV-us; CHAV-o; AV a-KYE | **[COMPOSED]** "kushti divvus" (good + day) and "my chavo" are the drafter's. Only "av akai" is a phrase from the source. [GLOSS+] words.txt glosses chavo as "boy, lad" for a grown man. [CHECK] Said aloud, the respelling CHAV-o may call up the English "chav". | ☐ approve ☐ change ☐ cut | |
| **12-home.h2** | Ladjo | "misto, puro. atchava." | misto (Misto, Feelings): well / all right; puro: old; atchava (Atchava, Movement): I stay / remain, a phrase in the wordbook | MIS-toe; POO-ro; ATCH-a-va | **[COMPOSED]** The line is assembled from separate entries. Is "misto" a natural answer to "kushti divvus"? [GLOSS+] puro is used as a form of address ("old man"). This is the game's climactic line. | ☐ approve ☐ change ☐ cut | |
| 12-home.h4 | Sophi | "dadus. Sit down before you fall down." | dadus | DAD-us | | ☐ approve ☐ change ☐ cut | |
| 12-home.n1 | Narrator | "He answered me in our own words, without stopping to think, and I knew then he'd atch." | atch: to stay | ATCH | | ☐ approve ☐ change ☐ cut | |

#### 12-the-papers

| Take | Speaker | Line | Romanes | Respelling | Flags | Decision | Notes |
|---|---|---|---|---|---|---|---|
| 12-the-papers.p5 | Narrator | "He'd have called himself a rashái if he'd known the word. He called himself a prophet, and charged at the door." | rashái (Rashái, People): priest / minister | rash-EYE | [CHECK] A Romani word for priest is used in a joke about a fraud. The joke is aimed at him, but reviewers should see it. | ☐ approve ☐ change ☐ cut | |
| 12-the-papers.p8 | Narrator | "They lullered the lot of them. The Gazette had it on the front page for a week. It was nearly the last front page it ever had." | lullered, from luller (Luller, Actions): to arrest | LULL-er | [INFLECTED] English past tense -ed | ☐ approve ☐ change ☐ cut | |

### 2.3 Romanes in HUD objective texts (not voiced)

These texts are shown in the form `{word|English}`: the English until the player knows the word, then the Romanes. Rule 2 also governs this text.

| Scene / stage | Text | Words | Decision | Notes |
|---|---|---|---|---|
| 02 door; hay | "The {varder\|wagon}, where he left it" / "A bale for the mare, from behind the {varder\|wagon}" | varder | ☐ approve ☐ change ☐ cut | |
| 02 tether; cob | "The {gry\|cob}'s tether" / "Find the {gry\|cob}" | gry (shown for "cob") | ☐ approve ☐ change ☐ cut | |
| 02 fire | "Get a {yog\|fire} going at the hearth" | yog | ☐ approve ☐ change ☐ cut | |
| 02 feed | "Hay and {pani\|water} for Maureen's mare" | pani | ☐ approve ☐ change ☐ cut | |
| 03 work | "A day's graft: the board at the {varder\|wagon}, or any board in town" | varder | ☐ approve ☐ change ☐ cut | |
| 04 water; kettle | "{pani\|Water} from the butt, for the kettle" / "Water on the {yog\|fire}" | pani, yog | ☐ approve ☐ change ☐ cut | |
| 05 run | "Smoke over The Green. Get to the {varder\|wagon}" | varder | ☐ approve ☐ change ☐ cut | |
| 06-market pitch | "A day on the pitch: {bickin\|selling} for a man with a bad back" | bickin | ☐ approve ☐ change ☐ cut | |
| 06-fair bout; home | "A fair fight for the {grasni\|mare}. Stay on your feet" / "Drive the {grasni\|mare} home to The Green" | grasni | ☐ approve ☐ change ☐ cut | |
| 07 decide; fire | "Abraham, on the {varder\|wagon} step" / "Abraham, at the {yog\|fire}" | varder, yog | ☐ approve ☐ change ☐ cut | |
| 07 moor | "Over the {grigatem\|moor} with the {grasni\|mare}: up to Raven Howe" | grígatem [GLOSS+ "moor"], grasni | ☐ approve ☐ change ☐ cut | |
| 07 sign1 | "Something by the road, at the cattle grid. {dik\|Look} at it" | dik | ☐ approve ☐ change ☐ cut | |
| 07 sign2; camp | "Where the {patrin\|trail-sign} points: ..." / "Follow the {patrin\|signs} into the fold" | patrin [GLOSS+] | ☐ approve ☐ change ☐ cut | |
| 10 door | "The key in his coat. The store room {wooder\|door}, quiet as you can" | wooder (Wooder, Home): door. **Never spoken in any line.** | ☐ approve ☐ change ☐ cut | |
| 10 away | "Mallone's van, at the bays. {praster\|Run} for it: out over Beckfoot Bridge" | praster (Praster, Movement): to run. **Never spoken.** [CHECK] It is used as an imperative ("Run for it"). The wordbook also has *Jass*, run away. | ☐ approve ☐ change ☐ cut | |
| 11-road-back ginnels | "... The {muskra\|police} have Garth Road shut" | muskra (here for "police" as a body) | ☐ approve ☐ change ☐ cut | |
| 12-home drive | "{kushti}. The {grasni\|mare}, the {patrin\|sign} on the {stiggerus\|gate}, the {yog\|fire}, the {puro\|old man}. No hurry" | kushti (no English fallback), grasni, patrin, stiggerus, yog, puro [GLOSS+ "old man"] | ☐ approve ☐ change ☐ cut | |

### 2.4 Composed and flagged phrases

| # | Item | Where | Issue | Decision | Notes |
|---|---|---|---|---|---|
| 1 | "kushti divvus, my chavo. av akai" | 12-home.h1 | [COMPOSED] (known) | ☐ approve ☐ change ☐ cut | |
| 2 | "misto, puro. atchava" | 12-home.h2 | [COMPOSED] (known) | ☐ approve ☐ change ☐ cut | |
| 3 | "He wasn't trash" | 05-crossing-over.n3 | Adjective use. The wordbook's adjective is *trashd*. It also sounds like the English insult. | ☐ approve ☐ change ☐ cut | |
| 4 | English inflections: grys, muskras, gorjers, lullered, chored | 07.d1, 07.h6, 08.s3, 11-rb.m4, 12-home.d2; 03.o5, 11-rb.n2; 03.a5; 12-papers.p8; 02.m8 | [INFLECTED]. Ask reviewers which forms families use. | ☐ approve ☐ change ☐ cut | |
| 5 | puro as a noun or form of address ("the puro", "old man") | 04.k8, 04.w2, 12-home.h2, 12-home HUD | The wordbook gives the adjective "old" only. The noun sense comes from docs/STORY.md. | ☐ approve ☐ change ☐ cut | |
| 6 | patrin as "trail-sign" | 07.d6, 07.a2, 07 HUD, 12-home.d6 | The wordbook gives "leaf" only. | ☐ approve ☐ change ☐ cut | |
| 7 | grígatem as "moor" | 07.d5, 07 HUD | The wordbook gives "heath". | ☐ approve ☐ change ☐ cut | |
| 8 | ladged | 04.k6 (and the hero's name) | [NOT IN LAV]. It is in words.txt from docs only. | ☐ approve ☐ change ☐ cut | |
| 9 | chored | 02-the-green.m8 | [UNMARKED]. It gets no gloss or respelling. | ☐ approve ☐ change ☐ cut | |
| 10 | Romanes in a gorjer's mouth (Maureen: dadus, kóraméngro) | 05.m2 | [CHECK] plausibility | ☐ approve ☐ change ☐ cut | |

Every word marked `{id}` in the scenes is in both `story/words.txt` and the Lav wordbook, except **ladged** (words.txt only) and the unmarked **chored**, whose root *chor* is in both. `groiéngro`, `diklo`, `churi` and `chor` are in words.txt but no line uses them.

### 2.5 Words new in beats 7–12

`story/words.txt` adds **15** words under "beats 7–12", so the "16" in the request does not match the file. Three more are first heard or learned in beat 7, but they were already in words.txt from docs/STORY.md: **patrin, tem and atch**. Including them, 18 words reach the player in beats 7–12. All spellings follow the Lav wordbook. The respellings are the drafter's guesses.

| Word (words.txt) | Lav wordbook entry (theme) | Lav gloss | words.txt gloss | Respelling (guess) | First heard | First learned | Decision | Notes |
|---|---|---|---|---|---|---|---|---|
| grígatem | Grígatem (Nature) | heath | heath, moor | GRIG-a-tem | 07-the-approach.d5 (Abraham) | 07 stage `moor` (HUD) | ☐ approve ☐ change ☐ cut | |
| chikni | Chikni (Family) | daughter | daughter | CHIK-nee | 07-the-approach.d9 (Abraham) | never (heard only) | ☐ approve ☐ change ☐ cut | |
| chavo | Chavo (Family) | boy | boy, lad | CHAV-o | 12-home.h1 (Abraham) | 12-home.h1 | ☐ approve ☐ change ☐ cut | |
| kek | Kek (Everyday) | no / not | no, not | KEK | 09-the-exchange.x6 (Ladjo; Garbo glosses it in x8) | 09.x6 | ☐ approve ☐ change ☐ cut | |
| rarti | Rarti (Numbers & Time) | night | night | RAR-tee | 08-the-ordeal.n2 (narrator) | 08.n2 | ☐ approve ☐ change ☐ cut | |
| wooder | Wooder (Home) | door | door | WOOD-er | 10-the-warehouse, stage `door` (HUD only, never spoken) | same | ☐ approve ☐ change ☐ cut | |
| praster | Praster (Movement) | to run | to run | PRAS-ter | 10-the-warehouse, stage `away` (HUD only, never spoken) | same | ☐ approve ☐ change ☐ cut | |
| jal avree | Jal avree (Movement) | go away | go away | JAL a-VREE | 11-the-viaduct.v7 (Ladjo) | 11-the-viaduct.n2 (the line does not contain it) | ☐ approve ☐ change ☐ cut | |
| av akai | Av akai (Movement) | come here | come here | AV a-KYE | 12-home.h1 (Abraham) | 12-home.h1 | ☐ approve ☐ change ☐ cut | |
| atchava | Atchava (Movement) | I stay / remain | I stay | ATCH-a-va | 12-home.h2 (Ladjo) | 12-home.h2 | ☐ approve ☐ change ☐ cut | |
| misto | Misto (Feelings) | well / all right | well, all right | MIS-toe | 12-home.h2 (Ladjo) | 12-home.h2 | ☐ approve ☐ change ☐ cut | |
| divvus | Divvus (Numbers & Time) | day | day | DIV-us | 12-home.h1 (Abraham) | 12-home.h1 | ☐ approve ☐ change ☐ cut | |
| stiggerus | Stiggerus (Home) | gate | gate | STIG-er-us | 12-home.d6 (Sophi) | 12-home stage `drive` | ☐ approve ☐ change ☐ cut | |
| luller | Luller (Actions) | to arrest | to arrest | LULL-er | 12-the-papers.p8 (narrator, as "lullered") | 12-the-papers.p8 | ☐ approve ☐ change ☐ cut | |
| rashái | Rashái (People) | priest / minister | priest, minister | rash-EYE | 12-the-papers.p5 (narrator) | 12-the-papers.p5 | ☐ approve ☐ change ☐ cut | |
| *patrin* (already in docs list) | Patrin (Nature) | leaf | leaf; a trail-sign | PAT-rin | 07-the-approach.d6 | 07 stage `sign2` | ☐ approve ☐ change ☐ cut | |
| *tem* (already in docs list) | Tem (Nature) | countryside | the countryside | TEM | 07-the-approach.h5 | 07.h5 | ☐ approve ☐ change ☐ cut | |
| *atch* (already in docs list) | Atch (Movement) | to stay | to stay, to stop | ATCH | 07-the-approach.h6 | 07.h6 | ☐ approve ☐ change ☐ cut | |

---

## 3. Draft lines flagged for sign-off

**Rules being checked** (docs/STORY.md section 2):

- **Rule 2:** slurs are heard in the world "sparingly, from characters the story does not excuse, and never as a punchline. The narration, menus and HUD never use them."
- **Rule 3:** crime is never explained by ethnicity.
- **The narrator's job:** "abuse heard in the world is never left standing unanswered."

None of the words on the ban list in `story/rules.txt` (gyppo, pikey, didicoy, knacker, tinker and variants) appears in any scene. None of the `warn-anywhere` words appears either.

### 3.1 Brenda at the market: the bystander and the police

**08-the-ordeal.b4** and **.b5** (Brenda, the stallholder). The scene header gives the intent: Brenda "saw it (Sophi went for them with a frying pan: she is not waiting to be rescued)."

> **b3** Brenda: "Up past the church. She went for one of them with a frying pan off her own stall. Caught him a beauty, an' all."
>
> **b4** Brenda: "Nobody else lifted a finger. Somebody said she was only a Gypsy lass, and they all went back to their tea towels." *(note: "ashamed of them, and of herself")*
>
> **b5** Brenda: "I rang the police. They asked was she a Traveller. I said I thought so, and they said she'll have gone off with her own." *(no note; face angry)*
>
> **b6** Ladjo: "Ta, Brenda." *(already moving)*

Check against the rules:
- Neither line contains a slur.
- The prejudice is reported by a sympathetic gorjer who is ashamed of it, so it is framed and answered within the line. The speakers are an unnamed bystander and the police, whom the story does not excuse.
- It is not a punchline.
- Brenda says she rang the police, as Maureen did in 02.m2, and both calls came to nothing. The pattern is consistent.
- The police line gets no direct narrator answer. It is answered indirectly by Mallone's "Who do you think they'd believe?" (08.c7) and by "the muskras in front, who believed every word" (11-the-road-back.n2).

**08-the-ordeal.b4**: ☐ approve ☐ change ☐ cut. Notes: ____________________

**08-the-ordeal.b5**: ☐ approve ☐ change ☐ cut. Notes: ____________________

### 3.2 Mallone: "That's the thing with your lot. Family."

> **c7** Mallone: "And don't bother ringing the police, son. Who do you think they'd believe?" *(genuinely curious)*
>
> **c8** Ladjo: "I'll come." *(after a long breath; quiet)*
>
> **c9** Mallone: "I know you will. That's the thing with your lot. Family." *(as if it were a weakness he has found in a machine)*

The narrator's answer comes at the end of the scene:

> **08-the-ordeal.n4** Narrator: "He asked me what to say, and I'd nothing. All that summer I'd had a word for everything."
>
> **08-the-ordeal.n5** Narrator: "I've been on the road a lot of years since. I still haven't found one for that night."
>
> **08-the-ordeal.n6** Narrator: "Mallone thought family was a weakness of ours. He never had one he'd have crossed the road for." *(note: "the answer to c9, years late and certain")*

Check: Mallone is the story's villain, so he is not excused. "Your lot" generalises about a whole people, which is prejudice but not a slur. The narrator answers it explicitly.

**08-the-ordeal.c9**: ☐ approve ☐ change ☐ cut. Notes: ____________________

**08-the-ordeal.n6**: ☐ approve ☐ change ☐ cut. Notes: ____________________

### 3.3 Mallone: "Your sort never have."

> **11-the-viaduct.w1** Mallone: "Go on, then. Finish it." *(sat on the road, bleeding; frightened for the first time in years)*
>
> **w2** Ladjo: "kek." *(quiet)*
>
> **w3** Ladjo: "I'm going home."
>
> **w4** Mallone: "Home? You've no home. Your sort never have." *(spat; it is all he has left)*
>
> **11-the-viaduct.n1** Narrator: "He had, though. It was up the moor road, and the fire was lit." *(certain; warm)*
>
> **n2** Narrator: "He left Mallone sat on the road with the whole town lit up under him, and he never once looked back. I asked him after if he'd wanted to. He said not for long." *(a smile at the end)*

Check: the speaker is the beaten villain, the line is not a punchline, and the narrator answers it at once. Ladjo's own "Not his sort" in 03-graft.a5 is a mirror of this line and may be wanted or not.

**11-the-viaduct.w4**: ☐ approve ☐ change ☐ cut. Notes: ____________________

**11-the-viaduct.n1**: ☐ approve ☐ change ☐ cut. Notes: ____________________

### 3.4 The epilogue: Mallone's end (12-the-papers)

The intent, from the scene header and docs/STORY.md beat 11: "The satire is on Mallone and on politicians selling access: the dignitaries are corrupt officials like any others (no country, no accents, no caricature), and the faith itself is left alone. And the papers, which never printed who put Ladjo away."

The full narrator epilogue follows, with the Gazette headlines shown as cut-scene title cards at the points where they appear. Card 0 is the title, "CHORE-A-GRY".

> **[Headline 1]** **AIRPORT DRUGS SWOOP**. *The Skelby Gazette: Skelby businessman held as he flies home from Spain*
>
> **12-the-papers.p1**: "Mallone flew out to his villa in Spain to let the bruises go down. When he flew home there were men waiting for him at the airport, and they weren't his." *(relishing it, quietly)*
>
> **[Headline 2]** **'SKIN AND BONE' JAILED**. *The Skelby Gazette: scrap and skips boss was the town's heroin king*
>
> **p2**: "Heroin. A lot of it, and a lot of years of it. For once the paper printed the right man's name." *(dry)*
>
> **p3**: "It never did print who'd put Ladjo away. You don't sell papers saying sorry."
>
> **[Headline 3]** **JAILBIRD 'PROPHET'**. *The Skelby Gazette: ex-con packs church hall; collection 'not compulsory, but noted'*
>
> **p4**: "He did five years. He came out a born-again Christian, which I've no quarrel with. Then he came out a prophet, which I have." *(careful; the joke is on the man, not on the faith)*
>
> **p5**: "He'd have called himself a rashái if he'd known the word. He called himself a prophet, and charged at the door."
>
> **[Headline 4]** **CASH FOR ACCESS**. *The Skelby Gazette: 'prophet' sold time with ministers*
>
> **p6**: "The last I heard of him, he was selling handshakes. Ten minutes with a minister, for a price, and a foreign dignitary or two stood behind to make it look important." *(deadpan)*
>
> **p7**: "The dignitaries were as bent as the ministers, and the ministers were as bent as him. Bent's the same in every language. I should know, I speak two." *(even-handed: corruption, not any people)*
>
> **p8**: "They lullered the lot of them. The Gazette had it on the front page for a week. It was nearly the last front page it ever had." *(the frame, glimpsed and let go)*
>
> **p9**: "Right. The fire's low. Who wants to hear about the horses?" *(warm; the end)*

**How it meets the representation rules:**
- **No named country for the dignitaries.** They are only "a foreign dignitary or two". The one country named is Spain, and only as the place of Mallone's villa, as in the author's own outline.
- **No accents and no caricature.** The dignitaries never speak, are not described physically, and have no origin. p7 makes them exactly as corrupt as the British ministers and as Mallone, which puts the satire on the access trade, not on foreigners.
- **The faith is left alone.** p4 says "which I've no quarrel with" in so many words, and headline 3's joke is about collecting money.
- **Rule 3.** The crime is a gorjer's (heroin, cash for access). The Gazette, the paper that ran "TRAVELLERS: THE MESS THEY LEAVE BEHIND", now calls Mallone "Skelby businessman". p3 makes the point that it never printed who framed Ladjo.
- **Rule 2.** There are no slurs in the headlines (HUD/title) or the narration.

Points for the author to check:
- **p7, "Bent's the same in every language. I should know, I speak two."** The joke is that he knows the word in both his languages. A listener could take "I should know" to mean that he, a Romani man, knows about being bent, which brushes against rule 3. A safer close might be "...I've heard it in two" or similar.
- **p5.** A Romani word is used in mockery of a fraud preacher (see 2.2).
- **Headlines 1 and 4** show the Gazette's habit (respectful about the gorjer "businessman"). This is intended satire. Confirm.

| Item | Take / card | Decision | Notes |
|---|---|---|---|
| Headline 1 "AIRPORT DRUGS SWOOP" | 12-the-papers cut, t=6 | ☐ approve ☐ change ☐ cut | |
| Headline 2 "'SKIN AND BONE' JAILED" | t=15.4 | ☐ approve ☐ change ☐ cut | |
| Headline 3 "JAILBIRD 'PROPHET'" | t=29.8 | ☐ approve ☐ change ☐ cut | |
| Headline 4 "CASH FOR ACCESS" | t=47.2 | ☐ approve ☐ change ☐ cut | |
| Spain / the airport | 12-the-papers.p1 | ☐ approve ☐ change ☐ cut | |
| Heroin, the right man's name | p2 | ☐ approve ☐ change ☐ cut | |
| Never printed who put Ladjo away | p3 | ☐ approve ☐ change ☐ cut | |
| **Born-again, "which I've no quarrel with... a prophet, which I have"** | **p4** | ☐ approve ☐ change ☐ cut | |
| rashái joke | p5 | ☐ approve ☐ change ☐ cut | |
| Selling handshakes, foreign dignitaries | p6 | ☐ approve ☐ change ☐ cut | |
| **"Bent's the same in every language. I should know, I speak two."** | **p7** | ☐ approve ☐ change ☐ cut | |
| Lullered; the last front page | p8 | ☐ approve ☐ change ☐ cut | |
| Close | p9 | ☐ approve ☐ change ☐ cut | |

### 3.5 The "years on" frame: hints at the fall of the old world

docs/STORY.md says the frame is established lightly and "the fall itself is never explained". Open question 6 asks what the fall was, when it happened and who listens. These lines commit the story to the following:

| Take | Line | What it implies | Decision | Notes |
|---|---|---|---|---|
| 01-out.n0 | "Sit down, then. I've told this one on a lot of roads. There's fewer roads now, so I tell it while there's somebody to listen." | Roads lost; fewer listeners | ☐ approve ☐ change ☐ cut | |
| 01-out.n2 | "...I didn't know him yet. He told me this part himself." | Telling at second hand | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.n1 | "...That was me. He came, he told me after, mostly to get off the Garth." | Frame | ☐ approve ☐ change ☐ cut | |
| 05-crossing-over.n2 | "...Mallone's lads have never been up Pigeon Bank." | [CHECK] The present tense ("have never") is odd for a telling years later. | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.n1 | "There was a mast on Raven Howe in them days, blinking red all night for the aeroplanes. It's gone now. So are the aeroplanes." | No more air travel | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.n2 | "Our people crossed that moor for longer than anybody wrote down. Nobody put the way on a map. That was the point of it." | History, not the fall | ☐ approve ☐ change ☐ cut | |
| 08-the-ordeal.n5 | "I've been on the road a lot of years since. I still haven't found one for that night." | Years on the road | ☐ approve ☐ change ☐ cut | |
| 09-the-exchange.n3 | "He told me after he counted the bolts going across. Three. I've heard a lot of doors shut on our people. That one I wasn't there for, and I still hear it." | Frame; persecution | ☐ approve ☐ change ☐ cut | |
| 11-the-viaduct.n2 | "...I asked him after if he'd wanted to. He said not for long." | Frame | ☐ approve ☐ change ☐ cut | |
| 12-home.n2 | "The town's gone now, the way most of the towns went. The Gazette, the warehouse, the viaduct. The moor's still there. The moor never cared." | Towns gone; the strongest hint | ☐ approve ☐ change ☐ cut | |
| 12-home.n3 | "I tell it on the road, to whoever'll sit down for it. Children, mostly. They like the bit with the frying pan." | The audience is children (open question 6) | ☐ approve ☐ change ☐ cut | |
| 12-home.n4 | "They ask me what became of Ladjo. He bred horses. He was left alone, which is all he ever asked for. That's the end of it." | Ladjo's fate. His name at the end is still open question 1. | ☐ approve ☐ change ☐ cut | |
| 12-home.n5 | "And then they ask me what became of Mallone." | Lead into the epilogue | ☐ approve ☐ change ☐ cut | |
| 12-the-papers.p8 | "...It was nearly the last front page it ever had." | The Gazette ended soon after. The brief quoted it as "the last front page it ever had", but the draft says **"nearly"**. | ☐ approve ☐ change ☐ cut | |
| 12-the-papers.p9 | "Right. The fire's low. Who wants to hear about the horses?" | Fireside frame | ☐ approve ☐ change ☐ cut | |

### 3.6 Other prejudice and abuse in scenes 07–12

| Take | Speaker | Line | Check against rules | Decision | Notes |
|---|---|---|---|---|---|
| 07-the-approach.d3 | Abraham | "Where were you thinking? Whitby? They'll have the council out before you've got the kettle on." | Prejudice is described by a Romani character, not voiced against him. It names a real town's council. Confirm. | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.h2–h4 | Abraham | "Because every field we ever stopped on, somebody wanted us off it." / "...ditched them, fenced them, put boulders across the gateways." / "...In ninety-four Parliament took the duty away. Now nobody has to find us anywhere." | History told plainly (rules 4 and 5). See 5.4. | ☐ approve ☐ change ☐ cut | |
| 08-the-ordeal.c3 | Mallone | "Safe. Warm. She's been calling my lads some names, mind. She's her father's daughter." | Mild. No breach. | ☐ approve ☐ change ☐ cut | |
| 08-the-ordeal.c7 | Mallone | "And don't bother ringing the police, son. Who do you think they'd believe?" | Institutional prejudice voiced by the villain. It is shown true in 11-the-road-back. Fine. | ☐ approve ☐ change ☐ cut | |
| 09-the-exchange.x4 | Mallone | "You could've been working for me, you know. Nice car. Nice house. Instead of all that." | Contempt for his way of life. It is answered by "kek" (x6). Fine. | ☐ approve ☐ change ☐ cut | |
| 09-the-exchange.x10 | Mallone | "Course. I'm not an animal." | No breach | ☐ approve ☐ change ☐ cut | |
| **11-the-road-back.n1** | **Narrator** | "Mallone rang the police himself. A Gypsy had broken into his warehouse, he said, and made off with a van. For once they came quick." *(dry as dust)* | **[CHECK] Borderline.** The narrator voices Mallone's prejudiced framing in reported speech. "Gypsy" is not a banned word, and the narrator uses "Gypsies and Travellers" himself in 01.n1. The irony ("he said", "for once they came quick") and n2 ("who believed every word") answer it. It is acceptable under the rules if reported speech is allowed in narration, but **the author should decide** whether the narrator may relay a character's prejudice at all. | ☐ approve ☐ change ☐ cut | |
| 11-the-road-back.m2–m3 | Maureen | "There's police all up Garth Road, and Mallone's lot an' all. Never seen them on the same side of the street before." / "Well. Not where you could see." | About police collusion, not ethnicity. Fine. | ☐ approve ☐ change ☐ cut | |
| 11-the-viaduct.v1–v2 | Mallone / Ladjo | "That was my van." / "It's on Beckfoot Bridge. I left the keys in. I'm not a thief." | Answers the charge sheet and is in line with rule 3. | ☐ approve ☐ change ☐ cut | |

No line in 07–12 has a slur, and none breaks rule 2 outright. The only one that needs a ruling is 11-the-road-back.n1.

---

## 4. Garbo's backstory (drafter's, not the author's)

**Summary.** docs/STORY.md section 3 and `story/cast.txt` record Garbo, Steve Garbit, as Mallone's lieutenant, "decided 2026-11-23". The same table row adds "Grew up on the Garth with Ladjo; friendly, soft, leans on other people's property. Mallone calls him Steven. At the viaduct he will not fight for him." That backstory came from the drafter. In the scenes he is friendly with Ladjo from the start ("Good to see you out"). In the delivery notes, "they were at school together" (09.x1) and "he grew up on the Garth; he knows" (09.x8), which is why he can translate *kek* for Mallone. He is "not unkind" to Sophi as she leaves. At the viaduct he refuses to fight and gives their shared childhood as the reason. The school detail exists only in a delivery note. The implication that Garth kids picked up Romanes is new as well. Confirm all of it, or say which parts were the author's.

**Lines where it shows:**

> **03-graft.o1** Garbo: "Now then, Ladjo. Good to see you out." *(soft, friendly, a man leaning on someone else's property)*
>
> **03-graft.o2** Garbo: "Mr Mallone sends his regards. He's got work for a lad who knows the Garth."
>
> **03-graft.a6** Garbo: "Your choice, pal. You've got till the fair." *(pats the trap as he goes)*

> **09-the-exchange.x1** Garbo: "Hands, Ladjo. Sorry, like." *(almost apologetic; they were at school together)*
>
> **x2** Mallone: "Ladjo. On your own, and on time. I said he would, Steven, didn't I?"
>
> **x3** Garbo: "You did, Mr Mallone."

> **09-the-exchange.x6** Ladjo: "kek." *(one word, flat)*
>
> **x7** Mallone: "What's that, then?"
>
> **x8** Garbo: "It's no, Mr Mallone." *(he grew up on the Garth; he knows)*
>
> **x9** Ladjo: "Let her go."

> **09-the-exchange.x15** Garbo: "Out you go, pet. Go on." *(not unkind)*

> **11-the-viaduct.v3** Mallone: "Steven. Sort him out."
>
> **v4** Garbo: "Nah." *(a long time coming)*
>
> **v5** Garbo: "I grew up on the Garth with him, Mr Mallone. You don't pay me enough for this."
>
> **v6** Mallone: "Then I'll do it myself." *(taking his coat off...)*

| Item | Decision | Notes |
|---|---|---|
| Grew up on the Garth with Ladjo | ☐ approve ☐ change ☐ cut | |
| At school together (09.x1 note) | ☐ approve ☐ change ☐ cut | |
| Knows "kek" (09.x8) | ☐ approve ☐ change ☐ cut | |
| Refuses to fight at the viaduct (11-the-viaduct.v4–v5) | ☐ approve ☐ change ☐ cut | |
| Mallone calls him "Steven" | ☐ approve ☐ change ☐ cut | |

### 4.1 Other cast added by the drafter

| Cast id | Name | Voice file | Where | What the drafter made them | Decision | Notes |
|---|---|---|---|---|---|---|
| `narrator` | **The Puro, years on** | `abraham-old` (same actor as Abraham, filed apart) | 01, 03, 04, 05, 07–12 | Old Abraham, telling it years later in the world after the old one fell. The decision is the author's (2026-11-23). The draft lines, the frame hints in 3.5 and the audience of children are the drafter's. | ☐ approve ☐ change ☐ cut | |
| `stallholder` | **Brenda** | `brenda` | 08-the-ordeal | Stallholder on the pitch next to Sophi's. She saw Sophi taken, reports the bystanders and the police, and is ashamed. | ☐ approve ☐ change ☐ cut | |
| `maureen` | Maureen | `maureen` | 02, 05, 11-the-road-back | Neighbour on the Garth, owner of the mare. She hides him in beat 11 ("she has lived here forty years"). STORY.md names her only as "a neighbour". | ☐ approve ☐ change ☐ cut | |
| `dealer` | The dealer | `dealer` | 06-the-horse-fair | Gorjer horse-dealer who bought the stolen mare off Beckfoot lads. He keeps his word after the fair fight. | ☐ approve ☐ change ☐ cut | |
| `constable` | The constable | `constable` | 01-out (and present in 11-the-road-back, no lines) | Stop-and-search. Cast notes say "This one is not" the decent sergeant (open question 2/3). | ☐ approve ☐ change ☐ cut | |
| `lad-one`, `lad-two` | Mallone's lad / other lad | `lad-one`, `lad-two` | 05, 09, 10 | Unnamed (open question 2). lad-one drops the key. | ☐ approve ☐ change ☐ cut | |
| none (mentioned only) | The farmer at Gill Head | none | 07-the-approach.d8, 11-the-road-back.m5 | Gives Abraham a lift and lends Sophi a horsebox | ☐ approve ☐ change ☐ cut | |

---

## 5. Other choices the drafter made

| # | Choice | Where | Detail | Decision | Notes |
|---|---|---|---|---|---|
| 1 | **Mallone's epilogue in its own scene** | `12-the-papers` (needs `12-home`) | STORY.md puts the epilogue under beat 11. The drafter moved it after the homecoming, "where the credits begin". 12-home.n5 ("And then they ask me what became of Mallone") leads into it, and it opens on a "CHORE-A-GRY" title card. | ☐ approve ☐ change ☐ cut | |
| 2 | **Viaduct fight staging** | `11-the-viaduct` | The draft stages it on the north bank "beside the piers, east of them". The stage texts say "A car on the bank under the viaduct" and "Bare knuckles, under the viaduct". The scene comment says "no road goes near it", but TASKS S14/S23 say the built `Skelby Viaduct` now has a road deck and the scene is to move onto it. The lines already suit the deck ("sat on the road", "the whole town lit up under him"), the HUD texts do not, and STORY.md section 8 asks for "town lights below, moor dark behind him". The fight is the game's street fight (`fight mallone:big`), with no "he does not finish him" ending of its own yet. | ☐ approve ☐ change ☐ cut | |
| 3 | **Music: The Boot for the chases** | `05-crossing-over`, `11-the-road-back` | *The Boot That Kicks In Your Face* for Mallone's motors (a guess from the title). | ☐ approve ☐ change ☐ cut | |
| 4 | **Music: none for the moor drive** | `07-the-approach` | No cue. TASKS S10 asks the author for "a road tune for the drive". | ☐ approve ☐ change ☐ cut | |
| 5 | **Music: none for the epilogue** | `12-the-papers` | No cue in the file. 12-home has *Only Your Self To Blame* (decided). Also no cue for 09 (the exchange) or 11-the-viaduct (the fight). | ☐ approve ☐ change ☐ cut | |
| 6 | Music: other guesses | 02, 06-the-horse-fair | *Take What Is Yours* for the cob job. *North Wind Saviour* at the horse fair, which also plays at the release (01), so it is used twice. | ☐ approve ☐ change ☐ cut | |
| 7 | **The 1994 Act** | 07-the-approach.h4 | "Then the councils had to find us sites. A duty, they called it. In ninety-four Parliament took the duty away. Now nobody has to find us anywhere." This refers to the Criminal Justice and Public Order Act 1994, which repealed the Caravan Sites Act 1968 duty on councils to provide sites. That is accurate for England and Wales and fits a late-90s setting. Rule 4 asks for sources, so cite it in the history notes. Also check h3 (commons, green lanes, boulders across gateways). | ☐ approve ☐ change ☐ cut | |
| 8 | Mallone himself makes the police tip-off | 11-the-road-back.n1 | STORY.md says only "thanks to a tip-off". The drafter made Mallone the caller ("A Gypsy had broken into his warehouse"). | ☐ approve ☐ change ☐ cut | |
| 9 | Sophi and the frying pan | 08-the-ordeal.b3; 12-home.n3 | Sophi fights her kidnappers. The children "like the bit with the frying pan". | ☐ approve ☐ change ☐ cut | |
| 10 | The key mechanics | 09-the-exchange.x12–x16 | The key is decided. The drafter added the details: lad-one drops it (a clank), Sophi's whisper "That lad's dropped his keys. They're in your coat.", Mallone's "And lock it this time", and the hug with "dadus says kushti bak". | ☐ approve ☐ change ☐ cut | |
| 11 | Mallone knows about the moor road | 08-the-ordeal.c4 | "You've been moving horses up the moor... Did you think nobody watches the moor road?" Does this compromise the secret camp? The ending treats it as safe. | ☐ approve ☐ change ☐ cut | |
| 12 | Sophi moves the horses; the farmer's horsebox | 08.s3, 11-the-road-back.m5–m6, 12-home.d2 | She takes Maureen's mare too ("says she'll bring her back fat"). | ☐ approve ☐ change ☐ cut | |
| 13 | Maureen's farewell | 11-the-road-back.m9 | "...don't you come back here, d'you hear me? Not ever. Go and be happy somewhere." | ☐ approve ☐ change ☐ cut | |
| 14 | Mallone's boxing club line | 11-the-viaduct.v8–v9 | "I boxed at my own club for twelve years, son." / "I know. I've seen your club." | ☐ approve ☐ change ☐ cut | |
| 15 | "Eighteen months" sentence | 01-out.n2 | The length of Ladjo's sentence. | ☐ approve ☐ change ☐ cut | |
| 16 | The phone box location | 08-the-ordeal | The scene and lines say the box "by the post office" (n3, the stage text). TASKS S11 says the scene is to move to the built `The Phone Box, Kiln Garth`. If it moves, n3 and the stage text need rewording. | ☐ approve ☐ change ☐ cut | |
| 17 | Mallone "only a voice" | 08-the-ordeal | He is placed in his warehouse office as a stand-in until `cast <id> voice` exists (S25). | ☐ approve ☐ change ☐ cut | |
| 18 | Lane end and patrin stand-ins | 07, 12-home | The lane end is at the Raven Howe mast, and the patrin are labels over marks (S5, S6, S10). The scenes are to move to `The Moor Lane` / `The Camp, Raven Gill`. | ☐ approve ☐ change ☐ cut | |
| 19 | HUD "entirely in Romanes" at the end | 12-home stage `drive` | Only the objective text is in Romanes so far (S15). | ☐ approve ☐ change ☐ cut | |
| 20 | Word-learning inconsistencies | 08 header, 07, 10, 11-the-viaduct | The header of 08 lists "kek (heard)", but no 08 line has it. chikni is heard but never learned. wooder and praster appear only in HUD text and are never spoken. jal avree is learned on a narrator line (11-the-viaduct.n2) that does not contain it. | ☐ approve ☐ change ☐ cut | |
| 21 | Missing tellings | 04 (end), 06 | 04.t1 sets up "where we come from", but the road-out-of-India story is not written. The Puro's second story (the war, section 9) is in no scene. Both are now drafted: see section 6. | ☐ approve ☐ change ☐ cut | |
| 22 | Open questions still open in the drafts | throughout | Ladjo's name at the end (12-home.n4 leaves it). Names for Mallone's lads. The decent sergeant. The fall of the old world. | ☐ approve ☐ change ☐ cut | |

---

## 6. Abraham's two tellings (DRAFT, added 2026-11-25)

**DRAFT, NOT SIGNED OFF.** These are new: the two histories STORY.md sections 4, 8 and 9 promise
(item 21 of section 5 above). They need **the author's approval and Romani/Traveller review**
(STORY.md rule 6) before anyone records them. None is recorded; until then they play with
subtitles only. Every factual claim is listed with its sources in `docs/TELLINGS_SOURCES.md`,
with the points a reviewer should check marked **Flag**. The family in the second telling is
invented; the history is not.

Videos of both cuts as staged: `harness/out/cutscenes/04-the-old-man.mp4` and
`07-the-approach.mp4` (made by `node harness/cutscenes.mjs <scene>`).

### 6.1 Where they go

| # | Item | Where | Detail | Decision | Notes |
|---|---|---|---|---|---|
| 1 | **The road out of India at the allotment brazier** | `04-the-old-man`, stage `road` (cut `road`), after "I'll tell you where we come from" | STORY.md section 4 puts it "over tea" in beat 4, and section 8 says "Fireside". The kettle on the brazier is the fire. The hour moves on two behind a fade (about half past seven), and the telling ends the scene. About 2½ minutes spoken, 3½ on screen with subtitles only. | ☐ approve ☐ change ☐ cut | |
| 2 | **The war at the camp fire, not the Fair Field** | `07-the-approach`, stage `war` (cut `war`), after the fire talk | STORY.md section 8 says "Fair Field, dusk" (beat 6). The drafter put it at the atching-place on the evening Ladjo finds it, because the fire talk leads straight into it ("every field we ever stopped on...") and the place is why it is told. Old Abraham bridges it: he told Ladjo to go (h7), "He didn't. Not that night." The hour moves to dusk behind a fade. About 2¼ minutes spoken, with a long silence after. | ☐ approve ☐ change ☐ cut | |
| 3 | **Staging** | both cuts | Face, hands (a low shot from in front), the kettle or fire, Ladjo listening, and slow push-ins. No cutaways and no flashback imagery (STORY.md section 8). Ladjo stands at the brazier in 04 and sits on the ground at the fire in 07. | ☐ approve ☐ change ☐ cut | |
| 4 | **His mother's family** | 07 m2–m11 | Abraham's mother was a German Sinti woman who married into an English family before the war. Her mother Rosa, her sisters Lena and Kathi, Kathi's three children, her brother Anton and his wife, and her father (taken in 1938) did not come back. They are invented: a family like many, with no real names used. | ☐ approve ☐ change ☐ cut | |
| 5 | **No name for it** | 07 | Abraham never says *Porajmos* or *Samudaripen*. A Romanichal of his age in the 1990s would most likely say "the war", and the terms are debated among Roma. Should he, or old Abraham the narrator, name it? | ☐ approve ☐ change ☐ cut | |
| 6 | **No numbers but "hundreds of thousands"** | 07 m14 | This follows STORY.md section 9's decision: no percentage, the names instead, and "in some places, nobody did" (m11). | ☐ approve ☐ change ☐ cut | |
| 7 | **New Romanes words** | `story/words.txt` | *yeck, dui, trin, stor, pansh, shoav, efta, oito, inneon* (one to nine), *bok* (luck), *kavvi* (kettle), *dai* (mother). All come from the Lav wordbook and are heard only, never learned. The respellings are guesses. Two need reviewers: *bok* versus the *bak* of *kushti bak*, and *kavvi* versus *kaba* / *kharvi*. | ☐ approve ☐ change ☐ cut | |
| 8 | **Hindi in Abraham's mouth** | 04 o4, o5 | "Ek, do, teen, char, panch, chhe" and "dekh" are said to compare with the Romanes. They are not marked as Romanes. | ☐ approve ☐ change ☐ cut | |

### 6.2 The road out of India (04-the-old-man, cut `road`)

| Take | Speaker | Line | Delivery note | Decision | Notes |
|---|---|---|---|---|---|
| 04-the-old-man.n2 | Narrator (old Abraham) | "I told him the way my *dadus* told me: over a kettle, leaving out the bits nobody can prove." | old Abraham; fond of the memory, and of the kettle | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o1 | Abraham | "Count to six for me. In the old words." | settling in; he has told this before and likes telling it | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o2 | Ladjo | "I can't." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o3 | Abraham | "*yeck*, *dui*, *trin*, *stor*, *pansh*, *shoav*." | slowly, counting them off on his fingers | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o4 | Abraham | "Ask a man from Delhi. Ek, do, teen, char, panch, chhe. Near enough ours." | the Hindi numbers, said plainly: AYK, DOH, TEEN, CHAAR, PAANCH, CHHEH | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o5 | Abraham | "*pani*'s water there an' all. *dik*'s dekh, to look. And a *chor*'s a thief." | dekh = DAYKH | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o6 | Ladjo | "We're from India?" | not sure whether he is being had | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o7 | Abraham | "The north of it. A thousand year ago, give or take. Nobody wrote down why we left." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o8 | Abraham | "But the words tell you the road. Everywhere we stopped, some stuck to us, like burrs on a coat." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o9 | Abraham | "Persia gave us *bok*. Luck. The same as in *kushti bak*." | a nod back to the day they met | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o10 | Abraham | "We were long enough in Armenia to pick up a few words there an' all." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o11 | Abraham | "Then the Greek lands. Byzantium. We could count to six when we got there." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o12 | Abraham | "They taught us seven, eight and nine. *efta*, *oito*, *inneon*." | delighted with it, every time | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o13 | Abraham | "And the *kavvi* on that fire. The kettle. That's Greek an' all." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o14 | Ladjo | "So we're Greek." | dry | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o15 | Abraham | "We're us. We just don't travel light." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o16 | Abraham | "Up through the Balkans into Europe, the best part of seven hundred year ago." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o17 | Abraham | "Out west, our lot said they'd come from Little Egypt. So: Egyptians. Gyptians. Gypsies." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o18 | Abraham | "We were in Scotland by fifteen-oh-five. The king gave us money. Last time anybody in charge was glad to see us." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o19 | Abraham | "In fifteen-thirty King Henry passed a law: Egyptians out of England in sixteen days." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o20 | Abraham | "We didn't go. Where would we go?" |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o21 | Abraham | "In fifteen-fifty-four Queen Mary made it a hanging matter. Stop here, and stay one of us, and they could hang you for it." | plain | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o22 | Abraham | "Up the road at Durham, in fifteen-ninety-two, they hanged five of ours. For being Egyptians. That was the whole charge." | a man stating the weather | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o23 | Ladjo | "For being us." | quiet | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o24 | Abraham | "Aye." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o25 | Abraham | "So the old people kept their heads down, and kept the words. Hid them in the English, where nobody'd think to look." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o26 | Abraham | "That's what you've got. *pani*, *yog*, *gry*. Angloromani, the professors call it. To us it's just how we *rokker*." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o27 | Abraham | "They passed laws to hang it out of us. And here's you, after more of it." | pleased with him; this is the point of the whole lesson | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o28 | Ladjo | "Is that the *kavvi* boiling?" |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.o29 | Abraham | "It is. You pour. I've done all the work." |  | ☐ approve ☐ change ☐ cut | |
| 04-the-old-man.n3 | Narrator (old Abraham) | "The hanging laws stayed in the books till seventeen-eighty-three. I looked it up, after. The words are still going." | a small, satisfied full stop | ☐ approve ☐ change ☐ cut | |

### 6.3 The war, through his mother's family (07-the-approach, cut `war`)

| Take | Speaker | Line | Delivery note | Decision | Notes |
|---|---|---|---|---|---|
| 07-the-approach.n4 | Narrator (old Abraham) | "I told him to go and fetch the rest of them. He didn't. Not that night." | old Abraham; fond | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.n5 | Narrator (old Abraham) | "He sat on by the fire till the light went, and I told him about my mother's people." | and now he is careful | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m1 | Ladjo | "You said every field. Somebody always wanted you off it." | he has been turning it over all afternoon | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m2 | Abraham | "My *dai* wasn't from here. My mother. Her people were Sinti, from Germany. Horse people, same as us." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m3 | Abraham | "She came over to marry my *dadus*. Her sisters wrote every Christmas. She'd read us the bits about the horses." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m4 | Abraham | "In the thirties men came round their camps with notebooks. Writing down who was whose. Measuring their heads." | plain | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m5 | Abraham | "In thirty-eight they took her father away for being work-shy. He'd never been idle a day in his life." | the old dry humour, with nothing behind it | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m6 | Abraham | "Then the war came, and the letters stopped." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m7 | Abraham | "After, she went looking. The Red Cross. Lists. It took her years." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m8 | Abraham | "In forty-three they'd put them on trains to Auschwitz. There was a part of the camp just for us. Families kept together." | the weather; no more in the voice than that | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m9 | Abraham | "Her mother, Rosa. Her sisters, Lena and Kathi. Kathi's three little ones. Her brother Anton, and his wife." | each name its own weight; slow | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m10 | Abraham | "One night in the August of forty-four, they killed everybody left in that part of the camp." | plain | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m11 | Abraham | "Her father never came out of the first camp. None of them came back. In some places, nobody did." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m12 | Abraham | "And it wasn't only Germany. Them that were on their side did it an' all. Out east they didn't bother with trains." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m13 | Ladjo | "How many?" | barely | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m14 | Abraham | "Nobody knows right. Hundreds of thousands. I don't do numbers. I give you their names, because she gave them me." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m15 | Abraham | "After, the Germans paid something to them that came out of the camps. Not to us. Not for years." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m16 | Abraham | "Their judges said we'd been locked up as criminals, not for what we were." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m17 | Abraham | "They didn't call it what it was till nineteen-eighty-two. My mother didn't live to hear it." |  | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.m18 | Abraham | "You asked why we keep this place quiet. Somebody's always got a notebook." | and that is all he will say | ☐ approve ☐ change ☐ cut | |
| 07-the-approach.n6 | Narrator (old Abraham) | "He didn't say anything after. That was right. There's nothing to say to it. You sit with it, and you put the *kavvi* on." | old Abraham, years on; quiet | ☐ approve ☐ change ☐ cut | |
