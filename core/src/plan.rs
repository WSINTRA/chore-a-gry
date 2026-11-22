//! The designed heartland of the map: Skelby and the country round it, about 3 km square, read
//! from the text files in `core/map/` (format: `core/MAP.md`). They are compiled in with
//! `include_str!` and parsed once. `world.rs` asks this module first and falls back to its
//! procedural rules outside the plan (and for cells the plan marks `?`).
use crate::world::{block_center, District, Road, CELL};
use std::sync::OnceLock;

/// West and north edges of the plan, in cells, and its size.
pub const I0: i32 = -32;
pub const J0: i32 = -18;
pub const W: i32 = 38;
pub const H: i32 = 38;
/// Width of the band inside the west, north and south edges over which the plan's heights give
/// way to the procedural terrain, metres.
pub const BLEND: f32 = 400.0;

/// What a plan cell is used for (one character in `landuse.txt`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Use {
    /// `?`: left to the procedural rules.
    Proc,
    /// `.`: the promenade and sands (always the last column).
    Sands,
    Semis,
    Terraces,
    Towers,
    Centre,
    Works,
    /// `B`: guest houses and amusements facing the sea.
    Front,
    /// `p`: a green or park.
    Green,
    /// `l`: supermarket and car park.
    Lot,
    Pasture,
    Meadow,
    Crop,
    Wood,
    Pines,
    Moor,
    Farm,
    /// `=`: the beck runs west to east through the middle of the cell.
    Beck,
}

impl Use {
    fn from_char(c: char) -> Option<Use> {
        Some(match c {
            '?' => Use::Proc,
            '.' => Use::Sands,
            'S' => Use::Semis,
            'O' => Use::Terraces,
            'T' => Use::Towers,
            'M' => Use::Centre,
            'I' => Use::Works,
            'B' => Use::Front,
            'p' => Use::Green,
            'l' => Use::Lot,
            ',' => Use::Pasture,
            '"' => Use::Meadow,
            'c' => Use::Crop,
            'w' => Use::Wood,
            'f' => Use::Pines,
            '^' => Use::Moor,
            'F' => Use::Farm,
            '=' => Use::Beck,
            _ => return None,
        })
    }
    pub fn to_char(self) -> char {
        match self {
            Use::Proc => '?',
            Use::Sands => '.',
            Use::Semis => 'S',
            Use::Terraces => 'O',
            Use::Towers => 'T',
            Use::Centre => 'M',
            Use::Works => 'I',
            Use::Front => 'B',
            Use::Green => 'p',
            Use::Lot => 'l',
            Use::Pasture => ',',
            Use::Meadow => '"',
            Use::Crop => 'c',
            Use::Wood => 'w',
            Use::Pines => 'f',
            Use::Moor => '^',
            Use::Farm => 'F',
            Use::Beck => '=',
        }
    }
    pub fn is_country(self) -> bool {
        matches!(self, Use::Pasture | Use::Meadow | Use::Crop | Use::Wood | Use::Pines | Use::Moor | Use::Farm | Use::Beck)
    }
    /// The district of a town use (`Green` and `Lot` take theirs from their neighbours).
    fn district(self) -> Option<District> {
        Some(match self {
            Use::Semis => District::Suburb,
            Use::Terraces => District::OldTown,
            Use::Towers => District::Downtown,
            Use::Centre => District::Midtown,
            Use::Works => District::Industrial,
            Use::Front | Use::Sands => District::Beach,
            u if u.is_country() => District::Country,
            _ => return None,
        })
    }
}

/// The kinds of landmark `landmarks.txt` can place (one per line, by name).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Church,
    Market,
    BusStation,
    Scrapyard,
    Football,
    Allotments,
    Cemetery,
    School,
    /// A playing field with a marked pitch.
    Field,
    Pub,
    PostOffice,
    Chippy,
    /// A parade of shops on an estate.
    Shops,
    /// Arcades and bingo on the front.
    Amusements,
    /// Cooling towers and a stack.
    Power,
    GasWorks,
    Viaduct,
    Pier,
    Mast,
    Trig,
    EngineHouse,
    /// The horse-fair field.
    Fair,
    /// A pasture where a hare is coursed.
    Coursing,
    /// A pasture with cobs turned out loose.
    Horses,
    /// The beck's last block before the sea: the Coble Landing.
    Harbour,
    /// Plain track of the branch line, north to south through the block.
    Rail,
    /// The terminus of the branch line.
    Station,
    /// Names only: they put a point on the map and change nothing on the ground.
    Farm,
    Green,
    Camp,
    Bridge,
    Place,
}

