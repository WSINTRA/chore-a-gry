//! The story as data: the cast, the words, the rules, the music cues and the scenes, read from the
//! text files of `story/` (the syntax is in `docs/STORY_PIPELINE.md`). Parsing never panics: every
//! line it cannot read becomes an `Issue` with its file and line, and the rest is still read, so
//! that one run of the checker lists every mistake at once.
use std::fmt;

/// A problem found in a story file, with where it is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Issue {
    pub(crate) file: String,
    pub(crate) line: usize,
    /// true: the pipeline fails; false: a warning, printed but not fatal.
    pub(crate) error: bool,
    pub(crate) msg: String,
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: {}: {}", self.file, self.line, if self.error { "error" } else { "warning" }, self.msg)
    }
}

// ---------------------------------------------------------------------------------------------
// The model
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Look {
    /// The player's own model (Ladjo).
    Player,
    /// Somebody of the town (`ped:<n>`, a passer-by's look number: `look::Look`), a beat bobby
    /// (`cop:<n>`: 0 the hi-vis jacket, 1 the jumper) or one of the story's people in their own
    /// model (`person:<name>`).
    Wears(crate::look::Look),
    /// Heard and not seen (the narrator).
    None,
}

#[derive(Clone, Debug)]
pub(crate) struct Cast {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) look: Look,
    /// Whose voice records this part (one script per voice in `voice/scripts/_by_actor/`).
    pub(crate) voice: String,
    /// Subtitle colour of the speaker's name, `#rrggbb`.
    pub(crate) colour: String,
    pub(crate) line: usize,
}

