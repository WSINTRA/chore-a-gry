//! The fight's numbers, in one table (`TUNE`): what each move is (`Move::spec`), what each kind
//! of man is (`Style::spec`), the rules of a punch arriving (`contact::resolve`) and what a blow
//! that has landed does round the two men (`contact::land`, `fight::punch_lands`). A change of
//! feel is a change here; the code that reads them has no numbers of its own.
use super::{MoveSpec, StyleSpec};
use crate::look::Look;

/// Every number of a blow.
pub(crate) struct Tune {
    // ---- the moves
    pub(crate) jab: MoveSpec,
    pub(crate) cross: MoveSpec,
    pub(crate) hook: MoveSpec,
    pub(crate) body: MoveSpec,
    pub(crate) shove: MoveSpec,
    // ---- the men
    pub(crate) brawler: StyleSpec,
    pub(crate) boxer: StyleSpec,
    pub(crate) big_lad: StyleSpec,
    pub(crate) coward: StyleSpec,
    pub(crate) ladjo: StyleSpec,
    pub(crate) bystander: StyleSpec,
    /// A police officer with his truncheon out (`Style::Constable`).
    pub(crate) constable: StyleSpec,
    /// The rules of a punch arriving.
    pub(crate) rules: Rules,
    /// Who a punch reaches.
    pub(crate) reach: Reach,
    /// How hard a man is knocked along the blow's way.
    pub(crate) knock: Knock,
    /// The picture held on a clean blow, and the fight camera knocked by it.
    pub(crate) pause: Pause,
    /// What the player's blow on a man sounds and looks like, and a man's on the player.
    pub(crate) his: Blow,
    pub(crate) theirs: Blow,
    /// How long a press he cannot act on yet is kept, seconds (`buffer.rs`): 8 frames.
    pub(crate) buffer: f32,
    /// How an opponent answers a punch thrown at him (`mind.rs`).
    pub(crate) react: React,
    /// How an opponent's heavy punch is read, and heard (`tells.rs`; the rule `tells`).
    pub(crate) tells: Tells,
    /// What wears the top of a man's wind (`wear.rs`; the rule `wear`).
    pub(crate) wear: Wear,
    /// The step in behind a punch, and how far off it counts (`footwork.rs`; the rule `lunge`).
    pub(crate) lunge: Lunge,
    /// What a punch is worth by where it meets the man (`contact::quality`; the rule `glance`).
    pub(crate) glance: Glance,
    /// How much more daze the player's punch does to a man out of wind (`winded.rs`; the rule
    /// `winded`).
    pub(crate) winded: Winded,
}

/// How much more daze the player's punch does to a man out of wind (`winded.rs`).
pub(crate) struct Winded {
    /// From this wind down it does more (where the tired pose begins: his wind over a half)...
    pub(crate) from: f32,
    /// ...rising to this many times as much at the tired line (`TIRED`) and under it.
    pub(crate) most: f32,
}

/// What a punch that counts is worth by where it meets the man (`contact::quality`; the rule
/// `glance`): factors of a clean blow's worth.
pub(crate) struct Glance {
    /// Full worth within this of the punch's best distance (`Lunge`) on the near side, metres,
    /// and within this on the far side (the task's 0.12 both ways: with `Lunge::slack` of 0.10
    /// nothing that counts would be short of full worth by distance).
    pub(crate) full: f32,
    pub(crate) full_far: f32,
    /// Worth at the far edge of where it counts.
    pub(crate) far: f32,
    /// A jab or a cross smothered, too close to straighten: worth at this distance (middle to
    /// middle, metres) and closer.
    pub(crate) smother: f32,
    pub(crate) smothered: f32,
    /// A man more than `off` radians off the thrower's front takes no more than `wide`.
    pub(crate) off: f32,
    pub(crate) wide: f32,
    /// Under this worth a blow is a glancing one.
    pub(crate) glancing: f32,
    /// A glancing blow shows this much of a clean one's reaction.
    pub(crate) shows: f32,
}

