//! Names in the world: street name plates at junctions, fingerposts where the main roads meet
//! other roads, the town sign on each main road in, bus stop flags, and name boards for the
//! places that have none of their own. All lettering is `Gen::sign` (the 5 x 7 font of `tex.rs`).
use super::*;

/// Splits a name over two lines if it is long: (first, second or "").
fn two_lines(text: &str, max: usize) -> (String, String) {
    if text.chars().count() <= max {
        return (text.to_string(), String::new());
    }
    let words: Vec<&str> = text.split(' ').collect();
    let mut best = (usize::MAX, 1);
    for k in 1..words.len() {
        let (a, b) = (words[..k].join(" ").chars().count(), words[k..].join(" ").chars().count());
        if a.max(b) < best.0 {
            best = (a.max(b), k);
        }
    }
    (words[..best.1].join(" "), words[best.1..].join(" "))
}

/// A quarter-mile figure as the old fingerposts gave it: "1/4", "1 1/2", "2".
pub fn miles(metres: f32) -> String {
    let q = ((metres / 1609.0) * 4.0).round().max(1.0) as u32;
    match (q / 4, q % 4) {
        (0, r) => ["", "1/4", "1/2", "3/4"][r as usize].to_string(),
        (w, 0) => w.to_string(),
        (w, r) => format!("{} {}", w, ["", "1/4", "1/2", "3/4"][r as usize]),
    }
}

impl Gen {
    /// A street name plate on two short posts: white with a black edge, standing on the ground
    /// at the frame's origin and read from its front.
    pub(super) fn name_plate(&mut self, f: &F, text: &str) {
        let px = 0.03;
        let (a, b) = two_lines(&text.to_uppercase(), 13);
        let n = a.chars().count().max(b.chars().count()) as f32;
        let w = n * 6.0 * px + 0.22;
        let hgt = if b.is_empty() { 0.34 } else { 0.62 };
        let (wx, wz) = f.p(0.0, 0.0);
        on_ground(self, wx, wz, |g| {
            for s in [-1.0f32, 1.0] {
                g.cbox(f, 0x2a2c2e, s * (w / 2.0 - 0.12) - 0.035, 0.0, s * (w / 2.0 - 0.12) + 0.035, 0.07, 0.0, 0.75 + hgt);
            }
            g.cbox(f, 0x1c1c1e, -w / 2.0, -0.035, w / 2.0, 0.0, 0.72, 0.78 + hgt);
            g.cbox(f, 0xf2f0e6, -w / 2.0 + 0.03, -0.045, w / 2.0 - 0.03, -0.03, 0.75, 0.75 + hgt);
            if b.is_empty() {
                g.sign(f, &a, 0.0, 0.815, -0.05, px, 0x141416);
            } else {
                g.sign(f, &a, 0.0, 1.095, -0.05, px, 0x141416);
                g.sign(f, &b, 0.0, 0.815, -0.05, px, 0x141416);
            }
        });
        self.gcoll(f, -w / 2.0, -0.06, w / 2.0, 0.08, 1.2, false);
    }

