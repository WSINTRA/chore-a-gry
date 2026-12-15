//! Switches to compare in play: each change to how something moves, or to how the camera frames
//! it, that is not a pose blend (those are `render::blend::on`, `?blend=0`) can be turned off
//! by its name, and then moves as it did before the change. On unless turned off.
//!
//! The command `rule <name> 0|1` (harness/docs/blend.md), the page's `?<name>=0`, the dev
//! menu's switches; the snapshot's `rules_off` lists the ones off. A new one is a line in `Rule`
//! and `NAMES`, read where the change is made (`compare::on(Rule::...)`), and a switch in
//! `executor-wasm/dev.js` and `main.js`.
use std::cell::Cell;

/// What can be turned off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    /// A hoof that is down stays where it came down (`beasts/hooves.rs`).
    Plant,
    /// A sharp turn on foot is made at a body's pace, the head and shoulders ahead of the hips
    /// (`sim/moves.rs`, `turn_to`; `render/people.rs`).
    Turn,
    /// The follow camera frames him by rule: a lead the way he goes, down and in for a crouch,
    /// a hop not followed, closer behind a motor that stands (`sim/camera.rs`).
    Camera,
    /// The player's cob canters faster and for longer, and gets his wind back sooner
    /// (`sim/cars.rs`, `WIND`); the HUD's breath bar is the horse's while he drives one.
    Wind,
    /// A press he cannot act on yet is kept a few frames and done when he is free
    /// (`boxing/buffer.rs`); off, only a punch asked for while the last hand is coming back
    /// follows on.
    Buffer,
    /// A punch's hand goes to the man it is thrown at, and stops on him (`boxing/aim.rs`);
    /// off, to its fixed place in front of the thrower.
    Aim,
    /// An opponent takes a punch in a moment after it starts, as long as a man needs, before
    /// he slips it or gets his hands up, starts none from out of the camera's view or on the
    /// heels of another man's (`boxing/mind.rs`); off, the dice at his next think.
    React,
    /// An opponent's heavy punch is wound up long enough to be answered by sight (by his
    /// style: 20 to 26 frames), a man slipped is open longer, and the wind-up, a miss and a
    /// foot stepped back from a blow are heard (`boxing/tells.rs`); off, the book's times and
    /// no such sounds.
    Tells,
    /// The picture is held on a blow as long as it was hard (a clean one 2 to 7 frames by the
    /// daze it did, a knockdown 8, one on a guard 1, a guard broken 2), a pad rumbles as long,
    /// and the fight camera shakes by a number of its own (`boxing/weight.rs`); off, 2 / 3 / 4
    /// frames, none on a guard, and the follow camera's shake.
    Weight,
    /// In a fair fight with one man the fight camera stands side-on to the two of them, near
    /// and lower, so that the gap between them shows across the picture, keeping to its side
    /// as they circle and turning no faster than a quarter turn a second (`boxing/ring.rs`);
    /// off, over his right shoulder as in the street.
    Ringcam,
    /// A man's wind comes back no higher than a top that body shots taken, his own punches
    /// that miss, are slipped or blocked, and knockdowns wear down (to 0.45 at the least; whole
    /// when the fight is over), and a man rocked past a half punches softer; in a fair fight
    /// the other man's wind is left to his body, not a bar (`boxing/wear.rs`); off, his wind
    /// comes back in full whatever the fight has been.
    Wear,
    /// The ring's edge holds both men in a fair fight by how they may move (the part of a
    /// man's way that goes out is taken off near the onlookers' line), and the other man cuts
    /// the ring off and circles out from the edge (`boxing/ring.rs`, `boxing/mind.rs`); off,
    /// the other man's place is clamped, the player is not held, and his drift is the dice's.
    Ring,
    /// A punch thrown from further off than its best distance has the man who throws it step
    /// in behind it (no more than 0.45 m; his feet glide until task F11), and it counts only a
    /// little past that distance (`boxing/footwork.rs`); off, the player's fixed push behind
    /// every punch, none for opponents, and the book's reach.
    Lunge,
    /// A punch that counts is worth what the distance and the angle it met the man at make it,
    /// and under 0.7 of a clean one it glances: less daze, a flinch, no pause
    /// (`boxing/contact.rs` `quality`); off, every punch that counts is clean.
    Glance,
    /// A fighter's head, turned by his look and a blow's snap together, goes no further off
    /// his chest than 75° (`render/people.rs` `pose_head`; task AN18); off, as far as they sum.
    Neck,
    /// The player's wind is kept full while a fight is on, so he never tires in one; his top is
    /// kept whole (`boxing/bottle.rs`); off, his punches, slips and guard cost him wind as an
    /// opponent's do.
    Bottle,
    /// The page shows how hurt each man is (his daze, what puts him down) under his name, and
    /// leaves the other man's wind to his body, in story fights and fair fights alike
    /// (`fight.rs` `fight_json`, the panel's `hurt`; `main.js` `drawFight`); off, the bars of
    /// wind as before.
    Hurt,
    /// A man out of wind (from a half of it down, the most at the tired line) takes more daze
    /// from the player's punch, and an opponent's head does not clear while he is blown; a
    /// glancing blow puts off the clearing of a man's head as a clean one does
    /// (`boxing/winded.rs`); off, the same daze winded or not, a head that clears whatever the
    /// wind, and a glancing blow leaves the clock alone.
    Winded,
    /// The walk to a vehicle's door goes round it (and round anything beside it) to the nearer
    /// door, and getting out he is put clear of it and of what stands beside it (`sim/doors.rs`);
    /// off, the right-hand side by the nearer end, whatever is there.
    Doors,
    /// A horse's hind end (or fore) is let down to a hoof planted on ground that falls away from
    /// it (the top of a horsebox's ramp), or lifted to one on ground that rises, so the hoof
    /// stands on it (`beasts/hooves.rs`); off, the leg reaches no further than its pivot gives
    /// and the hoof can stand off the ramp, or in it.
    Haunch,
    /// The player's cob goes as he is kept: fitter, his canter lasts up to a quarter longer and
    /// his wind comes back up to a fifth quicker, left dull as much less, and trusting him he
    /// bolts for as little as half as long; in the middle of the scale, as before
    /// (`cob/feel.rs`, `sim::TrapFeel`); off, the trap as before however he is kept.
    Keep,
    /// His own cob on the tether looks as he is kept: his neck carried higher and his ears
    /// forward the better kept and the more he trusts him, lower when dull, and the first time in
    /// a day he walks up the cob nickers to him (`cob::carriage`, `beasts.rs` `animate_horse`);
    /// off, as every other horse.
    Kept,
    /// In a trotting match his cob trots: Shift lengthens the trot (up to 30 km/h) instead of
    /// cantering, and held past his wind it shortens and breaks into a canter until he is pulled
    /// back with Space (`trotting/gait.rs`); off, the trap as out of a match.
    Trot,
    /// When a cut scene or a jump hands the picture back and the scene's next stage is a
    /// place to reach on foot, the follow camera looks along the way to it, so that W walks
    /// him towards it (`story/director/camera.rs` `face_ahead`; first-ten.md FT6); off, it
    /// is framed where it was left.
    Facegoal,
    /// Knocked down in free play, he comes to where he fell, on the pavement beside it if it
    /// was in a street (`sim/hazards.rs` `respawn`; first-ten.md FT7); off, on a pavement
    /// about 90 m north of it, as before.
    Cometo,
    /// On a scene's long walk (a `go` stage on foot over 600 m off: 01's walk home), after 30 s
    /// Space held stood still for 1.5 s dips to black and puts him at its end (`onhome.rs`;
    /// first-ten.md FT5); off, never offered.
    Onhome,
    /// Trotting matches are offered in free play: a man waits at a course's start on the lanes
    /// (or says on the Fair Field or The Green that he will), and the traffic keeps clear of a
    /// match (`trotting/game.rs`, `sim::Sim::clear_of_match`); off, nobody offers one (the
    /// harness's `trot match` still makes one).
    Match,
    /// His cob will not cross a cattle grid: driven at one, it pulls up short and stops at its
    /// kerb, and the gate beside it is the way through (`cattle_grid.rs`); off, it goes over the
    /// bars as any wheel does.
    Grid,
    /// The things at his cob's tether are done with their own tools from a stand by the cob he
    /// walks to first: a bucket carried up and set down by its head, the tether pin pulled, a step
    /// on and knocked in with a mallet, the body brush along the neck, shoulder and back, a
    /// forefoot taken up and picked out (`gesture/tend.rs`, `render/tack.rs`, `cob.rs`); off, the
    /// stand-in gestures where he stood, as before.
    Tend,
    /// His own cob answers him: the head turned to him as he comes up, a hind leg rested and a
    /// swish of the tail now and then while he is by, the forefoot given to his hand and the
    /// muzzle down in the bucket he leaves (`beasts/tended.rs`); off, as every other horse.
    Tended,
    /// A trap's driver sits by his pace and his effort: upright and loose at a walk, forward with
    /// his hands out and the reins short at a trot, rein work and a rock in time with the stride
    /// and a call to the cob when he asks for more, back with his hands drawn in when he pulls up,
    /// a jolt as the cob breaks into a canter (`render/drive.rs`); off, sat the same at any pace.
    Drive,
    /// Now and then a passer-by where the old folk get about is an old lad riding his mobility
    /// scooter along the pavement (`sim/scooter.rs` `rider_look`, `RIDERS`); off, nobody new
    /// rides one (those already out keep theirs, and a parked one or `spawn scooter` is still
    /// there to take).
    Scooters,
    /// A scooter's rider sits to what it does: leans into a turn, braced back pulling away and
    /// pitched forward by the brake, jogged by the pavement, his head into the turn or now and
    /// then looking about, his hands going round with the tiller (`render/scooters.rs`, `Life`);
    /// off, sat still on it whatever it does.
    Scootlife,
    /// The police are armed by the heat (`truncheons.rs`, `sim/police.rs`): from one star to
    /// four the officers on foot carry wooden truncheons, drawn as they close in and swung
    /// through the fight's blows, and nobody shoots (not the cars, not the chopper); a man down
    /// by an officer is nicked; at five the armed response team comes, in its own kit with
    /// pistols and carbines, and only they fire; from three stars in a car chase an officer
    /// throws a stinger across the road ahead and pulls it back for the traffic (`stinger.rs`);
    /// off, the police as before: every officer's pistol out from two stars, shots from the
    /// cars from three and from the chopper, no stingers.
    Arms,
    /// A bike stands on its two tyres: pitched by the line from what its back tyre stands on to
    /// what its front one does, at that line's height under its middle (`render/motos.rs`
    /// `on_wheels`); off, stood on the slope under its middle, which put a tyre into the bank of
    /// a dip and stood it level in a frame where that slope gave way to a step.
    Motowheels,
    /// A jump's arms swing up from the crouch at take-off, and come down at the landing, as a
    /// blend from where they were and how fast they went (`render/moves.rs`, `Swing`); off, they
    /// are flung there in a frame.
    Jumparms,
    /// A fighter's arms (his, a man's, an officer's with his truncheon) are rolled about their
    /// length by the elbow's bend, so the forearm turns smoothly as a punch goes out from the
    /// guard and back (`render/people.rs` `reach_bent`); off, rolled towards a fixed front, the
    /// forearm flipping round in a frame (90 to 127°) as it passes that front's line.
    Punchroll,
    /// The tractor, the quad and the mobility scooter roll a little out of a turn on their
    /// springs, and whoever is on one leans into it against that, the quad's rider the most
    /// (`render/turnroll.rs`; the scooter's rider by `render/scooters.rs` `LEAN_IN`); off,
    /// upright on their wheels and the rider leaned as before.
    Turnroll,
    /// Getting up onto a wall or a car's roof is a climb of 0.5 s: carried up and over onto it
    /// (the keys do not move him; hurt, knocked or the top gone, he drops), hands to the edge
    /// and planted, pressed up with his chest over it, a foot onto the top and stood up
    /// (`sim/mantle.rs`, `render/mantle.rs`); off, on top in one step, as before.
    Mantle,
    /// A bike's rider sits to what it does: leans a touch further into a turn than the bike,
    /// tucked in, his head into it and nearer level, braced back by the pull and thrown forward
    /// by the brake, jogged by the road, looking about now and then cruising, his shoulders going
    /// with the bars; the lads from the recs the same, gentler (`render/motolife.rs`); off, sat
    /// still on it whatever it does.
    Motolife,
    /// The player's bike answers the bars quicker and turns tighter about town: the bars come
    /// round faster, it goes over more briskly and as far as 53 degrees, and its tyres hold more
    /// up to 27 mph, easing back to as before by 49 mph (`sim/moto.rs`, `Handling`); off, as
    /// before (the lads' bikes always are).
    Motosteer,
    /// A dodge roll gathers its speed from what he was doing over 0.12 s and goes that much
    /// quicker after, as far in the same time (`sim/moves.rs`, `ROLL_LAUNCH_T`); a roll (and the
    /// roll out of a hard landing) goes down into the ball from the shape he was in over 0.16 s,
    /// and its end opens out of the ball through a rising crouch into the run over 0.36 s, each
    /// eased at both ends, the head coming up last (`render/moves.rs`, `opening`); off, the roll
    /// is at full speed on its first frame, he drops into the ball in two frames and springs from
    /// it to his full height in the roll's last five.
    Rollrise,
    /// An officer's truncheon is held as a stick: across his fist out of the thumb side,
    /// carried down, forward and out from his leg; squared up, raised by his shoulder angled
    /// out and back clear of his head and helmet, his free hand an open guard in front, swung
    /// from there round and down at the man, across both hands for a block or a push
    /// (`truncheons.rs`, `render/people.rs`); off, along his forearm as a gun's barrel and the
    /// boxer's guard, the stick up through his face.
    Truncheon,
    /// The camera in a crowd: the follow camera goes up and over the people behind him rather
    /// than coming in to his head, looks down on him when he is knocked down, and the fight
    /// camera with nowhere clear round the fight goes up over the heads rather than in to his
    /// (`sim/camera.rs`, `fight.rs` `box_camera`); off, a person in the way pulled either in to
    /// within 0.6 m of what it looks at.
    Crowdcam,
    /// The police about him on foot are kept to a few (`sim/response.rs`): no more cars are sent
    /// than the heat's number, those that stand by him counted, nor once the heat's number of
    /// officers is out near him; cars and officers past that and out of sight are taken away;
    /// a car coming up stops clear of the others and of people, its officers get out where there
    /// is room and nobody stands inside a vehicle; four at the most square up to him (two at a
    /// time at him, as the fight has it) and the rest keep a ring further off, moving round him;
    /// the use key's prompt for a vehicle is not up in a fight with the police (elsewhere it is
    /// what F does, as before). Off, as before.
    Cordon,
    /// A blow taken is a short stagger back to the guard (`boxing.rs` `blow`, `pose`): a body
    /// shot folds him a little round it, the hand on that side to his ribs and the other kept
    /// up, not bowed over with both hands together at his belly; rocked, his hands stay half
    /// up; off, as before.
    Stagger,
    /// Two men fighting keep out of each other (`boxing.rs` `apart`): the hands and the head of
    /// a man punching or shoving go no further than the other man's body as he is drawn (his
    /// trunk, his head), the lean in behind a punch is cut short of putting his head into the
    /// other man, and a shove puts both hands on the man's chest as he stands, not a fixed
    /// way out in front; off, as before.
    Apart,
    /// A man knocked back steps under it (`boxing.rs` `Fighter::shuffle`): a step for every
    /// 0.32 m the blow carries him, up to five, so his feet keep up with him and never stretch
    /// out stiff behind and before him; and a man put down by fists goes over his planted feet
    /// before the blow carries him off them (`ragdoll/fall.rs` `Fall::slide`); off, two or
    /// three steps however far, and the knockdown's carry fastest at its first frame.
    Planted,
    /// The use key's generic "Enter vehicle" prompt is learnt: once he has got into a vehicle
    /// with F `firsts::LEARNT` times, or with the Hints switch off, it is no longer shown (F works as ever; every other prompt
    /// is shown as before: `firsts.rs`, `shown`). Off, always shown, as before.
    Learnt,
    /// Over a bike's bars from in front, his legs and arms are drawn as posed (`render/motos.rs`
    /// `mount_gait`): the step, the hop, the tuck and the hands flung out are quick on purpose,
    /// so they start no blend; a foot out of reach is eased into it, the hands are kept within
    /// reach and off his shoulders (`Gait::arm_room`), flung out round his side, and his elbows
    /// point back as he pushes on the number board. Off, as before: each frame of it started a
    /// blend again from the last drawn, carried on past what was asked, folded his right knee
    /// heel to hip over the bars and left his hands up to 90 cm off where they were meant.
    Frontmount,
    /// A bike as drawn eases its lean, its front's pitch, a foot put down and the ground's
    /// creases under it after the simulation's on springs (`render/motos.rs` `Drawn`), so its
    /// rider's head is carried and not kicked as it rolls into a turn, lifts and drops its front,
    /// stops on a foot or goes over a crease; the handling is the simulation's as ever. Off,
    /// drawn exactly as the simulation has it, each started and stopped in a frame.
    Motohead,
    /// The player at the wheel of a car sits to what it does (`render/drivelife.rs`): pushed
    /// back into the seat pulling away, thrown forward by the brake or a knock and coming back,
    /// swayed out of a turn, his head a little after his chest, his hands kept on the wheel;
    /// off, fixed in the car whatever it does, as before.
    Drivelife,
    /// A car goes up and down a kerb on its springs (`render/kerbspring.rs`): the lift the kerbs
    /// under its tyres give it followed over a few frames, so one driven along a kerb's line no
    /// longer jumps up and back in two frames; off, the lift taken in the frame it changes.
    Kerbspring,
    /// Getting into and out of a car by its door is eased (`sim/people.rs` `update_board`,
    /// `render/people.rs` `board_pose`): the run round to the door gets going over 0.2 s and
    /// pulls up over 0.3 s at the same pace between (so it takes 0.25 s longer), goes round the
    /// way's corners rather than turning on them, and is drawn as any other run; he turns on a
    /// spring, to the handle as he pulls up and square to the seat as he goes across; his hands go
    /// from the handle to the wheel as he settles and off it as he gets up; his duck is taken up
    /// and let go without a snap; and he is drawn where the seat is in the car as it stands.
    /// Off, as before: from standing to the run and back in a frame, turned on the corners, the
    /// hands onto the wheel in a frame.
    Boardease,
}