const KINDS: [(&str, Kind); 32] = [
    ("church", Kind::Church),
    ("market", Kind::Market),
    ("busstation", Kind::BusStation),
    ("scrapyard", Kind::Scrapyard),
    ("football", Kind::Football),
    ("allotments", Kind::Allotments),
    ("cemetery", Kind::Cemetery),
    ("school", Kind::School),
    ("field", Kind::Field),
    ("pub", Kind::Pub),
    ("postoffice", Kind::PostOffice),
    ("chippy", Kind::Chippy),
    ("shops", Kind::Shops),
    ("amusements", Kind::Amusements),
    ("power", Kind::Power),
    ("gasworks", Kind::GasWorks),
    ("viaduct", Kind::Viaduct),
    ("pier", Kind::Pier),
    ("mast", Kind::Mast),
    ("trig", Kind::Trig),
    ("enginehouse", Kind::EngineHouse),
    ("fair", Kind::Fair),
    ("coursing", Kind::Coursing),
    ("horses", Kind::Horses),
    ("harbour", Kind::Harbour),
    ("rail", Kind::Rail),
    ("station", Kind::Station),
    ("farm", Kind::Farm),
    ("green", Kind::Green),
    ("camp", Kind::Camp),
    ("bridge", Kind::Bridge),
    ("place", Kind::Place),
];

/// The kind a word of the plan files names.
pub fn kind_of(key: &str) -> Option<Kind> {
    KINDS.iter().find(|k| k.0 == key).map(|k| k.1)
}

impl Kind {
    pub fn key(self) -> &'static str {
        KINDS.iter().find(|k| k.1 == self).map_or("place", |k| k.0)
    }
    /// Does it replace what the land use would build inside the block (a town landmark)?
    pub fn takes_block(self) -> bool {
        use Kind::*;
        matches!(self, Church | Market | BusStation | Scrapyard | Football | Allotments | Cemetery | School | Field | Pub | PostOffice | Chippy | Shops)
    }
    /// Is it only a name on the map?
    pub fn label(self) -> bool {
        matches!(self, Kind::Farm | Kind::Green | Kind::Camp | Kind::Bridge | Kind::Place)
    }
    /// Somewhere work is posted (`jobs::board_at`).
    pub fn has_board(self) -> bool {
        matches!(self, Kind::PostOffice | Kind::Pub | Kind::Chippy | Kind::Market | Kind::Shops | Kind::Scrapyard | Kind::BusStation | Kind::Amusements | Kind::Fair)
    }
}

#[derive(Clone, Debug)]
pub struct Landmark {
    pub kind: Kind,
    pub ci: i32,
    pub cj: i32,
    /// Which way its front faces, as `town::F` turns: 0 north, 1 south, 2 west, 3 east.
    pub rot: u8,
    pub name: String,
}

impl Landmark {
    /// The point shown on the map: the middle of its block.
    pub fn pos(&self) -> (f32, f32) {
        block_center(self.ci, self.cj)
    }
}

pub struct Plan {
    land: Vec<Use>,
    district: Vec<District>,
    height: Vec<f32>,
    /// Index into `names`, or `u8::MAX` for none.
    area: Vec<u8>,
    names: Vec<String>,
    pub landmarks: Vec<Landmark>,
    /// The landmark that builds or changes each cell (labels are not in here).
    lm_at: Vec<u16>,
    /// Road classes set by `roads.txt`: north-south segments (west edge of each cell, one extra
    /// column) and east-west ones (north edge, one extra row).
    ns: Vec<Option<Road>>,
    ew: Vec<Option<Road>>,
    pub roads: Vec<NamedRoad>,
    /// Street names (`streets.txt`): an index into `streets` per segment, laid out as `ns` and `ew`.
    ns_name: Vec<u16>,
    ew_name: Vec<u16>,
    pub streets: Vec<String>,
    /// Blocks of cells with no road between them (`merge` lines of `roads.txt`), as
    /// (ci0, cj0, ci1, cj1, name).
    pub holdings: Vec<(i32, i32, i32, i32, String)>,
}

