//! The harness's `act` command (harness/README.md): the face, gestures and hands of any figure
//! set by hand, for close-ups without a story scene. What the names and numbers mean is
//! `gesture.rs`'s and `face.rs`'s; here is who has been made to act and how it is put on them.
use crate::footing::{self, Asker, Hint};
use crate::gesture::{seat, Perform, GESTURES, HANDS, POSES};
use crate::sim::Known;

/// Somebody the harness is making act (`act ...`, harness/README.md): the face, gestures and
/// hands of any figure, for close-ups without a story scene.
#[derive(Clone, Debug, Default)]
pub(crate) struct Puppet {
    /// Whom: 0 the player, otherwise a `Human::id`.
    pub(crate) id: u32,
    pub(crate) perf: Perform,
    /// What they look at: `player`, `cam`, `ped` (the newest of the others), `left`, `right`,
    /// `up`, `down`, `ahead`; empty for whatever the game does.
    pub(crate) look: String,
    /// A line being spoken (text, seconds into it, seconds it takes), or a held mouth opening.
    pub(crate) say: Option<(String, f32, f32)>,
    pub(crate) open: Option<f32>,
    /// A mouth shape held (`viseme <name>`).
    pub(crate) viseme: Option<crate::face::Viseme>,
    /// A camera on them: its bearing from them (radians), metres off, and the height above
    /// their feet it looks at and from.
    pub(crate) cam: Option<(f32, f32, f32)>,
    /// What the camera looks at, from their feet in their own frame (x their left, z ahead).
    pub(crate) cam_at: (f32, f32, f32),
}

/// Everybody the harness has made act.
#[derive(Clone, Debug, Default)]
pub struct Puppets {
    pub(crate) list: Vec<Puppet>,
}

fn index<const N: usize>(names: &[&str; N], w: &str) -> Option<u8> {
    names.iter().position(|n| *n == w).map(|i| i as u8)
}