/// The step in behind a punch (`footwork.rs`; the rule `lunge`).
pub(crate) struct Lunge {
    /// Each punch's best distance, middle to middle, metres: where the fist meets him with the
    /// arm not locked (the aimed pose's, `aim.rs`; the cross's 1.10 of the task left the fist
    /// 4.5 cm short of his head, `render::animq`'s test, so 1.02).
    pub(crate) jab: f32,
    pub(crate) cross: f32,
    pub(crate) hook: f32,
    pub(crate) body: f32,
    /// The longest step, metres; as much of it tired; and how much further off than the
    /// longest step leaves a punch counting a man may be and still be stepped at (it misses).
    pub(crate) most: f32,
    pub(crate) tired: f32,
    pub(crate) past: f32,
    /// The step is taken over this much of the punch's way to its moment (the whole way, so a
    /// man who walks off is followed until it lands).
    pub(crate) over: f32,
    /// A punch counts this far past its best distance, metres (the rule off: `Reach::slack`
    /// past the book's reach). The task had 0.15: a cross counted 1.17 m off was drawn 13.6 cm
    /// short of his head (`spar-range`), past the 6 the task allows; at 0.08 the harness's
    /// fighter lost a fair fight it had won (`a_fair_fight_is_counted_and_pays_a_purse`).
    pub(crate) slack: f32,
}

impl Lunge {
    /// The best distance of a punch (none for a shove).
    pub(crate) fn best(&self, mv: super::Move) -> Option<f32> {
        use super::Move::*;
        match mv {
            Jab => Some(self.jab),
            Cross => Some(self.cross),
            Hook => Some(self.hook),
            Body => Some(self.body),
            Shove => None,
        }
    }
}

/// What wears the top of a man's wind, and a rocked man's punches (`wear.rs`; the rule `wear`).
pub(crate) struct Wear {
    /// Off the top: for a body shot taken, by the power of it; for a punch of his own that
    /// met nothing or was slipped, and one that was blocked, as a part of what it cost him to
    /// throw; for a knockdown.
    pub(crate) body: f32,
    pub(crate) missed: f32,
    pub(crate) blocked: f32,
    pub(crate) down: f32,
    /// The top is never worn under this.
    pub(crate) least: f32,
    /// A man rocked all the way (a daze of 1) punches this much softer, from nothing at a half.
    pub(crate) rocked: f32,
}

/// An opponent's heavy punch, readable by sight and heard (`tells.rs`; the rule `tells`).
pub(crate) struct Tells {
    /// The frames (at 60 a second) from the step a boxer, a brawler or the big lad starts a
    /// cross, a hook or a body shot to the step it lands: the time added to the book's is all
    /// wind-up. The other styles, the player's among them, as the book.
    pub(crate) boxer: f32,
    pub(crate) brawler: f32,
    pub(crate) big_lad: f32,
    /// A punch that is slipped leaves the man who threw it open this long, seconds (the
    /// rule off: `Rules::slipped_open`).
    pub(crate) slipped_open: f32,
    /// How loud the breath out at the start of a heavy wind-up is for a man of the usual size
    /// (as the square of his size), the swish of a punch that meets nothing, and the scuff of
    /// a foot stepped back from a blow (with the step's length, metres, over 0.6).
    pub(crate) effort_vol: f32,
    pub(crate) swish_vol: f32,
    pub(crate) scuff_vol: f32,
}

impl Tells {
    /// The frames a heavy punch of a man of this style takes to land, if it names his style.
    pub(crate) fn frames(&self, style: super::Style) -> Option<f32> {
        use super::Style::*;
        match style {
            Boxer => Some(self.boxer),
            Brawler => Some(self.brawler),
            BigLad => Some(self.big_lad),
            Constable => Some(self.brawler),
            Coward | Bystander | Ladjo => None,
        }
    }
}

/// An opponent's reactions (`mind::watch`, `mind::think`; the rule `react`).
pub(crate) struct React {
    /// The seconds after a punch starts before he has taken it in, the least and the most, by
    /// style: the boxer, the player's own style, the brawler, the big lad, the coward, and
    /// somebody who was never in it.
    pub(crate) boxer: (f32, f32),
    pub(crate) ladjo: (f32, f32),
    pub(crate) brawler: (f32, f32),
    pub(crate) big_lad: (f32, f32),
    pub(crate) coward: (f32, f32),
    pub(crate) bystander: (f32, f32),
    /// As much longer tired, and rocked (dazed over a half).
    pub(crate) tired: f32,
    pub(crate) dazed: f32,
    /// A jab seen is remembered this long, seconds; a second inside it has a boxer hold his
    /// guard up this long.
    pub(crate) jab_seen: f32,
    pub(crate) jab_guard: f32,
    /// Nobody starts a punch this long after another opponent's has landed, seconds.
    pub(crate) after_landed: f32,
    /// A man is in the camera's view within this of the way it looks, radians (level).
    pub(crate) view: f32,
    /// Out of view, he goes round the other man at least this long before he thinks again
    /// of which way, seconds.
    pub(crate) round: f32,
}

