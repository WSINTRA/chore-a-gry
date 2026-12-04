//! The man by Hartwell's Yard. An old man in a grey flat cap and a green tweed sweater
//! (`CastId::Yardman`, assets/people.py `yardman`) stands on the pavement by the scrapyard's
//! fence, looking at the road. When Ladjo walks up to him he turns to him and says one thing,
//! the author's line (`story/scenes/eggs.txt`, said in passing as the boards' regulars' are:
//! `Cue::Bark`, played by the story's director), and says it again only when Ladjo has been
//! away and come back. He means it: he is stood and posed as anybody is, and nothing here makes
//! light of him. (His likeness to Abraham is deliberate and unexplained: leave it so.)
use crate::feature::StoryView;
use crate::look::{CastId, Look};
use crate::sim::{Cue, HKind, Human, Known, Mine, Sim};

/// His name in `story/cast.txt`, and his line's key in the `barks` scene `eggs`.
pub(crate) const WHO: &str = "yardman";
pub(crate) const LINE: &str = "salvador";
/// Where he stands from the spot in front of the yard (`roads::named::Spot::front`): metres to
/// the right, and towards the yard.
const AT: (f32, f32) = (7.0, 0.6);
/// He is put there when the player is within the first, and taken away beyond the second.
const NEAR: (f32, f32) = (150.0, 210.0);
/// He turns to the player within this, and speaks within the next; he will speak again once the
/// player has been this far off.
const TURN: f32 = 9.0;
const SPEAK: f32 = 3.4;
const AGAIN: f32 = 22.0;

/// Where he stands and the way he looks (out at the road): x, z, heading.
pub(crate) fn spot() -> Option<(f32, f32, f32)> {
    let s = crate::roads::named::find("Hartwell's Yard")?;
    let (x, z) = s.front(AT.0, AT.1);
    Some((x, z, s.heading() + std::f32::consts::PI))
}

#[derive(Default)]
pub(crate) struct YardMan {
    /// Him, among the simulation's people.
    who: Option<Mine<Human>>,
    /// He has said it this visit; and, asked for, it has not been heard to start yet.
    spoken: bool,
    asking: f32,
    /// How many times he has said it.
    pub(crate) said: u32,
}

impl YardMan {
    pub(crate) fn tick(&mut self, sim: &mut Sim, story: &dyn StoryView) {
        let Some((x, z, h)) = spot() else { return };
        let (px, pz) = (sim.him().x, sim.him().z);
        let d = (x - px).hypot(z - pz);
        let there = self.who.is_some_and(|who| sim.people().iter().any(|m| m.id == who.id() && !m.remove));
        if !there {
            self.who = None;
            if d < NEAR.0 && sim.world().cells.contains_key(&crate::grid::cell_of(x, z)) {
                let who = sim.bring_person(HKind::Ped, x, z);
                if let Some(m) = sim.mine(who) {
                    m.look = Look::Cast(CastId::Yardman);
                    m.heading = h;
                    m.actor = true;
                }
                self.who = Some(who);
            }
            return;
        }
        let Some(m) = self.who.and_then(|who| sim.mine(who)) else { return };
        if d > NEAR.1 {
            m.remove = true;
            self.who = None;
            return;
        }
        if m.dead || m.rag.is_some() {
            return;
        }
        // he turns to whoever comes up to him, and back to the road after
        let want = if d < TURN { (px - m.x).atan2(pz - m.z) } else { h };
        m.heading = crate::math::lerp_angle(m.heading, want, 0.06);
        if d > AGAIN {
            self.spoken = false;
        }
        let on_foot = sim.him().car.is_none() && !sim.him().dead && !sim.asked.shield;
        if d < SPEAK && on_foot && !self.spoken {
            // asked for until it is heard to begin (the director says nothing over a scene's
            // own line)
            if story.snapshot().contains(&format!("\"story_bark\":\"{LINE}\"")) {
                self.spoken = true;
                self.said += 1;
            } else {
                self.asking -= 1.0;
                if self.asking <= 0.0 {
                    self.asking = 45.0;
                    sim.cued().cue(Cue::Bark(WHO, LINE));
                }
            }
        } else {
            self.asking = 0.0;
            // (not said later, when he has gone)
            sim.cued().cue(Cue::BarkBack(WHO, LINE));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::Director;

    /// The author's line, word for word, is the one he says (his spelling of "Dhali" kept).
    #[test]
    fn he_says_the_authors_line_word_for_word() {
        let s = crate::story::data::story();
        let sc = s.scenes.iter().find(|sc| sc.barks && sc.dialogue(WHO).is_some()).expect("his barks scene");
        let l = sc.line_by_key(LINE).expect("his line");
        assert_eq!(l.text, "knew Salvador did the Salvia and Dhali did the Marley, you get me, now we get melting clocks and a corrupt landed gentry");
        assert_eq!(l.speaker, WHO);
        let c = s.cast.iter().find(|c| c.id == WHO).expect("in the cast");
        assert_eq!(c.look, crate::story::data::Look::Wears(Look::Cast(CastId::Yardman)));
    }

    /// He stands by the yard, off the road and out of every wall; walked up to he turns and
    /// asks for his line once, and again only after the player has been away.
    #[test]
    fn he_stands_by_the_yard_and_speaks_when_walked_up_to() {
        let (x, z, h) = spot().expect("Hartwell's Yard");
        let yard = crate::roads::net().layout.place("Hartwell").unwrap();
        assert!((x - yard.x).hypot(z - yard.z) < 70.0);
        let mut s = Sim::new(5);
        let mut y = YardMan::default();
        let mut d = Director::new("");
        s.stand(x + h.sin() * 30.0, z + h.cos() * 30.0, 0.0);
        y.tick(&mut s, &d);
        let id = y.who.expect("he is there").id();
        let m = s.people().iter().find(|m| m.id == id).unwrap();
        assert!(m.actor && m.look == Look::Cast(CastId::Yardman));
        assert!(!s.world().inside_solid(x, z, 0.2), "he stands in a wall");
        let road = crate::roads::net().nearest(x, z, 40.0).expect("a road by the yard");
        assert!(road.d > crate::roads::net().edges[road.edge as usize].class.corridor() - 3.5, "he stands in the road ({:.1} m from its middle)", road.d);
        y.tick(&mut s, &d);
        assert!(s.bark_ask.is_none(), "not from across the road");
        // walked up to: he turns, and asks to say it
        s.stand(x + h.sin() * 2.0, z + h.cos() * 2.0, 0.0);
        s.cued().cue(Cue::Barks);
        y.tick(&mut s, &d);
        assert_eq!(s.bark_ask, Some((WHO, LINE)));
        // the director says it: heard, counted once
        d.update(&mut s.cued(), 1.0 / 60.0);
        assert!(crate::feature::StoryView::snapshot(&d).contains("\"story_bark\":\"salvador\""), "the line plays");
        for _ in 0..200 {
            y.tick(&mut s, &d);
        }
        assert_eq!(y.said, 1);
        assert!(s.bark_ask.is_none(), "not said over and over");
        // away and back: again
        s.stand(x + h.sin() * 40.0, z + h.cos() * 40.0, 0.0);
        for _ in 0..600 {
            d.update(&mut s.cued(), 1.0 / 60.0);
            y.tick(&mut s, &d);
        }
        s.stand(x + h.sin() * 2.0, z + h.cos() * 2.0, 0.0);
        y.tick(&mut s, &d);
        assert_eq!(s.bark_ask, Some((WHO, LINE)));
    }
}