    /// A fingerpost at a world point: a white post with a finial and an arm for each
    /// (direction, text): directions 0 north, 1 south, 2 west, 3 east. Each arm is lettered on
    /// both faces.
    pub(super) fn fingerpost(&mut self, x: f32, z: f32, arms: &[(usize, String)]) {
        on_ground(self, x, z, |g| {
            g.p.col(0xf2f0e6).prism(&tr(x, 0.0, z), 0.075, 0.06, 3.1, 8, false);
            g.p.col(0x1c1c1e).prism(&tr(x, 0.0, z), 0.085, 0.085, 0.5, 8, false);
            g.p.solid.ball(v3(x, 3.18, z), v3(0.12, 0.12, 0.12), 6, 4, pal_uv(0x1c1c1e));
            let mut level = [0usize; 4];
            for (dir, text) in arms {
                let px = 0.027;
                let len = text.chars().count() as f32 * 6.0 * px + 0.3;
                let y = 2.72 - level[*dir] as f32 * 0.3;
                level[*dir] += 1;
                // the arm runs out from the post along its direction; its two faces look
                // across it
                let (ux, uz) = [(0.0f32, -1.0f32), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)][*dir];
                let (ax, az, bx, bz) = (x + ux * 0.08, z + uz * 0.08, x + ux * (0.08 + len), z + uz * (0.08 + len));
                let t = 0.022;
                g.p.col(0xf2f0e6).cuboid(v3((ax + bx) / 2.0, y + 0.115, (az + bz) / 2.0), v3((bx - ax).abs().max(2.0 * t), 0.25, (bz - az).abs().max(2.0 * t)));
                let (mx, mz) = ((ax + bx) / 2.0, (az + bz) / 2.0);
                for rot in if *dir < 2 { [2u8, 3] } else { [0u8, 1] } {
                    let f = F::new(mx, mz, rot);
                    g.sign(&f, text, 0.0, y + 0.03, -t - 0.006, px, 0x141416);
                }
            }
        });
        self.c.colliders.push(Collider { min_x: x - 0.12, max_x: x + 0.12, min_z: z - 0.12, max_z: z + 0.12, h: ground_y(x, z) + 3.0, los: false });
    }

    /// The sign at the edge of the town, on two posts, read from the frame's front.
    pub(super) fn town_sign(&mut self, f: &F) {
        let (wx, wz) = f.p(0.0, 0.0);
        on_ground(self, wx, wz, |g| {
            for s in [-0.85f32, 0.85] {
                g.cbox(f, 0x5a5f63, s - 0.04, 0.0, s + 0.04, 0.08, 0.0, 2.1);
            }
            g.cbox(f, 0x1c1c1e, -1.2, -0.04, 1.2, 0.0, 1.0, 2.2);
            g.cbox(f, 0xf2f0e6, -1.16, -0.05, 1.16, -0.035, 1.04, 2.16);
            g.sign(f, "SKELBY", 0.0, 1.62, -0.056, 0.058, 0x141416);
            g.sign(f, "welcomes", 0.0, 1.36, -0.056, 0.026, 0x141416);
            g.sign(f, "careful drivers", 0.0, 1.12, -0.056, 0.026, 0x141416);
        });
        self.gcoll(f, -1.2, -0.08, 1.2, 0.1, 2.2, false);
    }

    /// A bus stop flag on a pole with the routes that call, read from the frame's front.
    pub(super) fn bus_flag(&mut self, f: &F, routes: &str) {
        let (wx, wz) = f.p(0.0, 0.0);
        on_ground(self, wx, wz, |g| {
            g.cbox(f, 0x5a5f63, -0.035, -0.035, 0.035, 0.035, 0.0, 2.75);
            for rot in [f.rot, [1u8, 0, 3, 2][f.rot as usize]] {
                let b = F::new(f.ox, f.oz, rot);
                let s = if rot == f.rot { 1.0 } else { -1.0 };
                g.cbox(&b, 0xd8b83a, s * 0.04 - 0.0 - if s > 0.0 { 0.0 } else { 0.62 }, -0.02, s * 0.04 + if s > 0.0 { 0.62 } else { 0.0 }, 0.0, 2.2, 2.7);
                let xc = s * 0.35;
                g.sign(&b, "BUS", xc, 2.5, -0.028, 0.026, 0x141416);
                g.sign(&b, "STOP", xc, 2.3, -0.028, 0.02, 0x141416);
            }
            g.cbox(f, 0xf2f0e6, 0.04, -0.02, 0.66, 0.0, 1.5, 2.12);
            let (a, b) = two_lines(routes, 12);
            g.sign(f, &a, 0.35, 1.86, -0.028, 0.014, 0x141416);
            g.sign(f, &b, 0.35, 1.66, -0.028, 0.014, 0x141416);
        });
    }
}

/// The plan's name for a road segment that exists: `ns` the north-south segment (i, j), else the
/// east-west one.
pub fn street(ns: bool, i: i32, j: i32) -> Option<&'static str> {
    let (class, name) = if ns { (road_ns(i, j), plan().street_ns(i, j)) } else { (road_ew(i, j), plan().street_ew(i, j)) };
    name.filter(|_| class.exists())
}