impl React {
    /// The least and the most a man of this style takes to take a punch in.
    pub(crate) fn delay(&self, style: super::Style) -> (f32, f32) {
        use super::Style::*;
        match style {
            Boxer => self.boxer,
            Ladjo => self.ladjo,
            Brawler => self.brawler,
            BigLad => self.big_lad,
            Coward => self.coward,
            Bystander => self.bystander,
            Constable => self.brawler,
        }
    }
}

/// The rules of one punch arriving on a man in reach (`contact::resolve`).
pub(crate) struct Rules {
    /// A punch that is slipped leaves the man who threw it open this long, seconds.
    pub(crate) slipped_open: f32,
    /// A shove: how long he staggers (an ordinary one, one that catches him mid-swing or
    /// tired), how much of it shows in his body (the same two), and how long the hard one
    /// has him off balance.
    pub(crate) shove_stagger: (f32, f32),
    pub(crate) shove_shows: (f32, f32),
    pub(crate) shove_stumble: f32,
    /// A punch on the guard: the part of its daze that comes through, the most a guarded man
    /// is dazed by it, and the guard taken off by which it shows in full.
    pub(crate) block_daze: f32,
    pub(crate) block_daze_most: f32,
    pub(crate) block_shows: f32,
    /// The guard gone: how long it stays gone, how long he staggers, how long he is knocked
    /// about by it.
    pub(crate) broken: f32,
    pub(crate) broken_stagger: f32,
    pub(crate) broken_stumble: f32,
    /// A clean punch counts for this much more on a man caught mid-swing or just after he
    /// has missed (a counter).
    pub(crate) counter: f32,
    /// A body shot on a man with his guard up counts for this much.
    pub(crate) body_on_guard: f32,
    /// A body shot on a man ducking counts for this much.
    pub(crate) body_on_duck: f32,
    /// A clean punch on a man already staggering counts for this much.
    pub(crate) on_stagger: f32,
    /// Two clean ones close together: within this long of the last, seconds, and the second
    /// at least this much daze.
    pub(crate) quick: (f32, f32),
    /// The wind a body shot takes, by the power of it.
    pub(crate) body_wind: f32,
    /// At this much daze in one blow (or two quick ones) he stumbles: off balance for
    /// `stumble.0` seconds and `stumble.2` more for each unit of daze over `stumble.1`,
    /// `stumble.3` at most; not begun again while more than `stumble_keeps` of that is left.
    pub(crate) stumble_at: f32,
    pub(crate) stumble: (f32, f32, f32, f32),
    pub(crate) stumble_keeps: f32,
    /// At this much daze in one blow (or any counter) the punch he was throwing is stopped,
    /// and whatever he meant to follow it with.
    pub(crate) stops_at: f32,
    /// At this much daze in one blow he staggers, this long.
    pub(crate) stagger_at: f32,
    pub(crate) stagger: f32,
    /// A man whose daze reaches this goes down.
    pub(crate) down_at: f32,
}

/// Who a punch reaches: the man in front of it.
pub(crate) struct Reach {
    /// A punch lands this much beyond its move's reach, metres.
    pub(crate) slack: f32,
    /// And on a man no more than this far off the way its thrower faces, radians.
    pub(crate) arc: f32,
    /// The man the player is squared up to counts this much nearer than he is, metres.
    pub(crate) squared_up: f32,
}

