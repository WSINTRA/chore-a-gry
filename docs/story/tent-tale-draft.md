# DRAFT for the author: "The Woman and the Devil", told by old Abraham in the tent

An easter egg, only after the story is finished: old Abraham (`abraham-old`, the narrator's
voice) in the tent at the fire, telling one of the old tales to whoever sits down for it.

This is an original retelling of a traditional tale type (a Romani woman who outwits the devil).
It uses none of the words, scenes or translation of the Kecskemétfilm *Cigánymesék* episode,
which stays its own; only the old shape of the story is shared, as tellers always have.

Checked against `docs/STORY.md`:
- Rule 1: she is specific, funny and proud, and it is a story told by a fire, never plot
  machinery: nothing in the game turns on it, no fortune-telling.
- Rule 5: Romanes only from `story/words.txt` (marked {like this}). The devil is the {beng},
  and once a right {muller} (a deathly evil), both the author's words, confirmed 2026-12-12
  ("He was a proper beng that one, a right muller") and added to the list.
- No slurs, nobody's people the butt of it. The joke is on the devil.

Length: about 2 minutes 30 spoken. 16 takes.

---

**tent-tale.01** · *settling, the fire low, in no hurry*
> Sit down, then. No, not there, that's the dog's. There.

**tent-tale.02** · *the start of a story he's told a hundred times*
> There was a woman once, a horse-dealer's wife, and she was the better dealer of the two. Everybody knew it but him.

**tent-tale.03**
> One night a stranger comes up the lane to their {yog}. Good coat, good boots, no mud on either. That's how she knew. A proper {beng}, that one. A right {muller}.

**tent-tale.04** · *the {beng}'s voice put on, smooth, pleased with himself*
> "I've come for the best {gry} you've got," he says, "and I'll pay in gold."

**tent-tale.05** · *her voice: flat, not impressed*
> And she says, "Everybody pays in gold. What else have you got?"

**tent-tale.06** · *aside, to the listener*
> Now, the {beng}'s not used to being haggled with. But he's not used to losing, either, so he sits down.

**tent-tale.07**
> She says, "Three jobs. Do them before the fire's out and the horse is yours. Miss one, and you walk home."

**tent-tale.08** · *quicker, enjoying the list*
> First she has him fetch {pani} from the beck in a sieve. He does it. He's the {beng}; he freezes it on the way.

**tent-tale.09**
> Then she has him shoe the mare without the mare minding. He does that an' all. The mare liked him, which tells you something about mares.

**tent-tale.10** · *slower; this is the one*
> Then she pulls one hair from her head. Black, and curled tight as a spring. And she says, "Make that straight."

**tent-tale.11**
> So he pulls it. Straight as a rule. He lets go, and it curls up again.

**tent-tale.12**
> He wets it. Curls. He irons it on a hot horseshoe. Curls. He sits up all night with it, cursing, and the fire burns down to nothing.

**tent-tale.13** · *a beat; then plainly*
> And in the morning she's up, and the kettle's on, and the horse is still hers.

**tent-tale.14** · *the moral, said as if it's obvious*
> They say he's still at it somewhere. Still pulling that one hair. Never sell to a man in clean boots, {chavo}. And never bet against a woman who knows what she's worth.

**tent-tale.15** · *if the listener stays: a dry tag*
> My mother told me that one. She said it was about the {beng}. My father always said it was about her.

**tent-tale.16** · *getting up, done*
> Right. That's your lot. Put another stick on.

---

Romanes used (all already in `story/words.txt`): {yog} fire, {gry} horse, {pani} water,
{chavo} lad. Respellings for the script come from the word list as usual.

Once you're happy with the words, I make it a scene in `story/scenes/` and the pipeline writes
its voice script to `voice/scripts/`. Building the easter egg (the tent and the prompt, shown only
after `12-the-papers` is done) is a separate small job; I'd check `story/rules.txt` for how a
scene is gated on the story's end before starting.