/// A line of `roads.txt`.
#[derive(Clone, Debug)]
pub struct NamedRoad {
    pub class: Road,
    /// Runs north-south (along the road line `at`, between cross roads `from` and `to`).
    pub ns: bool,
    pub at: i32,
    pub from: i32,
    pub to: i32,
    pub name: String,
}

const NONE: u16 = u16::MAX;

fn idx(ci: i32, cj: i32) -> Option<usize> {
    (ci >= I0 && ci < I0 + W && cj >= J0 && cj < J0 + H).then(|| ((cj - J0) * W + (ci - I0)) as usize)
}

fn data_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().map(|l| l.trim_end()).filter(|l| !l.trim_start().starts_with('#'))
}

impl Plan {
    /// Parses the four plan files. Errors say which file and line is wrong.
    pub fn parse(landuse: &str, areas: &str, height: &str, landmarks: &str, roads: &str, streets: &str) -> Result<Plan, String> {
        let n = (W * H) as usize;
        // land use: H rows of W characters
        let rows: Vec<&str> = data_lines(landuse).filter(|l| !l.is_empty()).collect();
        if rows.len() != H as usize {
            return Err(format!("landuse.txt: {} rows, want {}", rows.len(), H));
        }
        let mut land = Vec::with_capacity(n);
        for (r, row) in rows.iter().enumerate() {
            let ch: Vec<char> = row.chars().collect();
            if ch.len() != W as usize {
                return Err(format!("landuse.txt row {}: {} columns, want {}", r + 1, ch.len(), W));
            }
            for (c, k) in ch.into_iter().enumerate() {
                let u = Use::from_char(k).ok_or_else(|| format!("landuse.txt row {} column {}: unknown land use '{}'", r + 1, c + 1, k))?;
                let ci = I0 + c as i32;
                if (u == Use::Sands) != (ci == 5) {
                    return Err(format!("landuse.txt row {} column {}: the last column, and only it, is the sands ('.')", r + 1, c + 1));
                }
                land.push(u);
            }
        }
        // a green or a car park belongs to the commonest town district beside it
        let mut district = vec![District::Country; n];
        for cj in J0..J0 + H {
            for ci in I0..I0 + W {
                let i = idx(ci, cj).unwrap();
                district[i] = match land[i].district() {
                    Some(d) => d,
                    None => {
                        let mut best = (0, District::Suburb);
                        for d in [District::Suburb, District::OldTown, District::Midtown, District::Downtown, District::Industrial] {
                            let c = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)].iter().filter(|o| idx(ci + o.0, cj + o.1).map_or(false, |k| land[k].district() == Some(d))).count();
                            if c > best.0 {
                                best = (c, d);
                            }
                        }
                        best.1
                    }
                };
            }
        }
        // heights: H rows of W numbers, metres at the middle of each block
        let rows: Vec<&str> = data_lines(height).filter(|l| !l.trim().is_empty()).collect();
        if rows.len() != H as usize {
            return Err(format!("height.txt: {} rows, want {}", rows.len(), H));
        }
        let mut hts = Vec::with_capacity(n);
        for (r, row) in rows.iter().enumerate() {
            let v: Result<Vec<f32>, _> = row.split_whitespace().map(|t| t.parse::<f32>()).collect();
            let v = v.map_err(|e| format!("height.txt row {}: {}", r + 1, e))?;
            if v.len() != W as usize {
                return Err(format!("height.txt row {}: {} numbers, want {}", r + 1, v.len(), W));
            }
            hts.extend(v);
        }
        // areas: the same grid of one-character keys, then `key Name` lines
        let mut grid: Vec<&str> = vec![];
        let mut keys: Vec<(char, String)> = vec![];
        for l in data_lines(areas).filter(|l| !l.trim().is_empty()) {
            if grid.len() < H as usize {
                grid.push(l);
            } else {
                let mut it = l.chars();
                let k = it.next().unwrap();
                let name = it.as_str().trim();
                if name.is_empty() {
                    return Err(format!("areas.txt: no name for '{}'", k));
                }
                keys.push((k, name.to_string()));
            }
        }
        if grid.len() != H as usize || keys.len() > 250 {
            return Err(format!("areas.txt: {} rows, want {}", grid.len(), H));
        }
        let mut area = Vec::with_capacity(n);
        for (r, row) in grid.iter().enumerate() {
            let ch: Vec<char> = row.chars().collect();
            if ch.len() != W as usize {
                return Err(format!("areas.txt row {}: {} columns, want {}", r + 1, ch.len(), W));
            }
            for k in ch {
                area.push(if k == '.' { u8::MAX } else { keys.iter().position(|q| q.0 == k).ok_or_else(|| format!("areas.txt row {}: no name given for area '{}'", r + 1, k))? as u8 });
            }
        }
        // landmarks: kind ci cj facing name
        let mut lms: Vec<Landmark> = vec![];
        let mut lm_at = vec![NONE; n];
        for (ln, l) in landmarks.lines().enumerate() {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let err = |what: &str| format!("landmarks.txt line {}: {}", ln + 1, what);
            let mut it = l.split_whitespace();
            let (k, a, b, f) = (it.next().unwrap(), it.next().ok_or_else(|| err("no column"))?, it.next().ok_or_else(|| err("no row"))?, it.next().ok_or_else(|| err("no facing"))?);
            let kind = KINDS.iter().find(|q| q.0 == k).ok_or_else(|| err(&format!("unknown kind '{}'", k)))?.1;
            let (ci, cj): (i32, i32) = (a.parse().map_err(|_| err("bad column"))?, b.parse().map_err(|_| err("bad row"))?);
            let rot = match f {
                "N" => 0,
                "S" => 1,
                "W" => 2,
                "E" => 3,
                _ => return Err(err("facing is N, S, E or W")),
            };
            let name = it.collect::<Vec<_>>().join(" ");
            if name.is_empty() {
                return Err(err("no name"));
            }
            let i = idx(ci, cj).ok_or_else(|| err("outside the plan"))?;
            if !kind.label() {
                if lm_at[i] != NONE {
                    return Err(err(&format!("cell {},{} already has {}", ci, cj, lms[lm_at[i] as usize].name)));
                }
                let u = land[i];
                let ok = match kind {
                    Kind::Pier => u == Use::Sands,
                    Kind::Amusements => u == Use::Front,
                    Kind::Power | Kind::GasWorks => u == Use::Works,
                    Kind::Viaduct => u.is_country(),
                    Kind::Rail | Kind::Station => u.is_country() && u != Use::Beck,
                    Kind::Harbour => u == Use::Beck,
                    Kind::Mast | Kind::Trig | Kind::EngineHouse => u == Use::Moor,
                    Kind::Fair | Kind::Coursing | Kind::Horses => u == Use::Pasture,
                    _ => !u.is_country() && !matches!(u, Use::Proc | Use::Sands | Use::Front),
                };
                if !ok {
                    return Err(err(&format!("a {} cannot stand on '{}' (cell {},{})", k, u.to_char(), ci, cj)));
                }
                lm_at[i] = lms.len() as u16;
            }
            lms.push(Landmark { kind, ci, cj, rot, name });
        }
        // roads: class ns|ew at from to name
        let (mut ns, mut ew) = (vec![None; ((W + 1) * H) as usize], vec![None; (W * (H + 1)) as usize]);
        let mut named = vec![];
        let mut holdings = vec![];
        for (ln, l) in roads.lines().enumerate() {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let err = |what: &str| format!("roads.txt line {}: {}", ln + 1, what);
            let mut it = l.split_whitespace();
            let word = it.next().unwrap();
            if word == "merge" {
                // merge ci0 cj0 ci1 cj1 [Name]: no road between the cells of the rectangle
                let mut num = || -> Result<i32, String> { it.next().ok_or_else(|| err("four numbers: ci0 cj0 ci1 cj1"))?.parse().map_err(|_| err("bad number")) };
                let (a, b, c, d) = (num()?, num()?, num()?, num()?);
                if a > c || b > d || idx(a, b).is_none() || idx(c, d).is_none() {
                    return Err(err("a merge is ci0 cj0 ci1 cj1 with ci0 <= ci1 and cj0 <= cj1, inside the plan"));
                }
                for cj in b..=d {
                    for ci in a + 1..=c {
                        ns[((cj - J0) * (W + 1) + (ci - I0)) as usize] = Some(Road::None);
                    }
                }
                for cj in b + 1..=d {
                    for ci in a..=c {
                        ew[((cj - J0) * W + (ci - I0)) as usize] = Some(Road::None);
                    }
                }
                holdings.push((a, b, c, d, it.collect::<Vec<_>>().join(" ")));
                continue;
            }
            let class = match word {
                // `road`: a road of whatever class its surroundings give it, kept and named
                "road" => Road::Aroad,
                "main" => Road::Main,
                "street" => Road::Street,
                "estate" => Road::Estate,
                "terrace" => Road::Terrace,
                "lane" => Road::Lane,
                "track" => Road::Track,
                "path" => Road::Path,
                "none" => Road::None,
                k => return Err(err(&format!("unknown class '{}'", k))),
            };
            let dir = it.next().ok_or_else(|| err("ns or ew?"))?;
            let mut num = || -> Result<i32, String> { it.next().ok_or_else(|| err("three numbers: the road line, from, to"))?.parse().map_err(|_| err("bad number")) };
            let (at, from, to) = (num()?, num()?, num()?);
            let name = it.collect::<Vec<_>>().join(" ");
            let north_south = match dir {
                "ns" => true,
                "ew" => false,
                _ => return Err(err("direction is ns or ew")),
            };
            if from >= to {
                return Err(err("from must be less than to"));
            }
            for k in from..to {
                let set = (word != "road").then_some(class);
                if north_south {
                    if at >= I0 && at <= I0 + W && k >= J0 && k < J0 + H {
                        ns[((k - J0) * (W + 1) + (at - I0)) as usize] = set;
                    }
                } else if at >= J0 && at <= J0 + H && k >= I0 && k < I0 + W {
                    ew[((at - J0) * W + (k - I0)) as usize] = set;
                }
            }
            if !name.is_empty() && word != "road" {
                named.push(NamedRoad { class, ns: north_south, at, from, to, name });
            }
        }
        // streets: ns|ew line from to Name; later lines override earlier ones
        let (mut ns_name, mut ew_name) = (vec![NONE; ns.len()], vec![NONE; ew.len()]);
        let mut street_names: Vec<String> = vec![];
        for (ln, l) in streets.lines().enumerate() {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let err = |what: &str| format!("streets.txt line {}: {}", ln + 1, what);
            let mut it = l.split_whitespace();
            let north_south = match it.next().unwrap() {
                "ns" => true,
                "ew" => false,
                _ => return Err(err("a line starts ns or ew")),
            };
            let mut num = || -> Result<i32, String> { it.next().ok_or_else(|| err("three numbers: the road line, from, to"))?.parse().map_err(|_| err("bad number")) };
            let (at, from, to) = (num()?, num()?, num()?);
            let name = it.collect::<Vec<_>>().join(" ");
            if name.is_empty() || from >= to {
                return Err(err("want: ns|ew line from to Name, with from less than to"));
            }
            let k = street_names.iter().position(|n| *n == name).unwrap_or_else(|| {
                street_names.push(name.clone());
                street_names.len() - 1
            }) as u16;
            for q in from..to {
                if north_south {
                    if at >= I0 && at <= I0 + W && q >= J0 && q < J0 + H {
                        ns_name[((q - J0) * (W + 1) + (at - I0)) as usize] = k;
                    }
                } else if at >= J0 && at <= J0 + H && q >= I0 && q < I0 + W {
                    ew_name[((at - J0) * W + (q - I0)) as usize] = k;
                }
            }
        }
        Ok(Plan { land, district, height: hts, area, names: keys.into_iter().map(|k| k.1).collect(), landmarks: lms, lm_at, ns, ew, roads: named, ns_name, ew_name, streets: street_names, holdings })
    }

    /// Land use of a cell; `None` outside the plan and where it says `?`.
    pub fn land(&self, ci: i32, cj: i32) -> Option<Use> {
        idx(ci, cj).map(|i| self.land[i]).filter(|u| *u != Use::Proc)
    }
    pub fn district(&self, ci: i32, cj: i32) -> Option<District> {
        idx(ci, cj).filter(|i| self.land[*i] != Use::Proc).map(|i| self.district[i])
    }
    /// The landmark that builds or changes a cell.
    pub fn landmark(&self, ci: i32, cj: i32) -> Option<&Landmark> {
        idx(ci, cj).and_then(|i| self.landmarks.get(self.lm_at[i] as usize))
    }
    pub fn area_name(&self, ci: i32, cj: i32) -> Option<&str> {
        idx(ci, cj).and_then(|i| self.names.get(self.area[i] as usize)).map(|s| s.as_str())
    }
    /// The first landmark of a kind.
    pub fn find(&self, kind: Kind) -> Option<&Landmark> {
        self.landmarks.iter().find(|l| l.kind == kind)
    }
    pub fn road_ns(&self, i: i32, j: i32) -> Option<Road> {
        (i >= I0 && i <= I0 + W && j >= J0 && j < J0 + H).then(|| self.ns[((j - J0) * (W + 1) + (i - I0)) as usize]).flatten()
    }
    pub fn road_ew(&self, i: i32, j: i32) -> Option<Road> {
        (j >= J0 && j <= J0 + H && i >= I0 && i < I0 + W).then(|| self.ew[((j - J0) * W + (i - I0)) as usize]).flatten()
    }

    /// The name of the street on a segment (`road_ns` / `road_ew` numbering), if the plan names it.
    pub fn street_ns(&self, i: i32, j: i32) -> Option<&str> {
        (i >= I0 && i <= I0 + W && j >= J0 && j < J0 + H).then(|| self.ns_name[((j - J0) * (W + 1) + (i - I0)) as usize]).and_then(|k| self.streets.get(k as usize)).map(|s| s.as_str())
    }
    pub fn street_ew(&self, i: i32, j: i32) -> Option<&str> {
        (j >= J0 && j <= J0 + H && i >= I0 && i < I0 + W).then(|| self.ew_name[((j - J0) * W + (i - I0)) as usize]).and_then(|k| self.streets.get(k as usize)).map(|s| s.as_str())
    }

    fn h_at(&self, c: i32, r: i32) -> f32 {
        self.height[(r.clamp(0, H - 1) * W + c.clamp(0, W - 1)) as usize]
    }

    /// The plan's height at a point: a smooth (Catmull-Rom) surface through the block-centre
    /// heights of `height.txt`. Meaningful inside the plan; clamped at its edges.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (o, _) = block_center(I0, J0);
        let (u, v) = ((x - o) / CELL, (z - block_center(I0, J0).1) / CELL);
        let (c, r) = (u.floor(), v.floor());
        let (fu, fv) = (u - c, v - r);
        let (c, r) = (c as i32, r as i32);
        let cr = |p0: f32, p1: f32, p2: f32, p3: f32, t: f32| p1 + 0.5 * t * (p2 - p0 + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)));
        let row = |k: i32| cr(self.h_at(c - 1, r + k), self.h_at(c, r + k), self.h_at(c + 1, r + k), self.h_at(c + 2, r + k), fu);
        cr(row(-1), row(0), row(1), row(2), fv)
    }

    /// How much of the open moor a point is in, 0..1: bilinear between block centres.
    pub fn moor(&self, x: f32, z: f32) -> f32 {
        let (ox, oz) = block_center(I0, J0);
        let (u, v) = ((x - ox) / CELL, (z - oz) / CELL);
        let (c, r) = (u.floor(), v.floor());
        let (fu, fv) = (u - c, v - r);
        let m = |c: i32, r: i32| (self.land[(r.clamp(0, H - 1) * W + c.clamp(0, W - 1)) as usize] == Use::Moor) as i32 as f32;
        let (c, r) = (c as i32, r as i32);
        let a = m(c, r) + (m(c + 1, r) - m(c, r)) * fu;
        let b = m(c, r + 1) + (m(c + 1, r + 1) - m(c, r + 1)) * fu;
        a + (b - a) * fv
    }
}