/// How hard a man is knocked along the blow's way, m/s (the simulation carries him a third of
/// it), and the steps he takes to keep his feet.
pub(crate) struct Knock {
    /// A punch on the guard.
    pub(crate) blocked: f32,
    /// A shove.
    pub(crate) shoved: f32,
    /// A clean punch: this, and this for each unit of daze it did.
    pub(crate) clean: (f32, f32),
    /// The knock over this is how far his feet shuffle, metres.
    pub(crate) carried: f32,
    /// The steps of that shuffle: on his feet, and off balance.
    pub(crate) steps: (u8, u8),
}

/// The hit pause: the frames the picture holds on a clean blow, and how far the fight camera
/// is knocked along its way.
pub(crate) struct Pause {
    /// Frames held: a jab, a heavy punch, one that puts a man down.
    pub(crate) frames: (f32, f32, f32),
    /// The camera knocked along the blow, metres: a heavy punch, one that puts a man down;
    /// and down by this.
    pub(crate) nudge: (f32, f32),
    pub(crate) nudge_y: f32,
}

/// What a blow sounds and looks like, by whose it is. A sound's loudness is `.0` and `.1` for
/// each unit of daze the blow did, `.2` at most.
pub(crate) struct Blow {
    /// A punch that reaches nobody leaves its thrower open this long, seconds.
    pub(crate) miss_open: f32,
    /// Knuckles on forearms: the guard held, the guard broken.
    pub(crate) block_vol: (f32, f32),
    /// The feet of a man shoved.
    pub(crate) shove_vol: f32,
    /// The crack of the knuckles, the thud of it going in, the breath out of a man hit in
    /// the body.
    pub(crate) punch_vol: (f32, f32, f32),
    pub(crate) thud_vol: (f32, f32, f32),
    pub(crate) oof_vol: (f32, f32, f32),
    /// The least the camera shakes at a heavy blow or one that puts a man down: this, and
    /// this for each unit of daze.
    pub(crate) shake: (f32, f32),
}