#[derive(Clone, Debug)]
pub struct Word {
    pub(crate) id: String,
    /// As the wordbook spells it.
    pub(crate) spelling: String,
    pub(crate) meaning: String,
    /// How to say it, for the voice scripts.
    pub(crate) respell: String,
    pub(crate) theme: String,
    /// English words on the HUD this one replaces once it is known (lower case).
    pub(crate) hud: Vec<String>,
    /// Where the word comes from: `docs` (named in docs/STORY.md), `lav` (the Lav wordbook).
    pub source: String,
    pub(crate) line: usize,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Rules {
    /// Words narration and HUD text must not contain.
    pub(crate) ban_text: Vec<String>,
    /// Words that draw a warning anywhere (mysticism, fortune-telling as plot machinery ...).
    pub(crate) warn_all: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Cue {
    pub(crate) id: String,
    /// Path under `assets/music/`.
    pub(crate) file: String,
    pub line: usize,
}

/// A named place the scene uses, looked up at run time by name exactly as the harness's
/// `place <name>` does, with a stand-in for places the map does not have yet.
#[derive(Clone, Debug)]
pub(crate) struct PlaceRef {
    pub(crate) alias: String,
    pub(crate) name: String,
    pub(crate) fallback: Option<String>,
    pub(crate) line: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Frame {
    /// Metres right and forward of the pavement spot in front of the place, facing it.
    Front,
    /// Metres east and south of the place's middle (how the green's wagon and horses are laid out).
    Centre,
}

#[derive(Clone, Debug)]
pub(crate) struct Mark {
    pub(crate) id: String,
    pub(crate) place: String,
    pub(crate) frame: Frame,
    pub(crate) a: f32,
    pub(crate) b: f32,
    pub(crate) line: usize,
}

/// Which way somebody or something faces.
#[derive(Clone, Debug, PartialEq)]
pub enum Face {
    /// Towards the place the mark belongs to (the default).
    Place,
    /// Away from it.
    Away,
    /// Towards a mark, a cast member or a vehicle of the scene.
    To(String),
    /// A compass bearing in degrees (0 north, 90 east).
    Bearing(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Stand,
    /// On a bench or a chair.
    Sit,
    Lean,
    /// On a low step, on a bale of hay, up on a trap's seat.
    SitStep,
    SitBale,
    SitSeat,
    /// On the ground itself, knees up (a man knocked down and sat up on the road).
    SitGround,
}

impl Pose {
    /// `Human::pose`, an index into `gesture::POSES`.
    pub fn code(self) -> u8 {
        match self {
            Pose::Stand => 0,
            Pose::Sit => 1,
            Pose::Lean => 2,
            Pose::SitStep => 3,
            Pose::SitBale => 4,
            Pose::SitSeat => 5,
            Pose::SitGround => 6,
        }
    }
    pub fn sat(self) -> bool {
        !matches!(self, Pose::Stand | Pose::Lean)
    }
}

/// The performance vocabulary: what the hands and upper body do (`gesture.rs`), the hand poses,
/// the expressions of a face (`face.rs`).
pub use crate::face::EXPRESSIONS;
pub use crate::gesture::{GESTURES, HANDS};

/// Which hands a `hand` line is about.
pub fn hand_sides(s: &str) -> Option<[bool; 2]> {
    match s {
        "" | "both" => Some([true, true]),
        "left" => Some([true, false]),
        "right" => Some([false, true]),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Placement {
    pub(crate) cast: String,
    pub(crate) mark: String,
    pub(crate) face: Face,
    pub(crate) pose: Pose,
    pub(crate) gesture: String,
    /// Expression (`face <name>`), one of `EXPRESSIONS`.
    pub(crate) expr: String,
    /// Hand pose (`hand <pose>`), one of `HANDS`.
    pub(crate) hand: String,
    /// Ladjo only: sat on this vehicle of the scene.
    pub(crate) on: Option<String>,
    pub(crate) line: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct VehicleDef {
    pub(crate) id: String,
    pub(crate) kind: String,
    pub(crate) mark: String,
    pub(crate) face: Face,
    pub(crate) colour: u32,
    /// A trap with no horse in its shafts (`unhitched`): they rest on the ground.
    pub(crate) unhitched: bool,
    pub(crate) line: usize,
}

/// A loose thing put down for a scene (a bale to sit on, a bench).
#[derive(Clone, Debug)]
pub struct PropDef {
    pub id: String,
    pub(crate) kind: String,
    pub(crate) mark: String,
    pub(crate) face: Face,
    pub(crate) line: usize,
}

pub const PROP_KINDS: [&str; 15] = ["bin", "postbox", "cone", "bench", "trolley", "fridge", "washer", "cooker", "bale", "stall", "brazier", "butt", "patrin", "fire", "tether"];

#[derive(Clone, Debug, PartialEq)]
pub enum Cond {
    Flag(String),
    Not(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    Flag(String),
    Unflag(String),
    Learn(String),
    Hear(String),
    Standing(String, i32),
    Item(String, i32),
    Unlock(String),
    Cash(i64),
    Rep(i32),
    Music(String),
    Goto(String),
    Toast(String),
    /// Moves the clock on by hours.
    Clock(f32),
    /// Puts the player on a mark.
    Teleport(String),
    /// Puts a cast member on a mark at once.
    Put(String, String),
    /// Floats a word over a mark or a cast member for some seconds (the word "met" in the world).
    Label(String, String, f32),
    /// Puts one of the scene's vehicles (and whoever is on it) on a mark, facing a bearing.
    Park(String, String, f32),
    /// Ladjo gets into one of the scene's vehicles beside whoever is driving it (a bus, as a
    /// passenger); a `teleport` gets him out again.
    Board(String),
    /// BOXING HOOK: sets something alight for some seconds: a vehicle (a trap is left with a
    /// wheel off, a car a burnt-out wreck), a mark or a cast member's place. With `low` (the
    /// third word), a camp fire: low flames in a hearth and pale wood smoke.
    Burn(String, f32, bool),
    /// RECORD HOOK: the Gazette's front pages are made up from the run record (`record.rs`):
    /// sets the flags `gazette.1` to `gazette.<n>` for the n pages there are (and lets the rest
    /// go), for stages that show the fifth and sixth only when there are that many.
    Gazette,
    /// PLAY-AS HOOK: the player is now this cast member (`ladjo` to come back to him): the scene
    /// header `play <cast>` does it as the scene begins, under its dip.
    Play(String),
    /// A horse of The Green (`cob`, his; `mare`, Maureen's) walks off its tether to a mark at a
    /// walk and is shut in there (a horsebox: it is away from then on, until the flag that keeps
    /// it away, `cob.gone` / `mare.gone`, is unset and nobody is looking).
    Lead(String, String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verb {
    Go { mark: String, r: f32 },
    Drive { mark: String, r: f32 },
    Ride { vehicle: String, mark: String, r: f32 },
    Talk { cast: String, dialogue: String },
    Say { dialogue: String },
    Narrate { dialogue: String },
    Cut { cut: String },
    Wait { secs: f32 },
    Fetch { item: String, mark: String },
    Deliver { item: String, mark: String },
    Follow { cast: String, mark: String },
    Escape,
    /// BOXING HOOK: a street fight with some of the scene's people (`cast[:style]` each).
    Fight { who: Vec<(String, String)> },
    /// BOXING HOOK: a fair fight with one of them, in a ring on a mark, counted out.
    Bout { cast: String, style: String, mark: String },
    /// GANG HOOK: Mallone's motors come after him until he gets to a mark in a vehicle.
    Chase { cars: u32, mark: String, r: f32 },
    /// DRIVEN HOOK: one of the scene's people drives him in a scene vehicle to a mark, with an
    /// optional dialogue played over the ride.
    Passenger { vehicle: String, driver: String, mark: String, dialogue: Option<String> },
    Job { kind: String, seed: u32 },
    Work { n: u32 },
    Goto { stage: String },
    End,
}

impl Verb {
    pub fn name(&self) -> &'static str {
        match self {
            Verb::Go { .. } => "go",
            Verb::Drive { .. } => "drive",
            Verb::Ride { .. } => "ride",
            Verb::Talk { .. } => "talk",
            Verb::Say { .. } => "say",
            Verb::Narrate { .. } => "narrate",
            Verb::Cut { .. } => "cut",
            Verb::Wait { .. } => "wait",
            Verb::Fetch { .. } => "fetch",
            Verb::Deliver { .. } => "deliver",
            Verb::Follow { .. } => "follow",
            Verb::Escape => "escape",
            Verb::Fight { .. } => "fight",
            Verb::Bout { .. } => "bout",
            Verb::Chase { .. } => "chase",
            Verb::Passenger { .. } => "passenger",
            Verb::Job { .. } => "job",
            Verb::Work { .. } => "work",
            Verb::Goto { .. } => "goto",
            Verb::End => "end",
        }
    }
}

#[derive(Clone, Debug)]
pub struct StageDef {
    pub(crate) id: String,
    pub(crate) verb: Verb,
    /// The objective shown on the HUD (may hold `{word}` markup).
    pub(crate) text: String,
    /// The line the `text` is on.
    pub(crate) text_line: usize,
    pub(crate) cond: Option<Cond>,
    /// Effects when the stage starts and when it is done.
    pub(crate) start: Vec<Effect>,
    pub(crate) then: Vec<Effect>,
    /// What he does when he gets there (`act <action> <mark>`, docs/story/actions.md): one of
    /// `ACTIONS`, at a mark, and the line it is on. Its `then` follows it.
    pub(crate) act: Option<(String, String, usize)>,
    pub(crate) line: usize,
}

/// The actions a stage that ends at a place can have him do there (`act`): each is a gesture of
/// the same name (`gesture::EXAMINE` ...).
pub const ACTIONS: [&str; 7] = ["examine", "peer", "kindle", "lift", "setdown", "bed", "rise"];

#[derive(Clone, Debug)]
pub struct Line {
    pub(crate) key: String,
    pub(crate) speaker: String,
    /// As written, with `{word}` markup.
    pub(crate) text: String,
    pub(crate) note: String,
    pub(crate) cond: Option<Cond>,
    pub(crate) then: Vec<Effect>,
    /// The speaker's expression and gesture from this line on (`face <name>`, `gesture <g>`).
    pub(crate) expr: Option<String>,
    pub(crate) gesture: Option<String>,
    pub(crate) line: usize,
}

#[derive(Clone, Debug)]
pub struct Opt {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) then: Vec<Effect>,
    pub(crate) line: usize,
}

#[derive(Clone, Debug)]
pub enum DItem {
    Line(Line),
    /// The player picks one; picking sets the flag `<dialogue>.<option>` and runs its effects.
    Choose { key: String, options: Vec<Opt>, line: usize },
}

#[derive(Clone, Debug)]
pub(crate) struct Dialogue {
    pub(crate) id: String,
    pub(crate) items: Vec<DItem>,
    pub(crate) line: usize,
}

pub const FRAMINGS: [(&str, f32); 7] = [("xclose", 0.32), ("close", 0.62), ("mclose", 0.95), ("medium", 1.35), ("full", 2.4), ("wide", 7.0), ("xwide", 26.0)];

#[derive(Clone, Debug, PartialEq)]
pub enum CamMove {
    Still,
    Push(f32),
    Pull(f32),
    Pan(f32),
    Rise(f32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    pub(crate) dur: f32,
    pub(crate) framing: String,
    /// One subject, or two for a two-shot: cast members, marks or vehicles.
    pub(crate) on: Vec<String>,
    /// Camera at a mark (looking at the subject) instead of round the subject.
    pub(crate) from: Option<String>,
    /// Focal length in mm on a 35 mm frame (sets the field of view).
    pub(crate) lens: f32,
    /// Camera height above the ground, m (-1 = by the framing).
    pub(crate) height: f32,
    /// Degrees round the subject from in front of it (0 = facing it, 90 its left, 180 behind).
    pub(crate) angle: f32,
    pub(crate) mv: CamMove,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    Shot(Shot),
    Move { cast: String, mark: String, speed: f32 },
    Face { cast: String, face: Face },
    Pose { cast: String, pose: Pose },
    Gesture { cast: String, gesture: String },
    /// `face <cast> <expression>`
    Expr { cast: String, expr: String },
    /// `hand <cast> <pose> [left|right]`
    Hand { cast: String, pose: String, side: String },
    /// `look <cast> <subject|auto|ahead>`
    Look { cast: String, at: String },
    Line { key: String },
    Sound { name: String },
    Music { cue: String },
    Fade { out: bool, secs: f32 },
    /// `title "<big>" "<small>" <secs>`, or `paper "<headline>" "<standfirst>" <secs>`: a
    /// newspaper's front page held up over the picture (the page draws it: a masthead, the
    /// headline and the columns under it).
    Title { a: String, b: String, secs: f32, paper: bool },
    /// `gazette <n> <secs>`: the Gazette's n-th front page for this run (`record::RunRecord::pages`,
    /// 1 the first), up as a `paper` is; nothing if the run has fewer pages.
    Gazette { n: usize, secs: f32 },
    /// `answer <n>`: Abraham's answer to the n-th page, the line of the scene its template chose
    /// (`record::Page::answer`), played as `line` plays one.
    Answer { n: usize },
    /// `drive <vehicle> [from <mark>] to <mark> <secs> [on]`: one of the scene's vehicles is
    /// driven in a straight line to a mark, there in `secs`: slowing to a stop on it, or (`on`)
    /// at a steady speed through it. `from`: put on that mark first, facing the way it goes.
    Drive { vehicle: String, from: Option<String>, to: String, secs: f32, on: bool },
    /// `door <vehicle> open|shut`: its nearside front door swings open or shut.
    Door { vehicle: String, open: bool },
    /// `ramp <vehicle> down|up`: a horsebox's ramp is let down to the ground, or put up.
    Ramp { vehicle: String, down: bool },
    Do(Vec<Effect>),
    End,
}

#[derive(Clone, Debug)]
pub(crate) struct CutEv {
    pub(crate) t: f32,
    pub(crate) ev: Ev,
    pub(crate) line: usize,
}

#[derive(Clone, Debug)]
pub struct Cut {
    pub(crate) id: String,
    pub(crate) letterbox: bool,
    pub(crate) events: Vec<CutEv>,
    /// When the timeline ends (its `end` event).
    pub(crate) end: f32,
    pub(crate) line: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Need {
    Scene(String),
    Flag(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Start {
    /// Teleport to the mark only when the scene is jumped to (harness, menu); when it follows on
    /// in play the player is wherever the last scene left him.
    At(String),
    /// Always put the player on the mark when the scene begins (a new chapter, a fade).
    Teleport(String),
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub(crate) id: String,
    pub(crate) file: String,
    pub(crate) title: String,
    pub(crate) title_line: usize,
    pub(crate) act: u32,
    pub(crate) beat: u32,
    pub(crate) draft: bool,
    /// `errand`: something the player may do on a day of the week before the fair (the days,
    /// `director/days.rs`): it never begins on its own; it is offered while its `needs` hold,
    /// once a day, and begins when he presses F on its `start` mark.
    pub(crate) errand: bool,
    /// `barks`: never played as a scene; its dialogues are lines said in passing (a regular at a
    /// job board greets him: `director/days.rs`), one dialogue per speaker, named after them.
    pub(crate) barks: bool,
    /// `hours <from> <to>`: an errand is offered only between these hours.
    pub(crate) hours: Option<(f32, f32)>,
    pub(crate) needs: Vec<(Need, usize)>,
    pub(crate) hour: Option<f32>,
    pub(crate) music: Option<String>,
    pub(crate) start: Option<Start>,
    /// PLAY-AS HOOK: `play <cast>`: the scene is played as this cast member (its line), not as
    /// Ladjo.
    pub(crate) play: Option<(String, usize)>,
    pub(crate) places: Vec<PlaceRef>,
    pub(crate) marks: Vec<Mark>,
    pub(crate) cast: Vec<Placement>,
    pub(crate) vehicles: Vec<VehicleDef>,
    pub(crate) props: Vec<PropDef>,
    /// `clear <mark> <radius> [traps]`: the road round a mark kept clear of traffic, traps and
    /// passers-by while the scene runs, or with `traps` of horses and traps only: (mark, radius,
    /// traps only, line).
    pub(crate) clear: Vec<(String, f32, bool, usize)>,
    /// `backdrop <mark>`: the scene's fights are a set piece, the fight camera looking towards
    /// the mark so that what is there stands behind the far man: (mark, line).
    pub(crate) backdrop: Option<(String, usize)>,
    pub(crate) stages: Vec<StageDef>,
    pub(crate) dialogues: Vec<Dialogue>,
    pub(crate) cuts: Vec<Cut>,
    pub(crate) done: Vec<Effect>,
    pub(crate) line: usize,
}

impl Scene {
    /// Whom the player plays in this scene (`play`): Ladjo unless it says.
    pub(crate) fn me(&self) -> &str {
        self.play.as_ref().map_or("ladjo", |p| p.0.as_str())
    }
    pub(crate) fn mark(&self, id: &str) -> Option<&Mark> {
        self.marks.iter().find(|m| m.id == id)
    }
    pub(crate) fn place(&self, alias: &str) -> Option<&PlaceRef> {
        self.places.iter().find(|p| p.alias == alias)
    }
    pub(crate) fn dialogue(&self, id: &str) -> Option<&Dialogue> {
        self.dialogues.iter().find(|d| d.id == id)
    }
    pub fn cut(&self, id: &str) -> Option<&Cut> {
        self.cuts.iter().find(|c| c.id == id)
    }
    pub fn stage_index(&self, id: &str) -> Option<usize> {
        self.stages.iter().position(|s| s.id == id)
    }
    /// Every spoken line of the scene, in file order.
    pub fn lines(&self) -> Vec<&Line> {
        self.dialogues.iter().flat_map(|d| d.items.iter()).filter_map(|i| if let DItem::Line(l) = i { Some(l) } else { None }).collect()
    }
    pub fn line_by_key(&self, key: &str) -> Option<&Line> {
        self.lines().into_iter().find(|l| l.key == key)
    }
    /// The take id of a line: the scene and the line's own key, never its position, so that
    /// adding or moving lines does not renumber the others and recorded takes stay matched.
    pub fn take_id(&self, key: &str) -> String {
        format!("{}.{}", self.id, key)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Story {
    pub(crate) cast: Vec<Cast>,
    pub(crate) words: Vec<Word>,
    pub(crate) rules: Rules,
    pub(crate) music: Vec<Cue>,
    pub(crate) scenes: Vec<Scene>,
    /// What could not be read (the checker adds what is wrong with what could).
    pub(crate) issues: Vec<Issue>,
}

impl Story {
    pub(crate) fn cast(&self, id: &str) -> Option<&Cast> {
        self.cast.iter().find(|c| c.id == id)
    }
    pub fn word(&self, id: &str) -> Option<&Word> {
        self.words.iter().find(|w| w.id == id)
    }
    pub fn scene(&self, id: &str) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == id)
    }
    pub fn scene_index(&self, id: &str) -> Option<usize> {
        self.scenes.iter().position(|s| s.id == id)
    }
    pub fn cue(&self, id: &str) -> Option<&Cue> {
        self.music.iter().find(|c| c.id == split_cue(id).0)
    }
}

// ---------------------------------------------------------------------------------------------
// Text: words in braces
// ---------------------------------------------------------------------------------------------

/// A piece of a line of text: plain, or a Romanes word given by its id (`{gry}`) with an
/// optional English stand-in (`{gry|cob}`) for where the word is not known yet.
#[derive(Clone, Debug, PartialEq)]
pub enum Seg {
    Text(String),
    Word { id: String, english: Option<String> },
}

/// Splits `{word}` markup out of a line. An unclosed brace is kept as text.
pub fn segments(s: &str) -> Vec<Seg> {
    let mut out = vec![];
    let mut rest = s;
    while let Some(a) = rest.find('{') {
        let Some(b) = rest[a..].find('}') else { break };
        if a > 0 {
            out.push(Seg::Text(rest[..a].to_string()));
        }
        let inner = &rest[a + 1..a + b];
        let (id, english) = match inner.split_once('|') {
            Some((i, e)) => (i.trim().to_string(), Some(e.trim().to_string())),
            None => (inner.trim().to_string(), None),
        };
        out.push(Seg::Word { id, english });
        rest = &rest[a + b + 1..];
    }
    if !rest.is_empty() {
        out.push(Seg::Text(rest.to_string()));
    }
    out
}

/// The word ids a text uses, in order, each once.
pub fn words_in(s: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for seg in segments(s) {
        if let Seg::Word { id, .. } = seg {
            if !v.contains(&id) {
                v.push(id);
            }
        }
    }
    v
}

// ---------------------------------------------------------------------------------------------
// Tokens
// ---------------------------------------------------------------------------------------------

/// Splits a line into words; "double quotes" hold a word with spaces; `#` outside quotes starts
/// a comment; `;` is a word of its own (it separates effects).
pub(crate) fn tokens(line: &str) -> Result<Vec<String>, String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut quoted = false;
    let mut was_quoted = false;
    let chars: Vec<char> = line.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        // `#` starts a comment at the start of a line or when a space follows it (so a colour,
        // `#e8c070`, is a word)
        if !quoted && ch == '#' && cur.is_empty() && (out.is_empty() && !was_quoted || chars.get(i + 1).map_or(true, |c| c.is_whitespace())) {
            break;
        }
        if quoted {
            if ch == '"' {
                quoted = false;
            } else {
                cur.push(ch);
            }
            continue;
        }
        match ch {
            '"' => {
                quoted = true;
                was_quoted = true;
            }
            ';' => {
                if !cur.is_empty() || was_quoted {
                    out.push(std::mem::take(&mut cur));
                }
                was_quoted = false;
                out.push(";".into());
            }
            c if c.is_whitespace() => {
                if !cur.is_empty() || was_quoted {
                    out.push(std::mem::take(&mut cur));
                }
                was_quoted = false;
            }
            c => cur.push(c),
        }
    }
    if quoted {
        return Err("a quote is not closed".into());
    }
    if !cur.is_empty() || was_quoted {
        out.push(cur);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------------------------

pub(crate) struct P<'a> {
    file: &'a str,
    issues: &'a mut Vec<Issue>,
}

impl P<'_> {
    fn err(&mut self, line: usize, msg: impl Into<String>) {
        self.issues.push(Issue { file: self.file.to_string(), line, error: true, msg: msg.into() });
    }
}

/// Lines of a file that hold something: (line number, indented, tokens).
fn lines<'a>(text: &'a str, p: &mut P) -> Vec<(usize, bool, Vec<String>)> {
    let mut v = vec![];
    for (i, raw) in text.lines().enumerate() {
        match tokens(raw) {
            Ok(t) if t.is_empty() => {}
            Ok(t) => v.push((i + 1, raw.starts_with(' ') || raw.starts_with('\t'), t)),
            Err(e) => p.err(i + 1, e),
        }
    }
    v
}

fn num<T: std::str::FromStr>(s: Option<&String>) -> Option<T> {
    s.and_then(|s| s.trim_start_matches('+').parse().ok())
}

pub(crate) fn parse_cast(file: &str, text: &str, issues: &mut Vec<Issue>) -> Vec<Cast> {
    let mut p = P { file, issues };
    let mut v = vec![];
    for (n, _, t) in lines(text, &mut p) {
        // id "Name" look voice colour
        if t.len() < 5 {
            p.err(n, "a cast line is: id \"Display name\" look voice #colour");
            continue;
        }
        let look = match t[2].split_once(':') {
            _ if t[2] == "player" => Look::Player,
            _ if t[2] == "none" => Look::None,
            Some(("ped", k)) => match k.parse() {
                Ok(k) => Look::Wears(crate::look::Look::from_u32(k)),
                Err(_) => {
                    p.err(n, format!("look \"{}\": ped:<number>", t[2]));
                    continue;
                }
            },
            Some(("cop", k)) => Look::Wears(crate::look::Look::Bobby(k.parse().unwrap_or(0))),
            Some(("person", k)) => match crate::look::CastId::by_name(k) {
                Some(c) => Look::Wears(crate::look::Look::Cast(c)),
                None => {
                    p.err(n, format!("look \"{}\": person:<{}>", t[2], crate::look::CastId::ALL.map(|c| c.name()).join("|")));
                    continue;
                }
            },
            _ => {
                p.err(n, format!("unknown look \"{}\" (player, none, ped:<n>, cop:<n>, person:<name>)", t[2]));
                continue;
            }
        };
        if v.iter().any(|c: &Cast| c.id == t[0]) {
            p.err(n, format!("\"{}\" is in the cast twice", t[0]));
        }
        v.push(Cast { id: t[0].clone(), name: t[1].clone(), look, voice: t[3].clone(), colour: t[4].clone(), line: n });
    }
    v
}

pub(crate) fn parse_words(file: &str, text: &str, issues: &mut Vec<Issue>) -> Vec<Word> {
    let mut p = P { file, issues };
    let mut v = vec![];
    for (n, _, t) in lines(text, &mut p) {
        // id "spelling" "meaning" "respelling" theme "hud,words" source
        if t.len() < 7 {
            p.err(n, "a word line is: id \"spelling\" \"meaning\" \"respelling\" theme \"hud words\" source");
            continue;
        }
        if v.iter().any(|w: &Word| w.id == t[0]) {
            p.err(n, format!("the word \"{}\" is listed twice", t[0]));
        }
        let hud = t[5].split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty() && s != "-").collect();
        v.push(Word { id: t[0].clone(), spelling: t[1].clone(), meaning: t[2].clone(), respell: t[3].clone(), theme: t[4].clone(), hud, source: t[6].clone(), line: n });
    }
    v
}

pub(crate) fn parse_rules(file: &str, text: &str, issues: &mut Vec<Issue>) -> Rules {
    let mut p = P { file, issues };
    let mut r = Rules::default();
    for (n, _, t) in lines(text, &mut p) {
        let list: Vec<String> = t.iter().skip(1).map(|s| s.to_lowercase()).collect();
        match t[0].as_str() {
            "ban-in-narration-and-hud" => r.ban_text.extend(list),
            "warn-anywhere" => r.warn_all.extend(list),
            other => p.err(n, format!("unknown rule \"{}\" (ban-in-narration-and-hud, warn-anywhere)", other)),
        }
    }
    r
}

/// A music cue as a scene gives it: `<cue>` or `<cue> hold` (the score is not faded when play
/// comes back: it plays on until a `music stop` or another cue). Returns the cue and the hold.
pub(crate) fn split_cue(s: &str) -> (&str, bool) {
    match s.strip_suffix(" hold") {
        Some(c) => (c, true),
        None => (s, false),
    }
}

pub(crate) fn parse_music(file: &str, text: &str, issues: &mut Vec<Issue>) -> Vec<Cue> {
    let mut p = P { file, issues };
    let mut v = vec![];
    for (n, _, t) in lines(text, &mut p) {
        if t.len() < 2 {
            p.err(n, "a music line is: cue \"file under assets/music\"");
            continue;
        }
        v.push(Cue { id: t[0].clone(), file: t[1].clone(), line: n });
    }
    v
}

fn parse_face(t: &[String], i: usize) -> Option<Face> {
    let w = t.get(i)?;
    Some(match w.as_str() {
        "place" => Face::Place,
        "away" => Face::Away,
        "bearing" => Face::Bearing(num(t.get(i + 1)).unwrap_or(0.0)),
        _ => Face::To(w.clone()),
    })
}

fn parse_pose(s: &str) -> Option<Pose> {
    match s {
        "stand" => Some(Pose::Stand),
        "sit" | "sit-bench" => Some(Pose::Sit),
        "lean" => Some(Pose::Lean),
        "sit-step" => Some(Pose::SitStep),
        "sit-bale" => Some(Pose::SitBale),
        "sit-seat" => Some(Pose::SitSeat),
        "sit-ground" => Some(Pose::SitGround),
        _ => None,
    }
}

fn parse_cond(t: &[String], p: &mut P, n: usize) -> Option<Cond> {
    let Some(w) = t.first() else {
        p.err(n, "`if` wants a flag (or !flag)");
        return None;
    };
    Some(match w.strip_prefix('!') {
        Some(f) => Cond::Not(f.to_string()),
        None => Cond::Flag(w.clone()),
    })
}

/// Effects separated by `;`.
pub(crate) fn parse_effects(t: &[String], p: &mut P, n: usize) -> Vec<Effect> {
    let mut v = vec![];
    for g in t.split(|w| w == ";") {
        if g.is_empty() {
            continue;
        }
        let a = |i: usize| g.get(i).cloned().unwrap_or_default();
        let e = match g[0].as_str() {
            "flag" if g.len() == 2 => Effect::Flag(a(1)),
            "unflag" if g.len() == 2 => Effect::Unflag(a(1)),
            "learn" if g.len() == 2 => Effect::Learn(a(1)),
            "hear" if g.len() == 2 => Effect::Hear(a(1)),
            "standing" if g.len() == 3 => Effect::Standing(a(1), num(g.get(2)).unwrap_or(0)),
            "item" if g.len() == 3 => Effect::Item(a(1), num(g.get(2)).unwrap_or(0)),
            "unlock" if g.len() == 2 => Effect::Unlock(a(1)),
            "cash" if g.len() == 2 => Effect::Cash(num(g.get(1)).unwrap_or(0)),
            "rep" if g.len() == 2 => Effect::Rep(num(g.get(1)).unwrap_or(0)),
            "music" if g.len() == 2 => Effect::Music(a(1)),
            "music" if g.len() == 3 && g[2] == "hold" => Effect::Music(format!("{} hold", g[1])),
            "goto" if g.len() == 2 => Effect::Goto(a(1)),
            "toast" if g.len() == 2 => Effect::Toast(a(1)),
            "clock" if g.len() == 2 => Effect::Clock(num(g.get(1)).unwrap_or(0.0)),
            "teleport" if g.len() == 2 => Effect::Teleport(a(1)),
            "put" if g.len() == 3 => Effect::Put(a(1), a(2)),
            "label" if g.len() == 4 => Effect::Label(a(1), a(2), num(g.get(3)).unwrap_or(4.0)),
            "park" if g.len() == 4 => Effect::Park(a(1), a(2), num(g.get(3)).unwrap_or(0.0)),
            "board" if g.len() == 2 => Effect::Board(a(1)),
            "play" if g.len() == 2 => Effect::Play(a(1)),
            "lead" if g.len() == 3 => Effect::Lead(a(1), a(2)),
            "burn" if (2..=4).contains(&g.len()) && (g.len() < 4 || g[3] == "low") => Effect::Burn(a(1), num(g.get(2)).unwrap_or(40.0), g.len() == 4),
            "gazette" if g.len() == 1 => Effect::Gazette,
            _ => {
                p.err(n, format!("cannot read the effect \"{}\" (flag, unflag, learn, hear, standing, item, unlock, cash, rep, music, goto, toast, clock, teleport, put, label, park, board, burn, gazette, play, lead: see docs/STORY_PIPELINE.md)", g.join(" ")));
                continue;
            }
        };
        v.push(e);
    }
    v
}

/// Reads `key value` options off the end of a line: `note "..."`, `if flag`, `then a; b`.
struct Tail {
    note: String,
    cond: Option<Cond>,
    then: Vec<Effect>,
    expr: Option<String>,
    gesture: Option<String>,
}

fn tail(t: &[String], p: &mut P, n: usize) -> Tail {
    let mut out = Tail { note: String::new(), cond: None, then: vec![], expr: None, gesture: None };
    let mut i = 0;
    while i < t.len() {
        match t[i].as_str() {
            "note" => {
                out.note = t.get(i + 1).cloned().unwrap_or_default();
                i += 2;
            }
            "if" => {
                out.cond = parse_cond(&t[i + 1..(i + 2).min(t.len())], p, n);
                i += 2;
            }
            "face" => {
                out.expr = t.get(i + 1).cloned();
                i += 2;
            }
            "gesture" => {
                out.gesture = t.get(i + 1).cloned();
                i += 2;
            }
            "then" => {
                out.then = parse_effects(&t[i + 1..], p, n);
                break;
            }
            w => {
                p.err(n, format!("unexpected \"{}\" (a line can end with: note \"...\", face <expression>, gesture <g>, if <flag>, then <effects>)", w));
                i += 1;
            }
        }
    }
    out
}

fn parse_stage(t: &[String], p: &mut P, n: usize) -> Option<StageDef> {
    if t.len() < 3 {
        p.err(n, "a stage is: stage <id> <verb> [arguments]");
        return None;
    }
    let a = |i: usize| t.get(i).cloned().unwrap_or_default();
    let want = |p: &mut P, k: usize, form: &str| {
        if t.len() < k {
            p.err(n, format!("`{}` is: stage <id> {}", t[2], form));
            false
        } else {
            true
        }
    };
    let verb = match t[2].as_str() {
        "go" if want(p, 4, "go <mark> [radius]") => Verb::Go { mark: a(3), r: num(t.get(4)).unwrap_or(4.0) },
        "drive" if want(p, 4, "drive <mark> [radius]") => Verb::Drive { mark: a(3), r: num(t.get(4)).unwrap_or(8.0) },
        "ride" if want(p, 5, "ride <vehicle> <mark> [radius]") => Verb::Ride { vehicle: a(3), mark: a(4), r: num(t.get(5)).unwrap_or(8.0) },
        "talk" if want(p, 5, "talk <cast> <dialogue>") => Verb::Talk { cast: a(3), dialogue: a(4) },
        "say" if want(p, 4, "say <dialogue>") => Verb::Say { dialogue: a(3) },
        "narrate" if want(p, 4, "narrate <dialogue>") => Verb::Narrate { dialogue: a(3) },
        "cut" if want(p, 4, "cut <timeline>") => Verb::Cut { cut: a(3) },
        "wait" if want(p, 4, "wait <seconds>") => Verb::Wait { secs: num(t.get(3)).unwrap_or(1.0) },
        "fetch" if want(p, 5, "fetch <item> <mark>") => Verb::Fetch { item: a(3), mark: a(4) },
        "deliver" if want(p, 5, "deliver <item> <mark>") => Verb::Deliver { item: a(3), mark: a(4) },
        "follow" if want(p, 5, "follow <cast> <mark>") => Verb::Follow { cast: a(3), mark: a(4) },
        "escape" => Verb::Escape,
        "fight" if want(p, 4, "fight <cast>[:brawler|boxer|big|coward]...") => Verb::Fight {
            who: t[3..].iter().map(|w| match w.split_once(':') {
                Some((c, st)) => (c.to_string(), st.to_string()),
                None => (w.clone(), "brawler".to_string()),
            }).collect(),
        },
        "bout" if want(p, 6, "bout <cast> <brawler|boxer|big|coward> <mark>") => Verb::Bout { cast: a(3), style: a(4), mark: a(5) },
        "chase" if want(p, 5, "chase <cars> <mark> [radius]") => Verb::Chase { cars: num(t.get(3)).unwrap_or(2), mark: a(4), r: num(t.get(5)).unwrap_or(10.0) },
        "passenger" if want(p, 6, "passenger <vehicle> <driver> <mark> [dialogue]") => Verb::Passenger { vehicle: a(3), driver: a(4), mark: a(5), dialogue: t.get(6).cloned() },
        "job" if want(p, 4, "job <kind> [seed]") => Verb::Job { kind: a(3), seed: num(t.get(4)).unwrap_or(1) },
        "work" => Verb::Work { n: num(t.get(3)).unwrap_or(1) },
        "goto" if want(p, 4, "goto <stage>") => Verb::Goto { stage: a(3) },
        "end" => Verb::End,
        "go" | "drive" | "ride" | "talk" | "say" | "narrate" | "cut" | "wait" | "fetch" | "deliver" | "follow" | "fight" | "bout" | "chase" | "passenger" | "job" | "goto" => return None,
        v => {
            p.err(n, format!("unknown verb \"{}\" (go drive ride talk say narrate cut wait fetch deliver follow escape fight bout chase passenger job work goto end)", v));
            return None;
        }
    };
    Some(StageDef { id: t[1].clone(), verb, text: String::new(), text_line: n, cond: None, start: vec![], then: vec![], act: None, line: n })
}

fn parse_shot(t: &[String], p: &mut P, n: usize) -> Option<Shot> {
    // shot <dur> <framing> on <a>[+<b>] [from <mark>] [lens mm] [height m] [angle deg] [push|pull|pan|rise x]
    if t.len() < 4 || t[2] != "on" {
        p.err(n, "a shot is: <t> shot <seconds> <framing> on <subject>[+<subject>] [from <mark>] [lens <mm>] [height <m>] [angle <deg>] [push|pull|pan|rise <amount>]");
        return None;
    }
    let mut s = Shot { dur: num(t.first()).unwrap_or(0.0), framing: t[1].clone(), on: t[3].split('+').map(|s| s.to_string()).collect(), from: None, lens: 35.0, height: -1.0, angle: 0.0, mv: CamMove::Still };
    if !FRAMINGS.iter().any(|f| f.0 == s.framing) {
        p.err(n, format!("unknown framing \"{}\" ({})", s.framing, FRAMINGS.iter().map(|f| f.0).collect::<Vec<_>>().join(" ")));
    }
    let mut i = 4;
    while i < t.len() {
        let v = t.get(i + 1);
        match t[i].as_str() {
            "from" => s.from = v.cloned(),
            "lens" => s.lens = num(v).unwrap_or(35.0),
            "height" => s.height = num(v).unwrap_or(-1.0),
            "angle" => s.angle = num(v).unwrap_or(0.0),
            "push" => s.mv = CamMove::Push(num(v).unwrap_or(1.0)),
            "pull" => s.mv = CamMove::Pull(num(v).unwrap_or(1.0)),
            "pan" => s.mv = CamMove::Pan(num(v).unwrap_or(10.0)),
            "rise" => s.mv = CamMove::Rise(num(v).unwrap_or(1.0)),
            w => p.err(n, format!("unexpected \"{}\" in a shot", w)),
        }
        i += 2;
    }
    if s.dur <= 0.0 {
        p.err(n, "a shot needs a length in seconds above 0");
    }
    Some(s)
}

fn parse_event(t: &[String], p: &mut P, n: usize) -> Option<CutEv> {
    let Some(time) = t.first().and_then(|s| s.parse::<f32>().ok()) else {
        p.err(n, "a timeline line starts with its time in seconds: `2.5 line gate1`");
        return None;
    };
    let a = |i: usize| t.get(i).cloned().unwrap_or_default();
    let kw = a(1);
    let ev = match kw.as_str() {
        "shot" => Ev::Shot(parse_shot(&t[2..], p, n)?),
        "move" if t.len() >= 5 && t[3] == "to" => {
            let speed = match t.get(5).map(|s| s.as_str()) {
                Some("run") => 4.6,
                Some("stroll") => 1.0,
                _ => 1.45,
            };
            Ev::Move { cast: a(2), mark: a(4), speed }
        }
        // an expression's name after `face` is the face he pulls, anything else where he turns to
        "face" if t.len() >= 4 && EXPRESSIONS.contains(&t[3].as_str()) => Ev::Expr { cast: a(2), expr: a(3) },
        "face" if t.len() >= 4 => Ev::Face { cast: a(2), face: parse_face(t, 3)? },
        "hand" if t.len() >= 4 => Ev::Hand { cast: a(2), pose: a(3), side: a(4) },
        "look" if t.len() >= 4 => Ev::Look { cast: a(2), at: a(3) },
        "pose" if t.len() >= 4 => match parse_pose(&t[3]) {
            Some(pose) => Ev::Pose { cast: a(2), pose },
            None => {
                p.err(n, "pose is stand, sit, lean, sit-step, sit-bale, sit-seat or sit-ground");
                return None;
            }
        },
        "gesture" if t.len() >= 4 => Ev::Gesture { cast: a(2), gesture: a(3) },
        "line" if t.len() >= 3 => Ev::Line { key: a(2) },
        "sound" if t.len() >= 3 => Ev::Sound { name: a(2) },
        "music" if t.len() >= 3 => Ev::Music { cue: if t.get(3).is_some_and(|h| h == "hold") { format!("{} hold", t[2]) } else { a(2) } },
        "fade" if t.len() >= 4 && (t[2] == "in" || t[2] == "out") => Ev::Fade { out: t[2] == "out", secs: num(t.get(3)).unwrap_or(1.0) },
        "title" | "paper" if t.len() >= 4 => {
            let (b, secs) = if t.len() >= 5 { (a(3), num(t.get(4)).unwrap_or(3.0)) } else { (String::new(), num(t.get(3)).unwrap_or(3.0)) };
            Ev::Title { a: a(2), b, secs, paper: t[1] == "paper" }
        }
        "gazette" if t.len() == 4 => Ev::Gazette { n: t[2].parse().unwrap_or(0), secs: num(t.get(3)).unwrap_or(0.0) },
        "answer" if t.len() == 3 => Ev::Answer { n: t[2].parse().unwrap_or(0) },
        "drive" if t.len() >= 6 => {
            let from = (t[3] == "from").then(|| a(4));
            let k = if from.is_some() { 5 } else { 3 };
            let secs = num(t.get(k + 2)).unwrap_or(0.0);
            if t.get(k).map(|s| s.as_str()) != Some("to") || t.len() < k + 3 || secs <= 0.0 || t.len() > k + 4 || (t.len() == k + 4 && t[k + 3] != "on") {
                p.err(n, "drive <vehicle> [from <mark>] to <mark> <secs> [on]");
                return None;
            }
            Ev::Drive { vehicle: a(2), from, to: a(k + 1), secs, on: t.len() == k + 4 }
        }
        "door" if t.len() == 4 && (t[3] == "open" || t[3] == "shut") => Ev::Door { vehicle: a(2), open: t[3] == "open" },
        "ramp" if t.len() == 4 && (t[3] == "down" || t[3] == "up") => Ev::Ramp { vehicle: a(2), down: t[3] == "down" },
        "do" => Ev::Do(parse_effects(&t[2..], p, n)),
        "end" => Ev::End,
        _ => {
            p.err(n, format!("cannot read the timeline line \"{}\" (shot move face pose gesture hand look line sound music fade title paper gazette answer drive door ramp do end)", t[1..].join(" ")));
            return None;
        }
    };
    Some(CutEv { t: time, ev, line: n })
}

enum Block {
    None,
    Stage,
    Dialogue,
    Cut,
}

pub(crate) fn parse_scene(file: &str, text: &str, issues: &mut Vec<Issue>) -> Scene {
    let mut p = P { file, issues };
    let mut s = Scene { file: file.to_string(), hour: None, ..Default::default() };
    let mut block = Block::None;
    for (n, indented, t) in lines(text, &mut p) {
        let a = |i: usize| t.get(i).cloned().unwrap_or_default();
        if indented {
            indented_line(&mut s, &block, &t, &mut p, n);
            continue;
        }
        block = Block::None;
        match t[0].as_str() {
            "scene" => {
                s.id = a(1);
                s.line = n;
            }
            "title" => {
                s.title = a(1);
                s.title_line = n;
            }
            "act" => s.act = num(t.get(1)).unwrap_or(0),
            "beat" => s.beat = num(t.get(1)).unwrap_or(0),
            "draft" => s.draft = true,
            "errand" => s.errand = true,
            "barks" => s.barks = true,
            "hours" => s.hours = num(t.get(1)).zip(num(t.get(2))),
            "needs" => {
                for w in &t[1..] {
                    let need = match w.strip_prefix("flag:") {
                        Some(f) => Need::Flag(f.to_string()),
                        None => Need::Scene(w.clone()),
                    };
                    s.needs.push((need, n));
                }
            }
            "time" => s.hour = num(t.get(1)),
            "play" if t.len() == 2 => s.play = Some((a(1), n)),
            "music" => s.music = Some(if t.get(2).is_some_and(|h| h == "hold") { format!("{} hold", a(1)) } else { a(1) }),
            "start" => {
                s.start = Some(match t.get(2).map(|s| s.as_str()) {
                    Some("teleport") => Start::Teleport(a(1)),
                    _ => Start::At(a(1)),
                })
            }
            "place" if t.len() >= 3 => {
                let fallback = if a(3) == "fallback" { t.get(4).cloned() } else { None };
                s.places.push(PlaceRef { alias: a(1), name: a(2), fallback, line: n });
            }
            "mark" if t.len() >= 6 => {
                if let Some(m) = parse_mark(&t, &mut p, n) {
                    s.marks.push(m);
                }
            }
            "cast" if t.len() >= 4 && t[2] == "at" => s.cast.push(parse_placement(&t, &mut p, n)),
            "vehicle" if t.len() >= 5 && t[3] == "at" => s.vehicles.push(parse_vehicle(&t, &mut p, n)),
            "clear" if t.len() >= 3 => {
                let traps = match t.get(3).map(|w| w.as_str()) {
                    None => false,
                    Some("traps") => true,
                    Some(_) => {
                        p.err(n, "clear is `clear <mark> <radius>` or `clear <mark> <radius> traps`");
                        false
                    }
                };
                s.clear.push((a(1), num(t.get(2)).unwrap_or(0.0), traps, n))
            }
            "backdrop" if t.len() == 2 => s.backdrop = Some((a(1), n)),
            "prop" if t.len() >= 5 && t[3] == "at" => {
                let face = if a(5) == "face" { parse_face(&t, 6).unwrap_or(Face::Place) } else { Face::Place };
                s.props.push(PropDef { id: a(1), kind: a(2), mark: a(4), face, line: n });
            }
            "stage" => {
                if let Some(st) = parse_stage(&t, &mut p, n) {
                    s.stages.push(st);
                    block = Block::Stage;
                }
            }
            "dialogue" if t.len() >= 2 => {
                s.dialogues.push(Dialogue { id: a(1), items: vec![], line: n });
                block = Block::Dialogue;
            }
            "cut" if t.len() >= 2 => {
                s.cuts.push(Cut { id: a(1), letterbox: true, events: vec![], end: -1.0, line: n });
                block = Block::Cut;
            }
            "done" => s.done.extend(parse_effects(&t[1..], &mut p, n)),
            w => p.err(n, format!("cannot read \"{}\" here (scene title act beat draft needs time music start place mark cast vehicle prop stage dialogue cut done)", w)),
        }
    }
    if s.id.is_empty() {
        p.err(1, "the file has no `scene <id>` line");
    }
    s
}

/// An indented line: one of the stage, dialogue or cut above it (`block`).
fn indented_line(s: &mut Scene, block: &Block, t: &[String], p: &mut P, n: usize) {
    let a = |i: usize| t.get(i).cloned().unwrap_or_default();
    match block {
        Block::None => p.err(n, "an indented line belongs to a stage, dialogue or cut above it"),
        Block::Stage => {
            let st = s.stages.last_mut().unwrap();
            match t[0].as_str() {
                "text" => {
                    st.text = a(1);
                    st.text_line = n;
                }
                "if" => st.cond = parse_cond(&t[1..], p, n),
                "then" => st.then.extend(parse_effects(&t[1..], p, n)),
                "start" => st.start.extend(parse_effects(&t[1..], p, n)),
                "act" if t.len() == 3 => st.act = Some((a(1), a(2), n)),
                "act" => p.err(n, "an act line is: act <action> <mark>"),
                w => p.err(n, format!("unknown stage line \"{}\" (text, if, start, then, act)", w)),
            }
        }
        Block::Dialogue => {
            let d = s.dialogues.last_mut().unwrap();
            match t[0].as_str() {
                "say" if t.len() >= 4 => {
                    let tl = tail(&t[4..], p, n);
                    d.items.push(DItem::Line(Line { key: a(1), speaker: a(2), text: a(3), note: tl.note, cond: tl.cond, then: tl.then, expr: tl.expr, gesture: tl.gesture, line: n }));
                }
                "choose" if t.len() >= 2 => d.items.push(DItem::Choose { key: a(1), options: vec![], line: n }),
                "option" if t.len() >= 3 => {
                    let tl = tail(&t[3..], p, n);
                    match d.items.last_mut() {
                        Some(DItem::Choose { options, .. }) => options.push(Opt { key: a(1), label: a(2), then: tl.then, line: n }),
                        _ => p.err(n, "an option belongs straight after a `choose` line (or another option)"),
                    }
                }
                _ => p.err(n, "a dialogue line is: say <key> <speaker> \"text\" [note \"...\"] [if <flag>] [then <effects>], or choose <key> followed by option <key> \"label\" [then <effects>] lines"),
            }
        }
        Block::Cut => {
            let c = s.cuts.last_mut().unwrap();
            if t[0] == "letterbox" {
                c.letterbox = a(1) != "off";
            } else if let Some(e) = parse_event(&t, p, n) {
                if e.ev == Ev::End {
                    c.end = e.t;
                }
                c.events.push(e);
            }
        }
    }
}

/// `mark <id> <place> front|centre <a> <b>`: None (and an error) for an unknown frame.
fn parse_mark(t: &[String], p: &mut P, n: usize) -> Option<Mark> {
    let a = |i: usize| t.get(i).cloned().unwrap_or_default();
    let frame = match t[3].as_str() {
        "front" => Frame::Front,
        "centre" | "center" => Frame::Centre,
        w => {
            p.err(n, format!("a mark's frame is front or centre, not \"{}\"", w));
            return None;
        }
    };
    Some(Mark { id: a(1), place: a(2), frame, a: num(t.get(4)).unwrap_or(0.0), b: num(t.get(5)).unwrap_or(0.0), line: n })
}

/// `cast <who> at <mark> [face ...] [pose ...] [gesture ...] [hand ...] [on <vehicle>]`.
fn parse_placement(t: &[String], p: &mut P, n: usize) -> Placement {
    let a = |i: usize| t.get(i).cloned().unwrap_or_default();
    let mut pl = Placement { cast: a(1), mark: a(3), face: Face::Place, pose: Pose::Stand, gesture: "none".into(), expr: "neutral".into(), hand: "auto".into(), on: None, line: n };
    let mut i = 4;
    while i < t.len() {
        match t[i].as_str() {
            "face" if EXPRESSIONS.contains(&a(i + 1).as_str()) => {
                pl.expr = a(i + 1);
                i += 2;
            }
            "face" => {
                pl.face = parse_face(&t, i + 1).unwrap_or(Face::Place);
                i += if matches!(pl.face, Face::Bearing(_)) { 3 } else { 2 };
            }
            "hand" => {
                pl.hand = a(i + 1);
                i += 2;
            }
            "pose" => {
                match parse_pose(&a(i + 1)) {
                    Some(q) => pl.pose = q,
                    None => p.err(n, "pose is stand, sit, lean, sit-step, sit-bale, sit-seat or sit-ground"),
                }
                i += 2;
            }
            "gesture" => {
                pl.gesture = a(i + 1);
                i += 2;
            }
            "on" => {
                pl.on = Some(a(i + 1));
                i += 2;
            }
            w => {
                p.err(n, format!("unexpected \"{}\" in a cast line (face, pose, gesture, hand, on)", w));
                i += 1;
            }
        }
    }
    pl
}

/// `vehicle <id> <kind> at <mark> [face ...] [colour|coat <n>] [unhitched]`.
fn parse_vehicle(t: &[String], p: &mut P, n: usize) -> VehicleDef {
    let a = |i: usize| t.get(i).cloned().unwrap_or_default();
    let mut v = VehicleDef { id: a(1), kind: a(2), mark: a(4), face: Face::Place, colour: 0, unhitched: false, line: n };
    let mut i = 5;
    while i < t.len() {
        match t[i].as_str() {
            "face" => {
                v.face = parse_face(&t, i + 1).unwrap_or(Face::Place);
                i += if matches!(v.face, Face::Bearing(_)) { 3 } else { 2 };
            }
            "colour" | "coat" => {
                v.colour = num(t.get(i + 1)).unwrap_or(0);
                i += 2;
            }
            "unhitched" => {
                if v.kind != "trap" {
                    p.err(n, format!("unhitched: only a trap has shafts to stand empty, not a {}", v.kind));
                }
                v.unhitched = true;
                i += 1;
            }
            w => {
                p.err(n, format!("unexpected \"{}\" in a vehicle line (face, colour, unhitched)", w));
                i += 1;
            }
        }
    }
    v
}

/// The story files as compiled into the game (a build picks up any edit to them).
pub mod embedded {
    pub(crate) const CAST: &str = include_str!("../../../story/cast.txt");
    pub(crate) const WORDS: &str = include_str!("../../../story/words.txt");
    pub(crate) const RULES: &str = include_str!("../../../story/rules.txt");
    pub const MUSIC: &str = include_str!("../../../story/music.txt");
    /// Every scene file, in the order they are played. A new scene file is added here (the
    /// checker fails if a file in `story/scenes/` is missing from this list).
    pub(crate) const SCENES: &[(&str, &str)] = &[
        ("story/scenes/01-out.txt", include_str!("../../../story/scenes/01-out.txt")),
        ("story/scenes/02-the-green.txt", include_str!("../../../story/scenes/02-the-green.txt")),
        ("story/scenes/03-graft.txt", include_str!("../../../story/scenes/03-graft.txt")),
        ("story/scenes/04-the-old-man.txt", include_str!("../../../story/scenes/04-the-old-man.txt")),
        // the week before the fair (director/days.rs): the errands of its days, and the regulars at the boards
        ("story/scenes/days-chores.txt", include_str!("../../../story/scenes/days-chores.txt")),
        ("story/scenes/days-tue.txt", include_str!("../../../story/scenes/days-tue.txt")),
        ("story/scenes/days-wed.txt", include_str!("../../../story/scenes/days-wed.txt")),
        ("story/scenes/days-thu.txt", include_str!("../../../story/scenes/days-thu.txt")),
        ("story/scenes/days-neighbours.txt", include_str!("../../../story/scenes/days-neighbours.txt")),
        // (the small hours: the narrator's line when he wakes after nodding off)
        ("story/scenes/days-night.txt", include_str!("../../../story/scenes/days-night.txt")),
        ("story/scenes/05-crossing-over.txt", include_str!("../../../story/scenes/05-crossing-over.txt")),
        ("story/scenes/06-market-day.txt", include_str!("../../../story/scenes/06-market-day.txt")),
        ("story/scenes/06-the-horse-fair.txt", include_str!("../../../story/scenes/06-the-horse-fair.txt")),
        ("story/scenes/07-the-approach.txt", include_str!("../../../story/scenes/07-the-approach.txt")),
        ("story/scenes/08-the-ordeal.txt", include_str!("../../../story/scenes/08-the-ordeal.txt")),
        ("story/scenes/09-the-exchange.txt", include_str!("../../../story/scenes/09-the-exchange.txt")),
        ("story/scenes/09-the-horsebox.txt", include_str!("../../../story/scenes/09-the-horsebox.txt")),
        ("story/scenes/10-the-warehouse.txt", include_str!("../../../story/scenes/10-the-warehouse.txt")),
        ("story/scenes/11-the-road-back.txt", include_str!("../../../story/scenes/11-the-road-back.txt")),
        ("story/scenes/11-the-viaduct.txt", include_str!("../../../story/scenes/11-the-viaduct.txt")),
        ("story/scenes/12-home.txt", include_str!("../../../story/scenes/12-home.txt")),
        ("story/scenes/12-the-papers.txt", include_str!("../../../story/scenes/12-the-papers.txt")),
        // after the story: old Abraham's tale by the fire (an easter egg)
        ("story/scenes/tent-tale.txt", include_str!("../../../story/scenes/tent-tale.txt")),
        // the lads on the recs (scramblers.rs): lines said in passing, never played as a scene
        ("story/scenes/scramblers.txt", include_str!("../../../story/scenes/scramblers.txt")),
        // riding along beside somebody else's driver (ride.rs): their greetings, never played as a scene
        ("story/scenes/ride-along.txt", include_str!("../../../story/scenes/ride-along.txt")),
        // the man by Hartwell's Yard (eggs/yardman.rs): one line said in passing
        ("story/scenes/eggs.txt", include_str!("../../../story/scenes/eggs.txt")),
        // the pair behind the pub (eggs/arcade.rs): their lines said in passing
        ("story/scenes/arcade.txt", include_str!("../../../story/scenes/arcade.txt")),
        // the PA at the derby on The Green (derby.rs): its lines said in passing
        ("story/scenes/derby.txt", include_str!("../../../story/scenes/derby.txt")),
    ];
}

/// Reads a whole story from file texts. `scenes` are (path, text) in playing order.
pub(crate) fn parse_story(cast: &str, words: &str, rules: &str, music: &str, scenes: &[(&str, &str)]) -> Story {
    let mut issues = vec![];
    let cast = parse_cast("story/cast.txt", cast, &mut issues);
    let words = parse_words("story/words.txt", words, &mut issues);
    let rules = parse_rules("story/rules.txt", rules, &mut issues);
    let music = parse_music("story/music.txt", music, &mut issues);
    let scenes = scenes.iter().map(|(f, t)| parse_scene(f, t, &mut issues)).collect();
    Story { cast, words, rules, music, scenes, issues }
}

/// The story compiled into this build, read once.
pub fn story() -> &'static Story {
    static S: std::sync::OnceLock<Story> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        use embedded::*;
        parse_story(CAST, WORDS, RULES, MUSIC, SCENES)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(text: &str) -> (Scene, Vec<Issue>) {
        let mut issues = vec![];
        let s = parse_scene("story/scenes/01-a.txt", text, &mut issues);
        (s, issues)
    }

    fn clean(text: &str) -> Scene {
        let (s, issues) = scene(text);
        assert!(issues.is_empty(), "{:?}", issues);
        s
    }

    fn s_(x: &str) -> String {
        x.to_string()
    }

    /// Every word of the scene header and of the places, marks, cast, vehicles and props reads
    /// into the field it names.
    #[test]
    fn a_scene_header_reads_into_its_fields() {
        let s = clean(
            r#"scene 01-a
title "The Title"
act 2
beat 3
draft
errand
barks
hours 9 17.5
needs 00-z flag:seen
time 21.5
play abraham
music out hold
start gate teleport
place green "The Green" fallback "Market"
place yard "Yard"
mark gate green front 1.5 -2
mark wagon green center -20 16
cast abraham at wagon face bearing 90 pose sit-bale hand fist gesture nod
cast sophi at gate face warm face away on trap
vehicle trap trap at gate face bearing 45 colour 3
vehicle van van at wagon face gate coat 2
clear gate 30 traps
clear wagon 12
backdrop gate
prop bale1 bale at gate face away
prop bin1 bin at wagon
"#,
        );
        assert_eq!((s.id.as_str(), s.line, s.title.as_str(), s.title_line), ("01-a", 1, "The Title", 2));
        assert_eq!((s.act, s.beat, s.draft, s.errand, s.barks), (2, 3, true, true, true));
        assert_eq!(s.hours, Some((9.0, 17.5)));
        assert_eq!(s.needs, vec![(Need::Scene(s_("00-z")), 9), (Need::Flag(s_("seen")), 9)]);
        assert_eq!(s.hour, Some(21.5));
        assert_eq!(s.play, Some((s_("abraham"), 11)));
        assert_eq!(s.me(), "abraham");
        assert_eq!(s.music.as_deref(), Some("out hold"));
        assert_eq!(s.start, Some(Start::Teleport(s_("gate"))));
        let pl = &s.places[0];
        assert_eq!((pl.alias.as_str(), pl.name.as_str(), pl.fallback.as_deref(), pl.line), ("green", "The Green", Some("Market"), 14));
        assert_eq!(s.places[1].fallback, None);
        let m = s.mark("gate").unwrap();
        assert_eq!((m.place.as_str(), m.frame, m.a, m.b), ("green", Frame::Front, 1.5, -2.0));
        let m = s.mark("wagon").unwrap();
        assert_eq!((m.frame, m.a, m.b, m.line), (Frame::Centre, -20.0, 16.0, 17));
        let a = &s.cast[0];
        assert_eq!((a.cast.as_str(), a.mark.as_str(), &a.face, a.pose), ("abraham", "wagon", &Face::Bearing(90.0), Pose::SitBale));
        assert_eq!((a.hand.as_str(), a.gesture.as_str(), a.expr.as_str(), a.on.as_deref()), ("fist", "nod", "neutral", None));
        let b = &s.cast[1];
        assert_eq!((b.expr.as_str(), &b.face, b.pose, b.hand.as_str(), b.gesture.as_str(), b.on.as_deref()), ("warm", &Face::Away, Pose::Stand, "auto", "none", Some("trap")));
        let v = &s.vehicles[0];
        assert_eq!((v.id.as_str(), v.kind.as_str(), v.mark.as_str(), &v.face, v.colour), ("trap", "trap", "gate", &Face::Bearing(45.0), 3));
        let v = &s.vehicles[1];
        assert_eq!((&v.face, v.colour), (&Face::To(s_("gate")), 2));
        assert_eq!(s.clear, vec![(s_("gate"), 30.0, true, 22), (s_("wagon"), 12.0, false, 23)]);
        assert_eq!(s.backdrop, Some((s_("gate"), 24)));
        assert_eq!((s.props[0].kind.as_str(), &s.props[0].face), ("bale", &Face::Away));
        assert_eq!((s.props[1].mark.as_str(), &s.props[1].face), ("wagon", &Face::Place));
        // and the plain `start` is the one only a jump teleports to
        assert_eq!(clean("scene x\nstart gate\nmusic out").start, Some(Start::At(s_("gate"))));
    }

    /// Every effect word reads into its effect, with its arguments and their defaults.
    #[test]
    fn every_effect_reads_into_its_effect() {
        let s = clean(
            r#"scene 01-a
stage s end
  then flag a; unflag b; learn gry; hear yog; standing estate -2; item rope 3; unlock trap; cash +40; rep -1; music out; music out hold; goto s; toast "Well done"; clock 2.5; teleport gate; put abraham gate; label gry abraham 6; park trap gate 90; board bus; play sophi; lead cob box; burn trap; burn gate 20; burn fire 30 low; gazette
  start flag c
done flag d; cash 5
"#,
        );
        let st = &s.stages[0];
        assert_eq!(
            st.then,
            vec![
                Effect::Flag(s_("a")),
                Effect::Unflag(s_("b")),
                Effect::Learn(s_("gry")),
                Effect::Hear(s_("yog")),
                Effect::Standing(s_("estate"), -2),
                Effect::Item(s_("rope"), 3),
                Effect::Unlock(s_("trap")),
                Effect::Cash(40),
                Effect::Rep(-1),
                Effect::Music(s_("out")),
                Effect::Music(s_("out hold")),
                Effect::Goto(s_("s")),
                Effect::Toast(s_("Well done")),
                Effect::Clock(2.5),
                Effect::Teleport(s_("gate")),
                Effect::Put(s_("abraham"), s_("gate")),
                Effect::Label(s_("gry"), s_("abraham"), 6.0),
                Effect::Park(s_("trap"), s_("gate"), 90.0),
                Effect::Board(s_("bus")),
                Effect::Play(s_("sophi")),
                Effect::Lead(s_("cob"), s_("box")),
                Effect::Burn(s_("trap"), 40.0, false),
                Effect::Burn(s_("gate"), 20.0, false),
                Effect::Burn(s_("fire"), 30.0, true),
                Effect::Gazette,
            ]
        );
        assert_eq!(st.start, vec![Effect::Flag(s_("c"))]);
        assert_eq!(s.done, vec![Effect::Flag(s_("d")), Effect::Cash(5)]);
    }

    /// Every stage verb reads into its verb, with its arguments and their defaults.
    #[test]
    fn every_stage_verb_reads_into_its_verb() {
        let s = clean(
            r#"scene 01-a
stage a go gate
stage b go gate 2
stage c drive gate
stage d ride trap gate 5
stage e talk abraham hello
stage f say hello
stage g narrate hello
stage h cut look
stage i wait 2.5
stage j fetch rope gate
stage k deliver rope gate
stage l follow abraham gate
stage m escape
stage n fight abraham lad_one:boxer
stage o bout abraham big gate
stage p chase 3 gate
stage q passenger bus abraham gate ride
stage r job gry 4
stage s work 2
stage t goto a
stage u end
  text "Get {gry}"
  if !told
"#,
        );
        let v: Vec<&Verb> = s.stages.iter().map(|st| &st.verb).collect();
        assert_eq!(
            v,
            vec![
                &Verb::Go { mark: s_("gate"), r: 4.0 },
                &Verb::Go { mark: s_("gate"), r: 2.0 },
                &Verb::Drive { mark: s_("gate"), r: 8.0 },
                &Verb::Ride { vehicle: s_("trap"), mark: s_("gate"), r: 5.0 },
                &Verb::Talk { cast: s_("abraham"), dialogue: s_("hello") },
                &Verb::Say { dialogue: s_("hello") },
                &Verb::Narrate { dialogue: s_("hello") },
                &Verb::Cut { cut: s_("look") },
                &Verb::Wait { secs: 2.5 },
                &Verb::Fetch { item: s_("rope"), mark: s_("gate") },
                &Verb::Deliver { item: s_("rope"), mark: s_("gate") },
                &Verb::Follow { cast: s_("abraham"), mark: s_("gate") },
                &Verb::Escape,
                &Verb::Fight { who: vec![(s_("abraham"), s_("brawler")), (s_("lad_one"), s_("boxer"))] },
                &Verb::Bout { cast: s_("abraham"), style: s_("big"), mark: s_("gate") },
                &Verb::Chase { cars: 3, mark: s_("gate"), r: 10.0 },
                &Verb::Passenger { vehicle: s_("bus"), driver: s_("abraham"), mark: s_("gate"), dialogue: Some(s_("ride")) },
                &Verb::Job { kind: s_("gry"), seed: 4 },
                &Verb::Work { n: 2 },
                &Verb::Goto { stage: s_("a") },
                &Verb::End,
            ]
        );
        // each stage keeps its line, and each verb's name is the word it is written with
        let names = ["go", "go", "drive", "ride", "talk", "say", "narrate", "cut", "wait", "fetch", "deliver", "follow", "escape", "fight", "bout", "chase", "passenger", "job", "work", "goto", "end"];
        for (i, st) in s.stages.iter().enumerate() {
            assert_eq!((st.line, st.verb.name()), (i + 2, names[i]));
        }
        let u = s.stages.last().unwrap();
        assert_eq!((u.text.as_str(), u.text_line, &u.cond), ("Get {gry}", 23, &Some(Cond::Not(s_("told")))));
    }

    /// Dialogue lines, choices and their options, and every timeline event, read in full.
    #[test]
    fn dialogues_and_every_timeline_event_read_in_full() {
        let s = clean(
            r#"scene 01-a
dialogue hello
  say h1 abraham "Now then." note "dry" face wary gesture nod if told then flag a
  choose pick
    option yes "Tell him" then flag told; cash 1
    option no "Say nothing"
cut look
  letterbox off
  0 shot 2 wide on abraham+wagon from gate lens 50 height 1.6 angle 30 push 2
  2 shot 1 close on abraham pull 0.5
  3 shot 1 medium on gate pan 20
  4 shot 1 full on gate rise 3
  0 move abraham to gate run
  0 move abraham to gate
  0 face abraham warm
  0 face abraham bearing 90
  0 face abraham gate
  0 hand abraham fist left
  0 hand abraham open
  0 look abraham gate
  0 pose abraham sit-bale
  0 gesture abraham nod
  0.5 line h1
  0.5 sound whistle
  0.5 music out hold
  1 fade out 0.5
  1 title "Big" "Small" 2
  1 paper "Headline" 4
  1 gazette 2 3
  1 answer 2
  1 drive trap from gate to wagon 3 on
  1 drive trap to wagon 2
  1 door trap open
  1.5 do flag x; cash 5
  5 end
"#,
        );
        let d = s.dialogue("hello").unwrap();
        let DItem::Line(l) = &d.items[0] else { panic!("{:?}", d.items[0]) };
        assert_eq!((l.key.as_str(), l.speaker.as_str(), l.text.as_str(), l.note.as_str(), l.line), ("h1", "abraham", "Now then.", "dry", 3));
        assert_eq!((l.expr.as_deref(), l.gesture.as_deref(), &l.cond, &l.then), (Some("wary"), Some("nod"), &Some(Cond::Flag(s_("told"))), &vec![Effect::Flag(s_("a"))]));
        let DItem::Choose { key, options, line } = &d.items[1] else { panic!("{:?}", d.items[1]) };
        assert_eq!((key.as_str(), *line, options.len()), ("pick", 4, 2));
        assert_eq!((options[0].key.as_str(), options[0].label.as_str(), &options[0].then), ("yes", "Tell him", &vec![Effect::Flag(s_("told")), Effect::Cash(1)]));
        assert!(options[1].then.is_empty());
        assert_eq!(s.take_id("h1"), "01-a.h1");
        assert_eq!(s.line_by_key("h1").unwrap().line, 3);

        let c = s.cut("look").unwrap();
        assert!(!c.letterbox);
        assert_eq!(c.end, 5.0);
        let shot = |dur, framing: &str, on: &[&str], from: Option<&str>, lens, height, angle, mv| Ev::Shot(Shot { dur, framing: s_(framing), on: on.iter().map(|x| s_(x)).collect(), from: from.map(s_), lens, height, angle, mv });
        let want = vec![
            (0.0, shot(2.0, "wide", &["abraham", "wagon"], Some("gate"), 50.0, 1.6, 30.0, CamMove::Push(2.0))),
            (2.0, shot(1.0, "close", &["abraham"], None, 35.0, -1.0, 0.0, CamMove::Pull(0.5))),
            (3.0, shot(1.0, "medium", &["gate"], None, 35.0, -1.0, 0.0, CamMove::Pan(20.0))),
            (4.0, shot(1.0, "full", &["gate"], None, 35.0, -1.0, 0.0, CamMove::Rise(3.0))),
            (0.0, Ev::Move { cast: s_("abraham"), mark: s_("gate"), speed: 4.6 }),
            (0.0, Ev::Move { cast: s_("abraham"), mark: s_("gate"), speed: 1.45 }),
            (0.0, Ev::Expr { cast: s_("abraham"), expr: s_("warm") }),
            (0.0, Ev::Face { cast: s_("abraham"), face: Face::Bearing(90.0) }),
            (0.0, Ev::Face { cast: s_("abraham"), face: Face::To(s_("gate")) }),
            (0.0, Ev::Hand { cast: s_("abraham"), pose: s_("fist"), side: s_("left") }),
            (0.0, Ev::Hand { cast: s_("abraham"), pose: s_("open"), side: s_("") }),
            (0.0, Ev::Look { cast: s_("abraham"), at: s_("gate") }),
            (0.0, Ev::Pose { cast: s_("abraham"), pose: Pose::SitBale }),
            (0.0, Ev::Gesture { cast: s_("abraham"), gesture: s_("nod") }),
            (0.5, Ev::Line { key: s_("h1") }),
            (0.5, Ev::Sound { name: s_("whistle") }),
            (0.5, Ev::Music { cue: s_("out hold") }),
            (1.0, Ev::Fade { out: true, secs: 0.5 }),
            (1.0, Ev::Title { a: s_("Big"), b: s_("Small"), secs: 2.0, paper: false }),
            (1.0, Ev::Title { a: s_("Headline"), b: s_(""), secs: 4.0, paper: true }),
            (1.0, Ev::Gazette { n: 2, secs: 3.0 }),
            (1.0, Ev::Answer { n: 2 }),
            (1.0, Ev::Drive { vehicle: s_("trap"), from: Some(s_("gate")), to: s_("wagon"), secs: 3.0, on: true }),
            (1.0, Ev::Drive { vehicle: s_("trap"), from: None, to: s_("wagon"), secs: 2.0, on: false }),
            (1.0, Ev::Door { vehicle: s_("trap"), open: true }),
            (1.5, Ev::Do(vec![Effect::Flag(s_("x")), Effect::Cash(5)])),
            (5.0, Ev::End),
        ];
        let got: Vec<(f32, Ev)> = c.events.iter().map(|e| (e.t, e.ev.clone())).collect();
        assert_eq!(got, want);
        // each event keeps its own line
        assert!(c.events.iter().enumerate().all(|(i, e)| e.line == 9 + i));
    }

    /// The cast, words, rules and music files read into their lists.
    #[test]
    fn the_cast_words_rules_and_music_files_read() {
        let s = parse_story(
            "ladjo \"Ladjo\" player ladjo #e8c070\nsophi \"Sophi\" person:sophi me #ff0000\nbobby \"Bobby\" cop:1 me #00ff00\nlad \"Lad\" ped:24 me #0000ff\nnarrator \"N\" none me #ffffff\n",
            "# a comment\ngry \"gry\" \"horse\" \"GRY\" animals \"Horse, Cob,-\" lav\n",
            "ban-in-narration-and-hud Bad worse\nwarn-anywhere Fortune\n",
            "out \"x/out.opus\"\n",
            &[],
        );
        assert!(s.issues.is_empty(), "{:?}", s.issues);
        let looks: Vec<&Look> = s.cast.iter().map(|c| &c.look).collect();
        use crate::look::{CastId, Look as L};
        assert_eq!(looks, vec![&Look::Player, &Look::Wears(L::Cast(CastId::Sophi)), &Look::Wears(L::Bobby(1)), &Look::Wears(L::from_u32(24)), &Look::None]);
        let k = s.cast("sophi").unwrap();
        assert_eq!((k.name.as_str(), k.voice.as_str(), k.colour.as_str(), k.line), ("Sophi", "me", "#ff0000", 2));
        let w = s.word("gry").unwrap();
        assert_eq!((w.spelling.as_str(), w.meaning.as_str(), w.respell.as_str(), w.theme.as_str(), w.source.as_str(), w.line), ("gry", "horse", "GRY", "animals", "lav", 2));
        assert_eq!(w.hud, vec!["horse", "cob"]);
        assert_eq!(s.rules.ban_text, vec!["bad", "worse"]);
        assert_eq!(s.rules.warn_all, vec!["fortune"]);
        assert_eq!(s.cue("out hold").unwrap().file, "x/out.opus");
        assert_eq!(split_cue("out"), ("out", false));
        assert_eq!(hand_sides("right"), Some([false, true]));
        assert_eq!(hand_sides("up"), None);
    }

    /// Each line that cannot be read is an error on that line, with what is wrong, and the lines
    /// after it are still read.
    #[test]
    fn a_bad_line_is_an_error_on_its_line_and_the_rest_is_read() {
        let cases: &[(&str, &str)] = &[
            ("title \"unclosed", "a quote is not closed"),
            ("frobnicate 3", "cannot read \"frobnicate\" here"),
            ("mark m green side 0 0", "a mark's frame is front or centre, not \"side\""),
            ("cast a at m pose fly", "pose is stand, sit"),
            ("cast a at m wave", "unexpected \"wave\" in a cast line"),
            ("vehicle v van at m speed","unexpected \"speed\" in a vehicle line"),
            ("clear m 10 cars", "clear is `clear <mark> <radius>`"),
            ("stage s", "a stage is: stage <id> <verb>"),
            ("stage s fly", "unknown verb \"fly\""),
            ("stage s go", "`go` is: stage <id> go <mark>"),
            ("stage s bout abraham big", "`bout` is: stage <id> bout"),
            ("  text \"x\"", "an indented line belongs to a stage"),
            ("done fly away", "cannot read the effect \"fly away\""),
            ("done flag", "cannot read the effect \"flag\""),
            ("done burn trap 4 high", "cannot read the effect \"burn trap 4 high\""),
            ("stage s end\n  colour red", "unknown stage line \"colour\""),
            ("stage s end\n  if", "`if` wants a flag"),
            ("dialogue d\n  say k ladjo \"hi\" shout", "unexpected \"shout\""),
            ("dialogue d\n  say k ladjo", "a dialogue line is:"),
            ("dialogue d\n  option k \"x\"", "an option belongs straight after a `choose`"),
            ("cut c\n  x shot", "starts with its time in seconds"),
            ("cut c\n  0 shot 1 wide", "a shot is:"),
            ("cut c\n  0 shot 1 huge on a", "unknown framing \"huge\""),
            ("cut c\n  0 shot 0 wide on a", "a length in seconds above 0"),
            ("cut c\n  0 shot 1 wide on a zoom 2", "unexpected \"zoom\" in a shot"),
            ("cut c\n  0 pose a fly", "pose is stand, sit"),
            ("cut c\n  0 drive v to m 0", "drive <vehicle> [from <mark>] to <mark> <secs> [on]"),
            ("cut c\n  0 drive v to m 2 off", "drive <vehicle> [from <mark>] to <mark> <secs> [on]"),
            ("cut c\n  0 juggle", "cannot read the timeline line \"juggle\""),
        ];
        for (bad, msg) in cases {
            let text = format!("scene 01-a\n{}\ntitle \"After\"\n", bad);
            let line = bad.lines().count() + 1;
            let (s, issues) = scene(&text);
            let want = format!("story/scenes/01-a.txt:{}: error: ", line);
            assert!(issues.iter().any(|i| i.to_string().starts_with(&want) && i.msg.contains(msg)), "`{}`: expected `{}` ... {} in {:?}", bad, want, msg, issues);
            assert_eq!(issues.len(), 1, "`{}`: {:?}", bad, issues);
            assert_eq!((s.id.as_str(), s.title.as_str()), ("01-a", "After"), "`{}`", bad);
        }
        // a file with no `scene` line says so on its first line
        let (_, issues) = scene("title \"T\"\n");
        assert_eq!(issues.iter().map(|i| i.to_string()).collect::<Vec<_>>(), vec!["story/scenes/01-a.txt:1: error: the file has no `scene <id>` line"]);
    }

    /// The same for the cast, words, rules and music files: each bad line an error on it.
    #[test]
    fn a_bad_line_in_the_other_files_is_an_error_on_its_line() {
        let ok = "ladjo \"Ladjo\" player ladjo #e8c070\n";
        for (cast, line, msg) in [
            ("x \"X\" player v\n", 1, "a cast line is"),
            ("x \"X\" ped:q v #ffffff\n", 1, "look \"ped:q\": ped:<number>"),
            ("x \"X\" person:nobody v #ffffff\n", 1, "look \"person:nobody\": person:<abraham|"),
            ("x \"X\" alien v #ffffff\n", 1, "unknown look \"alien\""),
            ("ladjo \"Ladjo\" player ladjo #e8c070\nladjo \"L\" player ladjo #e8c070\n", 2, "\"ladjo\" is in the cast twice"),
        ] {
            let s = parse_story(cast, "", "", "", &[]);
            assert_eq!(s.issues.len(), 1, "{:?}", s.issues);
            let i = &s.issues[0];
            assert!(i.error && i.file == "story/cast.txt" && i.line == line && i.msg.contains(msg), "{} vs {}", i, msg);
        }
        for (words, line, msg) in [
            ("gry \"gry\" \"horse\"\n", 1, "a word line is"),
            ("gry \"gry\" \"horse\" \"GRY\" a \"-\" lav\n\ngry \"gry\" \"horse\" \"GRY\" a \"-\" lav\n", 3, "the word \"gry\" is listed twice"),
        ] {
            let s = parse_story(ok, words, "", "", &[]);
            assert_eq!(s.issues.len(), 1, "{:?}", s.issues);
            let i = &s.issues[0];
            assert!(i.file == "story/words.txt" && i.line == line && i.msg.contains(msg), "{} vs {}", i, msg);
        }
        let s = parse_story(ok, "", "warn-anywhere x\nban-everything x\n", "cue\n", &[]);
        let got: Vec<String> = s.issues.iter().map(|i| i.to_string()).collect();
        assert_eq!(got.len(), 2, "{:?}", got);
        assert!(got[0].starts_with("story/rules.txt:2: error: unknown rule \"ban-everything\""), "{:?}", got);
        assert!(got[1].starts_with("story/music.txt:1: error: a music line is"), "{:?}", got);
    }
}