/// The plan compiled into this build.
pub fn plan() -> &'static Plan {
    static P: OnceLock<Plan> = OnceLock::new();
    P.get_or_init(|| {
        Plan::parse(include_str!("../map/landuse.txt"), include_str!("../map/areas.txt"), include_str!("../map/height.txt"), include_str!("../map/landmarks.txt"), include_str!("../map/roads.txt"), include_str!("../map/streets.txt")).unwrap_or_else(|e| panic!("the map plan in core/map does not load: {e}"))
    })
}

/// Is the cell inside the plan's rectangle (whatever it says there)?
pub fn inside(ci: i32, cj: i32) -> bool {
    idx(ci, cj).is_some()
}

/// How many cells outside the plan's rectangle a cell is (0 inside it). The sea side does not count.
pub fn cells_outside(ci: i32, cj: i32) -> i32 {
    (I0 - ci).max(J0 - cj).max(cj - (J0 + H - 1)).max(0)
}

/// How much the plan (against the procedural rules) decides the ground at a point: 1 well
/// inside, falling smoothly to 0 at the west, north and south edges. The east edge is the sea.
pub fn weight(x: f32, z: f32) -> f32 {
    let (x0, z0, z1) = (crate::world::road_x(I0), crate::world::road_z(J0), crate::world::road_z(J0 + H));
    let d = (x - x0).min(z - z0).min(z1 - z);
    let t = (d / BLEND).clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plan_loads_and_is_the_size_it_says() {
        let p = plan();
        assert_eq!(p.land.len(), (W * H) as usize);
        assert!(p.landmarks.len() >= 20, "{} landmarks", p.landmarks.len());
        // the home green, the start and the sea are where the rest of the game expects them
        assert_eq!(p.land(2, 2), Some(Use::Green));
        assert_eq!(p.land(2, 3), Some(Use::Semis));
        assert_eq!(p.land(5, 0), Some(Use::Sands));
        assert_eq!(p.area_name(2, 2), Some("Whinney Garth Estate"));
        // every landmark has a name of its own and every cell inside the border band has an area
        for (k, a) in p.landmarks.iter().enumerate() {
            // (a landmark of several blocks is the same kind under the same name)
            assert!(p.landmarks[..k].iter().all(|b| b.name != a.name || b.kind == a.kind), "two landmarks called {}", a.name);
        }
        for cj in J0..J0 + H {
            for ci in I0..I0 + W {
                if p.land(ci, cj).is_some() {
                    assert!(p.area_name(ci, cj).is_some(), "cell {},{} is in no named area", ci, cj);
                }
            }
        }
    }

    #[test]
    fn bad_plans_are_refused_with_the_line() {
        let ok = (include_str!("../map/landuse.txt"), include_str!("../map/areas.txt"), include_str!("../map/height.txt"), include_str!("../map/landmarks.txt"), include_str!("../map/roads.txt"), include_str!("../map/streets.txt"));
        assert!(Plan::parse(ok.0, ok.1, ok.2, ok.3, ok.4, ok.5).is_ok());
        let e = Plan::parse(&ok.0.replacen("SSSS", "SXSS", 1), ok.1, ok.2, ok.3, ok.4, ok.5).err().unwrap();
        assert!(e.contains("landuse.txt row") && e.contains("'X'"), "{e}");
        let e = Plan::parse(ok.0, ok.1, ok.2, "church 99 99 N Nowhere", ok.4, ok.5).err().unwrap();
        assert!(e.contains("outside the plan"), "{e}");
        let e = Plan::parse(ok.0, ok.1, ok.2, "mast 2 3 N On A House", ok.4, ok.5).err().unwrap();
        assert!(e.contains("cannot stand"), "{e}");
        let e = Plan::parse(ok.0, ok.1, ok.2, ok.3, "motorway ns 0 0 4 M1", ok.5).err().unwrap();
        assert!(e.contains("unknown class"), "{e}");
    }

    #[test]
    fn the_height_surface_goes_through_the_numbers_in_the_file() {
        let p = plan();
        for (ci, cj) in [(-20, -14), (-5, -5), (2, 2), (-14, -9)] {
            let (x, z) = block_center(ci, cj);
            assert!((p.height(x, z) - p.h_at(ci - I0, cj - J0)).abs() < 1e-3);
        }
    }
}