/// The places the fingerposts point to, most important first: (name on the arm, x, z).
fn destinations() -> &'static Vec<(String, f32, f32)> {
    use std::sync::OnceLock;
    static D: OnceLock<Vec<(String, f32, f32)>> = OnceLock::new();
    D.get_or_init(|| {
        let p = plan();
        let mut v = vec![];
        let short = |l: &crate::plan::Landmark| match l.kind {
            Kind::Market => "Town Centre".to_string(),
            Kind::Pier => "The Front".to_string(),
            Kind::BusStation => "Bus Station".to_string(),
            Kind::Football => "Football Ground".to_string(),
            Kind::Power => "Beckfoot Works".to_string(),
            Kind::Mast => "Skelby Moor".to_string(),
            Kind::EngineHouse => "Blea Rigg".to_string(),
            Kind::Station => "Station".to_string(),
            Kind::Harbour => "Coble Landing".to_string(),
            _ => l.name.clone(),
        };
        use Kind::*;
        for kinds in [&[Market][..], &[Pier], &[Station, BusStation], &[Power, Football, Harbour], &[Mast, EngineHouse], &[Fair, Cemetery, School, Scrapyard, Allotments], &[Farm]] {
            for l in p.landmarks.iter().filter(|l| kinds.contains(&l.kind)) {
                let s = short(l);
                if !v.iter().any(|d: &(String, f32, f32)| d.0 == s) {
                    v.push((s, l.pos().0, l.pos().1));
                }
            }
        }
        v
    })
}

/// The arms of the fingerpost at a junction, if it has one: where a main road meets another
/// road, and where three or more lanes meet out in the country. Up to two places each way.
pub fn fingerpost_arms(i: i32, j: i32) -> Vec<(usize, String)> {
    let mut out = vec![];
    if !crate::plan::inside(i, j) || !crate::plan::inside(i - 1, j - 1) || i > 4 {
        return out;
    }
    // the four roads out of the junction: north, south, west, east
    let roads = [road_ns(i, j - 1), road_ns(i, j), road_ew(i - 1, j), road_ew(i, j)];
    let n = roads.iter().filter(|r| r.drivable()).count();
    let main = roads.iter().filter(|r| matches!(r, Road::Main | Road::Aroad)).count();
    let country = [(i - 1, j - 1), (i, j - 1), (i - 1, j), (i, j)].iter().all(|c| district(c.0, c.1) == District::Country);
    if n < 3 || !(main >= 1 || country) || (main == 0 && hash(i, j, 91) % 2 == 0) {
        return out;
    }
    let (x, z) = node_pos(i, j);
    let mut used: Vec<&str> = vec![];
    for (dir, r) in roads.iter().enumerate() {
        if !r.drivable() {
            continue;
        }
        let (ux, uz) = [(0.0f32, -1.0f32), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)][dir];
        let mut got = 0;
        for (name, dx, dz) in destinations() {
            let (rx, rz) = (dx - x, dz - z);
            let (along, across) = (rx * ux + rz * uz, (rx * uz - rz * ux).abs());
            // farms only when they are close; everything else from anywhere ahead
            let farm = name.ends_with("Farm");
            if along < 150.0 || across > along * 0.8 || (farm && along + across > 900.0) || used.contains(&name.as_str()) {
                continue;
            }
            used.push(name);
            out.push((dir, format!("{} {}", name, miles(along + across))));
            got += 1;
            if got == 2 {
                break;
            }
        }
    }
    out
}

/// Does the town sign stand beside this stretch of main road, and which way does it face
/// (as a frame's `rot`)? It stands on the last stretch of open road before the houses.
pub fn town_sign_at(ns: bool, i: i32, j: i32) -> Option<u8> {
    let class = if ns { road_ns(i, j) } else { road_ew(i, j) };
    if class != Road::Aroad {
        return None;
    }
    let built = |a: i32, b: i32| {
        let c = if ns { [(i - 1, b), (i, b)] } else { [(b, j - 1), (b, j)] };
        let _ = a;
        c.iter().any(|c| !matches!(district(c.0, c.1), District::Country) && crate::plan::inside(c.0, c.1))
    };
    let k = if ns { j } else { i };
    // the town is one stretch further on, towards higher or lower numbers
    if built(0, k + 1) {
        Some(if ns { 0 } else { 2 })
    } else if built(0, k - 1) {
        Some(if ns { 1 } else { 3 })
    } else {
        None
    }
}