/// Each by the name the command, the page and the snapshot use.
const NAMES: &[(&str, Rule)] = &[("plant", Rule::Plant), ("turn", Rule::Turn), ("camera", Rule::Camera), ("wind", Rule::Wind), ("buffer", Rule::Buffer), ("aim", Rule::Aim), ("react", Rule::React), ("tells", Rule::Tells), ("weight", Rule::Weight), ("ringcam", Rule::Ringcam), ("wear", Rule::Wear), ("ring", Rule::Ring), ("lunge", Rule::Lunge), ("glance", Rule::Glance), ("neck", Rule::Neck), ("bottle", Rule::Bottle), ("hurt", Rule::Hurt), ("winded", Rule::Winded), ("doors", Rule::Doors), ("haunch", Rule::Haunch), ("keep", Rule::Keep), ("kept", Rule::Kept), ("trot", Rule::Trot), ("facegoal", Rule::Facegoal), ("cometo", Rule::Cometo), ("onhome", Rule::Onhome), ("match", Rule::Match), ("grid", Rule::Grid), ("tend", Rule::Tend), ("tended", Rule::Tended), ("drive", Rule::Drive), ("scooters", Rule::Scooters), ("scootlife", Rule::Scootlife), ("arms", Rule::Arms), ("motowheels", Rule::Motowheels), ("jumparms", Rule::Jumparms), ("punchroll", Rule::Punchroll), ("turnroll", Rule::Turnroll), ("mantle", Rule::Mantle), ("motolife", Rule::Motolife), ("motosteer", Rule::Motosteer), ("rollrise", Rule::Rollrise), ("truncheon", Rule::Truncheon), ("crowdcam", Rule::Crowdcam), ("cordon", Rule::Cordon), ("stagger", Rule::Stagger), ("apart", Rule::Apart), ("planted", Rule::Planted), ("learnt", Rule::Learnt), ("frontmount", Rule::Frontmount), ("motohead", Rule::Motohead), ("drivelife", Rule::Drivelife), ("kerbspring", Rule::Kerbspring), ("boardease", Rule::Boardease)];

