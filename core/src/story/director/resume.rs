//! A reload resumes the scene at the stage it was on (first-ten.md FT3), not at its beginning.
//!
//! As each stage begins, if a reload could begin the scene again there (`cold`), the stage and
//! where he stood (its retry point) are kept with the story's state and saved (`sn=`,
//! `State::save`). On load the scene is set up as the dev menu's jump to a stage that keeps the
//! story's state does it (`jump.rs`: the scene started, the stages before played out at once for
//! their people, props and vehicles, the story's state as it was saved), and he is put back
//! where the stage began. The stage's own `start` effects run again as it is entered; those of
//! the stages before it are in the save already. The hour is the save's, not the scene's.
//!
//! A stage that cannot be begun cold (a cut scene, a ride, a chase, a fight, a wait, a bale to
//! be carried somewhere) is never kept: a reload during it begins the last one before it that
//! can, or, with none, the scene from its beginning, as before. A save from before this has no
//! `sn=`: its scene begins from the beginning too.
use super::*;

/// Whether a reload can begin the scene again at this stage: he is on foot and his own man at
/// the start of it, and nothing the stages before left in his hands or under him is needed.
pub(super) fn cold(st: &StageDef) -> bool {
    matches!(st.verb, Verb::Go { .. } | Verb::Fetch { .. } | Verb::Talk { .. } | Verb::Say { .. } | Verb::Narrate { .. } | Verb::Job { .. } | Verb::Work { .. })
}

impl Director {
    /// A stage has begun (`step`, as its retry point is set): kept as the place to resume, if
    /// it can be begun cold. The save is written soon after either way.
    pub(super) fn note_stage(&mut self, sim: &mut Cued, k: usize) {
        let Some(run) = self.run.as_ref() else { return };
        let sc = &story().scenes[run.sc];
        if let (Some(st), Some(at)) = (sc.stages.get(k), run.retry) {
            if k > 0 && cold(st) {
                self.st.at = Some((k, at));
            }
        }
        sim.cue(Cue::StoryMoved);
    }

    /// The scene a save was in, begun again (`App::new`): at the stage it kept (`State::at`)
    /// with him where it began, or from its beginning when it kept none.
    pub fn resume(&mut self, sim: &mut Cued, id: &str) -> bool {
        let Some(sc) = story().scene(id) else { return self.start(sim, id, true) };
        let at = self.st.at.filter(|(k, _)| sc.stages.get(*k).is_some_and(cold));
        let Some((k, (x, z, h))) = at else { return self.start(sim, id, true) };
        let stage = sc.stages[k].id.clone();
        if !self.jump(sim, id, Some(&stage), true) {
            return self.start(sim, id, true);
        }
        // (the save's hour stands: not the scene's, nor what its cut scenes moved it on by)
        self.out.retain(|o| !matches!(o, Out::Hour(_) | Out::Clock(_)));
        self.clock = 0.0;
        if sim.him().car.is_none() {
            teleport(sim, x, z, h);
            sim.cue(Cue::Ground(x, z));
        }
        self.st.at = Some((k, (x, z, h)));
        self.face_ahead(sim, k);
        true
    }
}