/// The firm on the board at a works gate, where the plan has not named the works.
pub fn firm_name(ci: i32, cj: i32) -> &'static str {
    const FIRMS: [&str; 12] = ["Dorman Wire Works", "Skelby Tar & Chemical", "Cargo Fleet Castings", "Tilery Engineering", "Mallone Skip Hire", "N.E. Cold Stores", "Beckfoot Foundry", "Zetland Haulage", "Pease & Son Timber", "Coble Marine Engines", "Saltwell Plant Hire", "Staithe Rope & Net"];
    FIRMS[(hash(ci, cj, 95) % 12) as usize]
}

/// The routes that call at a bus stop on a main road.
pub fn bus_routes(ns: bool, line: i32) -> &'static str {
    match (ns, line) {
        (false, _) => "7 Moor Road - The Front",
        (true, 4) => "12 Coast Road Circular",
        _ => "9 Langrigg - Howe Bank",
    }
}

/// Everything this cell owns in the way of signs: the plates and fingerpost at the junction on
/// its north-west corner, a town sign on its west or north road, and its bus stops' flags.
pub(super) fn cell_signs(g: &mut Gen, ci: i32, cj: i32) {
    if crate::roads::on() {
        return;
    }
    if !crate::plan::inside(ci, cj) || ci > 4 {
        return;
    }
    let (rx, rz) = node_pos(ci, cj);
    let (cx, cz) = block_center(ci, cj);
    let town = district(ci, cj) != District::Country;
    let (west, north) = (road_ns(ci, cj), road_ew(ci, cj));
    // name plates: at the back of the pavement on this block's corner, one for each street
    // that leaves the junction along the block
    if town {
        if let Some(n) = street(false, ci, cj) {
            g.name_plate(&F::new(cx - 27.6, cz - 31.1, 0), n);
        }
        if let Some(n) = street(true, ci, cj) {
            g.name_plate(&F::new(cx - 31.1, cz - 27.6, 2), n);
        }
    } else {
        // in the country a lane has its name where it leaves a bigger road
        if north.exists() && matches!(west, Road::Aroad | Road::Main) && !matches!(north, Road::Aroad | Road::Main) {
            if let Some(n) = street(false, ci, cj) {
                g.name_plate(&F::new(cx - 30.0, rz + north.half().max(2.0) + 1.3, 0), n);
            }
        }
        if west.exists() && matches!(north, Road::Aroad | Road::Main) && !matches!(west, Road::Aroad | Road::Main) {
            if let Some(n) = street(true, ci, cj) {
                g.name_plate(&F::new(rx + west.half().max(2.0) + 1.3, cz - 30.0, 2), n);
            }
        }
    }
    let arms = fingerpost_arms(ci, cj);
    if !arms.is_empty() {
        let o = if town { 9.0 } else { west.half().max(north.half()).max(2.0) + 1.6 };
        g.fingerpost(rx + o, rz + o, &arms);
    }
    // the town sign faces the traffic coming in, on its left
    if let Some(rot) = town_sign_at(true, ci, cj) {
        let o = west.half() + 1.8;
        // southbound traffic keeps to the east side of the road, northbound to the west
        // (the next block's verge: it stands clear of every carriageway, so this block may build it)
        let f = if rot == 0 { F::new(rx + o, rz + 52.0, 0) } else { F::new(rx - o, rz + 28.0, 1) };
        g.town_sign(&f);
    }
    if let Some(rot) = town_sign_at(false, ci, cj) {
        let o = north.half() + 1.8;
        let f = if rot == 2 { F::new(rx + 52.0, rz - o, 2) } else { F::new(rx + 28.0, rz + o, 3) };
        g.town_sign(&f);
    }
    for ew in [false, true] {
        let class = if ew { north } else { west };
        if class == Road::Main && bus_stop(ci, cj, ew) {
            let hw = class.half();
            let f = if ew { F::new(rx + 20.5, rz + hw + 0.7, 0) } else { F::new(rx + hw + 0.7, rz + 20.5, 2) };
            g.bus_flag(&f, bus_routes(!ew, if ew { cj } else { ci }));
        }
    }
}