pub(crate) static TUNE: Tune = Tune {
    jab: MoveSpec { name: "jab", hit: 0.15, total: 0.38, reach: 1.32, daze: 0.07, stamina: 0.045, guard: 0.12, high: true },
    cross: MoveSpec { name: "cross", hit: 0.27, total: 0.63, reach: 1.38, daze: 0.15, stamina: 0.09, guard: 0.24, high: true },
    hook: MoveSpec { name: "hook", hit: 0.30, total: 0.72, reach: 1.14, daze: 0.21, stamina: 0.13, guard: 0.34, high: true },
    body: MoveSpec { name: "body", hit: 0.28, total: 0.64, reach: 1.2, daze: 0.10, stamina: 0.09, guard: 0.0, high: false },
    shove: MoveSpec { name: "shove", hit: 0.18, total: 0.50, reach: 1.25, daze: 0.0, stamina: 0.06, guard: 0.10, high: false },
    brawler: StyleSpec { name: "brawler", speed: 2.3, think: 0.34, range: 1.0, hurt: 1.0, power: 1.1, pace: 1.0, cost: 1.35, slip: 0.05, block: 0.3, ups: 1, look: Look::town(8, 0) },
    boxer: StyleSpec { name: "boxer", speed: 2.5, think: 0.22, range: 1.22, hurt: 0.95, power: 0.95, pace: 0.92, cost: 0.85, slip: 0.5, block: 0.35, ups: 1, look: Look::town(3, 0) },
    big_lad: StyleSpec { name: "big lad", speed: 1.7, think: 0.45, range: 1.05, hurt: 0.55, power: 1.45, pace: 1.28, cost: 1.1, slip: 0.0, block: 0.5, ups: 2, look: Look::town(7, 7) },
    coward: StyleSpec { name: "coward", speed: 2.6, think: 0.3, range: 1.5, hurt: 1.3, power: 0.8, pace: 1.0, cost: 1.0, slip: 0.1, block: 0.6, ups: 0, look: Look::town(0, 0) },
    ladjo: StyleSpec { name: "ladjo", speed: 2.5, think: 0.2, range: 1.15, hurt: 0.8, power: 1.1, pace: 0.95, cost: 0.9, slip: 0.3, block: 0.4, ups: 2, look: Look::town(0, 0) },
    bystander: StyleSpec { name: "bystander", speed: 2.0, think: 0.5, range: 2.0, hurt: 1.6, power: 0.6, pace: 1.1, cost: 1.0, slip: 0.0, block: 0.2, ups: 0, look: Look::town(0, 0) },
    // (the stick hurts more than a fist and is swung from further off; a trained man keeps his
    // guard and does not slip, and comes on at a walk: he means to take him, not to box him)
    constable: StyleSpec { name: "constable", speed: 2.4, think: 0.32, range: 1.3, hurt: 0.9, power: 1.35, pace: 1.05, cost: 0.9, slip: 0.0, block: 0.45, ups: 1, look: Look::Bobby(0) },
    rules: Rules {
        slipped_open: 0.42,
        shove_stagger: (0.3, 0.7),
        shove_shows: (0.8, 1.3),
        shove_stumble: 0.5,
        block_daze: 0.1,
        block_daze_most: 0.95,
        block_shows: 0.24,
        broken: 1.5,
        broken_stagger: 0.9,
        broken_stumble: 0.55,
        counter: 1.45,
        body_on_guard: 0.7,
        body_on_duck: 1.4,
        on_stagger: 1.2,
        quick: (0.55, 0.06),
        body_wind: 0.12,
        stumble_at: 0.18,
        stumble: (0.42, 0.1, 1.2, 0.65),
        stumble_keeps: 0.5,
        stops_at: 0.09,
        stagger_at: 0.14,
        stagger: 0.28,
        down_at: 1.0,
    },
    reach: Reach { slack: 0.05, arc: 1.0, squared_up: -2.0 },
    knock: Knock { blocked: 0.8, shoved: 4.2, clean: (0.6, 9.0), carried: 3.0, steps: (2, 3) },
    pause: Pause { frames: (2.0, 3.0, 4.0), nudge: (0.07, 0.12), nudge_y: -0.02 },
    his: Blow {
        miss_open: 0.22,
        block_vol: (0.75, 1.0),
        shove_vol: 1.0,
        punch_vol: (0.45, 2.0, 1.0),
        // (the thud of his own is not held down: it is heard by how far off it is)
        thud_vol: (0.5, 2.5, f32::INFINITY),
        oof_vol: (0.5, 3.0, 1.0),
        shake: (0.1, 0.5),
    },
    theirs: Blow {
        miss_open: 0.3,
        block_vol: (0.8, 1.0),
        shove_vol: 1.0,
        punch_vol: (0.5, 2.0, 1.0),
        thud_vol: (0.5, 2.5, 1.0),
        oof_vol: (0.5, 3.0, 1.0),
        shake: (0.15, 0.8),
    },
    buffer: 8.0 / 60.0,
    react: React {
        // (the task had 0.20 to 0.28 s for these two, and a boxer slipping 40 to 55% of crosses:
        // a cross is on him 0.28 s after it starts and a slip is safe from 0.04 s in, so with
        // those times he slips a fifth; these keep him slipping as many as he did, and are
        // still past a jab's 0.16 s)
        boxer: (0.17, 0.24),
        ladjo: (0.17, 0.24),
        brawler: (0.26, 0.36),
        big_lad: (0.30, 0.42),
        coward: (0.24, 0.34),
        bystander: (0.40, 0.60),
        tired: 1.3,
        dazed: 1.5,
        jab_seen: 2.0,
        jab_guard: 1.2,
        after_landed: 0.5,
        view: 0.75,
        round: 0.6,
    },
    wear: Wear { body: 0.03, missed: 0.25, blocked: 0.125, down: 0.08, least: 0.45, rocked: 0.3 },
    lunge: Lunge { jab: 1.05, cross: 1.02, hook: 0.75, body: 0.95, most: 0.45, tired: 0.5, past: 0.4, over: 1.0, slack: 0.10 },
    glance: Glance { full: 0.12, full_far: 0.05, far: 0.55, smother: 0.7, smothered: 0.6, off: 0.6, wide: 0.6, glancing: 0.7, shows: 0.4 },
    tells: Tells { boxer: 20.0, brawler: 22.0, big_lad: 26.0, slipped_open: 0.6, effort_vol: 0.55, swish_vol: 0.5, scuff_vol: 0.35 },
    // (1.5 at the tired line alone, as first asked, did not shorten viaduct-close or
    // viaduct-steady: a man out of breath is under the line only a moment before he backs off)
    winded: Winded { from: 0.5, most: 2.5 },
};