thread_local! {
    /// A bit for each that is off.
    static OFF: Cell<u64> = const { Cell::new(0) };
}

/// Whether a change is in force (it is, unless it has been turned off).
pub(crate) fn on(r: Rule) -> bool {
    OFF.with(|o| o.get()) & (1u64 << r as u32) == 0
}

/// Turns one on or off.
pub(crate) fn set(r: Rule, on: bool) {
    OFF.with(|o| o.set(if on { o.get() & !(1u64 << r as u32) } else { o.get() | 1u64 << r as u32 }));
}

/// Turns the one called `name` on or off; false if there is none.
pub(crate) fn set_named(name: &str, on: bool) -> bool {
    match NAMES.iter().find(|(n, _)| *n == name) {
        Some((_, r)) => {
            set(*r, on);
            true
        }
        None => false,
    }
}

/// The names of those that are off, with a space between ("" when none is).
pub(crate) fn off_names() -> String {
    NAMES.iter().filter(|(_, r)| !on(*r)).map(|(n, _)| *n).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_is_on_until_it_is_turned_off_by_its_name() {
        for (name, r) in NAMES {
            assert!(on(*r) && off_names().is_empty());
            assert!(set_named(name, false));
            assert!(!on(*r));
            assert_eq!(off_names(), *name);
            assert!(set_named(name, true) && on(*r));
        }
        assert!(!set_named("nothing", false));
        assert!(off_names().is_empty());
    }
}