impl Puppets {
    /// `act <who> <what> ...`: `who` is `player`, `ped` (the townsperson nearest the player),
    /// `all` (every puppet so far) or `off` (let everybody go). `what`: `face <expression>`,
    /// `gesture <g>` (played again from its start), `hand <pose> [left|right]`, `pose <pose>`,
    /// `look <player|cam|ped|left|right|up|down|ahead|off>`, `say "<text>" [secs]`,
    /// `open <0..1>` (the mouth held open), `viseme <rest|mbp|ee|ah|oo|fv|l|off>` (a mouth shape
    /// held, `face::Viseme`), `shut` (stop talking), `eyes shut|open`, `cam <deg> <dist> [height]`
    /// (a camera on them, 0 in front, 90 their left; `cam off`).
    pub fn command(&mut self, sim: &mut crate::sim::Sim, line: &str) {
        let words: Vec<String> = {
            // words, and "a quoted string" as one
            let mut out = vec![];
            let mut cur = String::new();
            let mut quoted = false;
            for ch in line.chars() {
                match ch {
                    '"' => {
                        if quoted {
                            out.push(std::mem::take(&mut cur));
                        }
                        quoted = !quoted;
                    }
                    c if c.is_whitespace() && !quoted => {
                        if !cur.is_empty() {
                            out.push(std::mem::take(&mut cur));
                        }
                    }
                    c => cur.push(c),
                }
            }
            if !cur.is_empty() {
                out.push(cur);
            }
            out
        };
        let w = |i: usize| words.get(i).map_or("", |s| s.as_str());
        let ids: Vec<u32> = match w(1) {
            "off" => {
                for p in self.list.drain(..) {
                    if p.id == 0 {
                        sim.rig().him.perf = Perform::default();
                    } else if let Some(h) = sim.rig().people.iter_mut().find(|h| h.id == p.id) {
                        h.actor = false;
                        h.pose = 0;
                        sim.acting.set_perf(p.id, Perform::default());
                    }
                }
                return;
            }
            "player" => vec![0],
            "all" => self.list.iter().map(|p| p.id).collect(),
            "ped" => {
                let (x, z) = (sim.him().x, sim.him().z);
                sim.people().iter().filter(|h| !h.dead).min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z))).map(|h| h.id).into_iter().collect()
            }
            _ => vec![],
        };
        for id in ids {
            if !self.list.iter().any(|p| p.id == id) {
                self.list.push(Puppet { id, ..Default::default() });
            }
            let p = self.list.iter_mut().find(|p| p.id == id).unwrap();
            match w(2) {
                "face" => p.perf.face = index(&crate::face::EXPRESSIONS, w(3)).unwrap_or(0),
                "gesture" => {
                    p.perf.gesture = index(&GESTURES, w(3)).unwrap_or(0);
                    p.perf.gesture_t = 0.0;
                }
                "hand" => {
                    let pose = index(&HANDS, w(3)).unwrap_or(0);
                    for k in 0..2 {
                        if w(4).is_empty() || (w(4) == "left") == (k == 0) {
                            p.perf.hands[k] = pose;
                        }
                    }
                }
                "pose" => p.perf.pose = index(&POSES, w(3)).unwrap_or(0),
                "look" => p.look = if w(3) == "off" { String::new() } else { w(3).to_string() },
                "say" => {
                    let secs = w(4).parse().unwrap_or_else(|_| crate::face::line_secs(w(3)));
                    p.say = Some((w(3).to_string(), 0.0, secs));
                    p.open = None;
                    p.viseme = None;
                }
                "open" => p.open = w(3).parse().ok(),
                "viseme" => p.viseme = crate::face::Viseme::from_name(w(3)),
                "eyes" => p.perf.shut = w(3) == "shut",
                "cam" => {
                    // (the bearing is fixed now, from the way they face: it does not swing round
                    // after them if they turn)
                    let facing = if id == 0 { sim.him().heading } else { sim.people().iter().find(|h| h.id == id).map_or(0.0, |h| h.heading) };
                    p.cam = (w(3) != "off").then(|| (facing + w(3).parse::<f32>().unwrap_or(0.0).to_radians(), w(4).parse().unwrap_or(0.8), w(5).parse().unwrap_or(1.62)));
                    // `cam <deg> <dist> <height> <x> <z>`: looking at a point beside them (a hand)
                    let (s, c) = facing.sin_cos();
                    let (ox, oz): (f32, f32) = (w(6).parse().unwrap_or(0.0), w(7).parse().unwrap_or(0.0));
                    p.cam_at = (ox * c + oz * s, 0.0, -ox * s + oz * c);
                }
                "shut" => {
                    p.say = None;
                    p.open = None;
                    p.viseme = None;
                }
                _ => {}
            }
            if let Some(h) = sim.rig().people.iter_mut().find(|h| h.id == id) {
                // the game leaves them where they are
                h.actor = true;
                h.speed = 0.0;
                h.pose = p.perf.pose;
                h.gesture = p.perf.gesture;
            }
        }
    }

    /// Every frame: the clocks, the mouths, where they look.
    pub fn update(&mut self, sim: &mut crate::sim::Sim, dt: f32) {
        let newest = self.list.iter().rev().find(|p| p.id != 0).map(|p| p.id);
        let eyes = |sim: &crate::sim::Sim, id: u32| -> Option<[f32; 3]> {
            if id == 0 {
                return Some([sim.him().x, sim.him().y + 1.66, sim.him().z]);
            }
            let h = sim.people().iter().find(|h| h.id == id)?;
            let up = seat(h.pose).map_or(1.62, |s| s.0 + 0.74);
            Some([h.x, h.y.max(footing::at(h.x, h.z, Asker::Feet, Hint::at(h.y)).y) + up, h.z])
        };
        // the camera first, so that a look at it finds it where it will be drawn from
        for p in &self.list {
            if let Some((a, dist, up)) = p.cam {
                let (x, y, z) = if p.id == 0 { (sim.him().x, sim.him().y, sim.him().z) } else { sim.people().iter().find(|h| h.id == p.id).map_or((0.0, 0.0, 0.0), |h| (h.x, h.y.max(footing::at(h.x, h.z, Asker::Feet, Hint::at(h.y)).y), h.z)) };
                let (x, z) = (x + p.cam_at.0, z + p.cam_at.2);
                sim.cam.target = crate::math::v3(x, y + up, z);
                sim.cam.pos = crate::math::v3(x + a.sin() * dist, y + up, z + a.cos() * dist);
            }
        }
        let mut out = vec![];
        for p in &mut self.list {
            p.perf.gesture_t += dt;
            let (talk, wide) = match (&mut p.say, p.open) {
                (_, Some(o)) => (o, 0.0),
                (Some((text, t, dur)), _) => {
                    *t += dt;
                    crate::face::rhythm(text, *t, *dur)
                }
                _ => (0.0, 0.0),
            };
            p.perf.talk = talk;
            p.perf.wide = wide;
            p.perf.mouth = p.viseme.map_or_else(Default::default, |v| v.shape());
            let Some(me) = eyes(sim, p.id) else { continue };
            let heading = if p.id == 0 { sim.him().heading } else { sim.people().iter().find(|h| h.id == p.id).map_or(0.0, |h| h.heading) };
            let ahead = |yaw: f32, pitch: f32| Some([me[0] + (heading + yaw).sin() * 3.0, me[1] + pitch * 3.0, me[2] + (heading + yaw).cos() * 3.0]);
            p.perf.look = match p.look.as_str() {
                "player" => eyes(sim, 0),
                "ped" => newest.filter(|n| *n != p.id).and_then(|n| eyes(sim, n)),
                "cam" => Some([sim.cam.pos.x, sim.cam.pos.y, sim.cam.pos.z]),
                "left" => ahead(0.9, 0.0),
                "right" => ahead(-0.9, 0.0),
                "up" => ahead(0.0, 0.5),
                "down" => ahead(0.0, -0.6),
                "ahead" => ahead(0.0, 0.0),
                _ => None,
            };
            out.push((p.id, p.perf));
        }
        for (id, perf) in out {
            if id == 0 {
                sim.rig().him.perf = perf;
            } else if let Some(h) = sim.rig().people.iter_mut().find(|h| h.id == id) {
                h.speed = 0.0;
                sim.acting.set_perf(id, perf);
            }
        }
    }
}
