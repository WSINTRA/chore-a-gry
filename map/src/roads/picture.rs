//! Draws the road network as a map picture (roads by class, plots, open spaces, water, rail,
//! names) and writes it as a PNG, with no dependencies. For looking at the layout:
//! `cargo test -p chore_map --release network_picture -- --ignored` writes `harness/out/roads/`.
use super::layout::{Land, PlotKind};
use super::*;

pub struct Image {
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) px: Vec<u8>,
    x0: f32,
    z0: f32,
    s: f32,
}

impl Image {
    pub fn new(x0: f32, z0: f32, x1: f32, z1: f32, scale: f32) -> Image {
        let (w, h) = (((x1 - x0) * scale) as usize, ((z1 - z0) * scale) as usize);
        Image { w, h, px: vec![0; w * h * 3], x0, z0, s: scale }
    }
    fn to(&self, p: P) -> (f32, f32) {
        ((p[0] - self.x0) * self.s, (p[1] - self.z0) * self.s)
    }
    fn set(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let i = (y as usize * self.w + x as usize) * 3;
            self.px[i] = (c >> 16) as u8;
            self.px[i + 1] = (c >> 8) as u8;
            self.px[i + 2] = c as u8;
        }
    }
    fn disc(&mut self, cx: f32, cy: f32, r: f32, c: u32) {
        let r = r.max(0.5);
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                if (x as f32 - cx).powi(2) + (y as f32 - cy).powi(2) <= r * r {
                    self.set(x, y, c);
                }
            }
        }
    }
    /// A polyline `width` metres wide.
    pub fn line(&mut self, pts: &[P], width: f32, c: u32) {
        let r = (width * self.s * 0.5).max(0.6);
        for w in pts.windows(2) {
            let (a, b) = (self.to(w[0]), self.to(w[1]));
            let n = ((a.0 - b.0).hypot(a.1 - b.1) / (r * 0.5).max(0.4)).ceil().max(1.0) as usize;
            if a.0.max(b.0) < -r || a.1.max(b.1) < -r || a.0.min(b.0) > self.w as f32 + r || a.1.min(b.1) > self.h as f32 + r {
                continue;
            }
            for k in 0..=n {
                let t = k as f32 / n as f32;
                self.disc(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, r, c);
            }
        }
    }
    pub(crate) fn dashed(&mut self, pts: &[P], width: f32, c: u32, every: usize) {
        for (k, w) in pts.windows(2).enumerate() {
            if (k / every) % 2 == 0 {
                self.line(w, width, c);
            }
        }
    }
    pub fn fill(&mut self, poly: &[P], c: u32) {
        let q: Vec<(f32, f32)> = poly.iter().map(|p| self.to(*p)).collect();
        let (y0, y1) = q.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.1), m.1.max(p.1)));
        for y in (y0.floor().max(0.0) as i32)..=(y1.ceil().min(self.h as f32 - 1.0) as i32) {
            let yc = y as f32 + 0.5;
            let mut xs: Vec<f32> = vec![];
            for i in 0..q.len() {
                let (a, b) = (q[i], q[(i + 1) % q.len()]);
                if (a.1 > yc) != (b.1 > yc) {
                    xs.push(a.0 + (b.0 - a.0) * (yc - a.1) / (b.1 - a.1));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for p in xs.chunks(2) {
                if p.len() == 2 {
                    for x in (p[0].round().max(0.0) as i32)..(p[1].round().min(self.w as f32) as i32) {
                        self.set(x, y, c);
                    }
                }
            }
        }
    }
    /// Capitals in the game's 5 x 7 sign-writing letters, centred on a point of the map.
    pub fn text(&mut self, at: P, text: &str, size: i32, c: u32, halo: u32) {
        let (cx, cy) = self.to(at);
        let n = text.chars().count() as i32;
        let (x0, y0) = (cx as i32 - n * 6 * size / 2, cy as i32 - 7 * size / 2);
        for pass in 0..2 {
            for (k, ch) in text.chars().enumerate() {
                let Some(rows) = crate::tex::glyph_rows(ch.to_ascii_uppercase()) else { continue };
                for (r, bits) in rows.iter().enumerate() {
                    for b in 0..5 {
                        if bits & (16 >> b) != 0 {
                            for dy in 0..size {
                                for dx in 0..size {
                                    let (x, y) = (x0 + (k as i32 * 6 + b) * size + dx, y0 + r as i32 * size + dy);
                                    if pass == 0 {
                                        for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                                            self.set(x + ox, y + oy, halo);
                                        }
                                    } else {
                                        self.set(x, y, c);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn png(&self) -> Vec<u8> {
        fn crc(data: &[u8]) -> u32 {
            let mut c = 0xffff_ffffu32;
            for b in data {
                c ^= *b as u32;
                for _ in 0..8 {
                    c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
                }
            }
            !c
        }
        fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
            out.extend((data.len() as u32).to_be_bytes());
            let mut body = kind.to_vec();
            body.extend_from_slice(data);
            out.extend(&body);
            out.extend(crc(&body).to_be_bytes());
        }
        let mut raw = Vec::with_capacity(self.h * (self.w * 3 + 1));
        for y in 0..self.h {
            raw.push(0);
            raw.extend_from_slice(&self.px[y * self.w * 3..(y + 1) * self.w * 3]);
        }
        // zlib, stored blocks
        let mut z = vec![0x78, 0x01];
        let mut chunks = raw.chunks(65535).peekable();
        while let Some(c) = chunks.next() {
            z.push(chunks.peek().is_none() as u8);
            z.extend((c.len() as u16).to_le_bytes());
            z.extend((!(c.len() as u16)).to_le_bytes());
            z.extend_from_slice(c);
        }
        let (mut a, mut b) = (1u32, 0u32);
        for v in &raw {
            a = (a + *v as u32) % 65521;
            b = (b + a) % 65521;
        }
        z.extend(((b << 16) | a).to_be_bytes());
        let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        let mut hdr = vec![];
        hdr.extend((self.w as u32).to_be_bytes());
        hdr.extend((self.h as u32).to_be_bytes());
        hdr.extend([8, 2, 0, 0, 0]);
        chunk(&mut out, b"IHDR", &hdr);
        chunk(&mut out, b"IDAT", &z);
        chunk(&mut out, b"IEND", &[]);
        out
    }
}

fn casing(c: Class) -> u32 {
    match c {
        Class::Dual => 0x8a2a1a,
        Class::A => 0x2a6a3a,
        Class::Main => 0xa0701a,
        Class::Alley => 0x9a968c,
        Class::Track => 0x8a6a40,
        Class::Path => 0x8a6a40,
        _ => 0x8c8c88,
    }
}
fn fill_of(c: Class) -> u32 {
    match c {
        Class::Dual => 0xe8604a,
        Class::A => 0x5fb878,
        Class::Main => 0xf2c14e,
        Class::Alley => 0xcfcabd,
        Class::Track => 0xd9c9a0,
        Class::Path => 0xd9c9a0,
        _ => 0xffffff,
    }
}

/// The rectangle of the map being drawn, and at how many pixels to the metre.
#[derive(Clone, Copy)]
struct View {
    x0: f32,
    z0: f32,
    x1: f32,
    z1: f32,
    scale: f32,
}

impl View {
    /// Whether any of the box `b` (its least x and z, its greatest) is in view.
    fn seen(&self, b: (f32, f32, f32, f32)) -> bool {
        b.2 >= self.x0 && b.0 <= self.x1 && b.3 >= self.z0 && b.1 <= self.z1
    }
}

/// The map of a rectangle at `scale` pixels to the metre. `labels`: 0 none, 1 places and main
/// roads, 2 every street.
pub fn render(net: &Net, x0: f32, z0: f32, x1: f32, z1: f32, scale: f32, labels: u8) -> Image {
    let mut im = Image::new(x0, z0, x1, z1, scale);
    let lay = &net.layout;
    // the land: sea, moor, fields, the districts tinted by kind
    let step = (4.0 * scale).max(1.0) as usize;
    for y in (0..im.h).step_by(step) {
        for x in (0..im.w).step_by(step) {
            let p = [x0 + (x as f32 + step as f32 * 0.5) / scale, z0 + (y as f32 + step as f32 * 0.5) / scale];
            let c = land_colour(lay, p);
            for dy in 0..step {
                for dx in 0..step {
                    im.set((x + dx) as i32, (y + dy) as i32, c);
                }
            }
        }
    }
    let v = View { x0, z0, x1, z1, scale };
    let seen = |b: (f32, f32, f32, f32)| v.seen(b);
    for w in &lay.water {
        im.line(&w.pts, w.width.max(1.5 / scale), 0x7fb2d6);
    }
    // plots
    for p in &net.plots {
        let c = p.corners();
        if !seen(bbox(&c)) {
            continue;
        }
        let (col, house_d) = match p.kind {
            PlotKind::Terrace => (0xb08a78, 8.0),
            PlotKind::Semi | PlotKind::Row => (0xc09a80, 7.5),
            PlotKind::Garages => (0x9a8a80, 6.0),
            PlotKind::Detached => (0xc8a488, 8.0),
            PlotKind::Shop => (0xa87868, 10.0),
            PlotKind::Guest => (0xc0a090, 11.0),
            PlotKind::Shed => (0x9a9aa8, 20.0),
            PlotKind::Cottage => (0xb09880, 7.0),
            PlotKind::Flats => (0x8a8a9a, 18.0),
            PlotKind::Place => (0xe0b8c8, 0.0),
        };
        if p.kind == PlotKind::Place {
            im.fill(&c, col);
            continue;
        }
        if scale >= 1.0 {
            im.fill(&c, 0xd4e2b8);
            for k in 0..4 {
                im.line(&[c[k], c[(k + 1) % 4]], 0.4, 0xa8b890);
            }
        }
        // the house itself: set back a little, at the front of its plot
        let (t, n) = ([-p.nz, p.nx], [p.nx, p.nz]);
        let setback = match p.kind {
            PlotKind::Semi | PlotKind::Row | PlotKind::Detached => 5.3,
            PlotKind::Flats => 8.0,
            PlotKind::Shed => 6.0,
            _ => 0.0,
        };
        let inset = if p.kind == PlotKind::Detached { 1.2 } else { 0.0 };
        let o = add([p.x, p.z], mul(n, setback));
        let h = p.w * 0.5 - inset;
        im.fill(&[add(o, mul(t, -h)), add(o, mul(t, h)), add(add(o, mul(t, h)), mul(n, house_d)), add(add(o, mul(t, -h)), mul(n, house_d))], col);
    }
    for r in &lay.rail {
        im.line(&r.pts, 3.4, 0x3a3a3a);
        im.dashed(&r.pts, 1.6, 0xf0f0f0, 3);
    }
    // roads: casings first, then fills, minor classes under major
    let ids = net.edges_in(x0 - 40.0, z0 - 40.0, x1 + 40.0, z1 + 40.0);
    draw_roads(&mut im, net, &ids, &v);
    if labels > 0 {
        draw_labels(&mut im, net, &ids, &v, labels);
    }
    im
}

/// The colour of the land at `p`: sea, moor, fields, the districts tinted by kind.
fn land_colour(lay: &layout::Layout, p: P) -> u32 {
    match lay.land(p) {
        Land::Sea => 0x9cc4dc,
        Land::Area(a) => match lay.areas[a as usize].kind.as_str() {
            "basin" => 0x9cc4dc,
            "wood" => 0x9fc08a,
            "cemetery" | "allotments" => 0xc4d8a8,
            "works" | "docks" | "prison" | "lot" | "market" | "station" => 0xd6d0cc,
            "carpark" => 0xc8c4c8,
            "newbuild" => 0xcdbb9c,
            "sands" => 0xf0e2b0,
            _ => 0xb9dba0,
        },
        Land::District(d) => match lay.districts[d as usize].pattern {
            layout::Pattern::Works => 0xe3dce4,
            layout::Pattern::Centre => 0xf3e6da,
            layout::Pattern::Terraces => 0xefe9e0,
            _ => 0xf0eee6,
        },
        Land::Country => {
            let r = crate::terrain::ruggedness(p[0], p[1]);
            // a hill's cover (`hill::Hill::cover`)
            let hill = lay.hills.iter().find_map(|h| h.cover(p, super::ground::base_under_hills(p[0], p[1])));
            if let Some(c) = hill.filter(|c| *c != super::hill::Cover::Field) {
                use super::hill::Cover::*;
                match c {
                    Wood => 0x6f9a5c,
                    Bracken => 0xb7c27e,
                    Heather => 0xb59aa6,
                    Bare => 0xd9c7a0,
                    Rock => 0xa49a8c,
                    Field => 0,
                }
            } else if p[0] > lay.shore(p[1]) - 62.0 {
                0xf0e2b0
            } else if r > 0.5 {
                0xd8cfa8
            } else if r > 0.25 {
                0xdfe2b8
            } else {
                0xe4edcf
            }
        }
    }
}

/// The roads `ids` and the junctions in view: casings first, then fills, minor classes under
/// major.
fn draw_roads(im: &mut Image, net: &Net, ids: &[u32], v: &View) {
    let View { x0, z0, x1, z1, scale } = *v;
    let mut order = ids.to_vec();
    order.sort_by_key(|e| std::cmp::Reverse(net.edges[*e as usize].class.rank()));
    for pass in 0..2 {
        for &e in &order {
            let ed = &net.edges[e as usize];
            let w = ed.class.half() * 2.0;
            if pass == 0 {
                im.line(&ed.pts, w + (1.6 / scale).max(1.2), casing(ed.class));
            } else if matches!(ed.class, Class::Track | Class::Path) {
                im.dashed(&ed.pts, w, fill_of(ed.class), 2);
            } else {
                im.line(&ed.pts, w, fill_of(ed.class));
                if ed.class == Class::Dual {
                    im.line(&ed.pts, 1.2, 0x8a2a1a);
                }
            }
        }
        for n in net.nodes_in(x0 - 40.0, z0 - 40.0, x1 + 40.0, z1 + 40.0) {
            let nd = &net.nodes[n as usize];
            let (cx, cy) = im.to([nd.x, nd.z]);
            match nd.kind {
                NodeKind::Roundabout => {
                    if pass == 0 {
                        im.disc(cx, cy, (nd.r + 1.0) * scale, 0x666666);
                    } else {
                        im.disc(cx, cy, nd.r * scale, 0xffffff);
                        im.disc(cx, cy, (nd.r - 7.5).max(1.0) * scale, 0x9fc08a);
                    }
                }
                NodeKind::Head => {
                    if pass == 0 {
                        im.disc(cx, cy, (nd.r + 0.8) * scale, 0x8c8c88);
                    } else {
                        im.disc(cx, cy, nd.r * scale, 0xffffff);
                    }
                }
                NodeKind::Mini if pass == 1 => im.disc(cx, cy, 2.0 * scale, 0x444444),
                NodeKind::Signals if pass == 1 => im.disc(cx, cy, 2.0 * scale, 0xd03020),
                _ => {}
            }
        }
    }
}

/// The names: of each named road among `ids` (`labels` 1: only the main roads), the areas, the
/// districts and the places.
fn draw_labels(im: &mut Image, net: &Net, ids: &[u32], v: &View, labels: u8) {
    let View { x0, z0, x1, z1, scale } = *v;
    let (lay, seen) = (&net.layout, |b: (f32, f32, f32, f32)| v.seen(b));
    // one label per named road at the middle of its longest edge in view
    let mut best: Vec<Option<(f32, P)>> = vec![None; net.names.len()];
    for &e in ids {
        let ed = &net.edges[e as usize];
        if ed.name == 0 || (labels < 2 && ed.class.rank() > 3) {
            continue;
        }
        let m = ed.at(ed.len * 0.5).0;
        if m[0] < x0 + 30.0 || m[0] > x1 - 30.0 || m[1] < z0 + 10.0 || m[1] > z1 - 10.0 {
            continue;
        }
        if best[ed.name as usize].map_or(true, |b| ed.len > b.0) {
            best[ed.name as usize] = Some((ed.len, m));
        }
    }
    let size = if scale >= 1.5 { 2 } else { 1 };
    for (k, b) in best.iter().enumerate() {
        if let Some((_, m)) = b {
            im.text(*m, &net.names[k], size, 0x303030, 0xffffff);
        }
    }
    for a in &lay.areas {
        if seen(a.bb) && !a.name.is_empty() {
            im.text(poly_centroid(&a.poly), &a.name, size, 0x2a5a2a, 0xffffff);
        }
    }
    for d in &lay.districts {
        if seen(d.bb) && labels < 2 {
            im.text(poly_centroid(&d.poly), &d.name, size + 1, 0x7a4a6a, 0xffffff);
        }
    }
    for p in &lay.places {
        im.text([p.x, p.z], &p.name, size, 0x8a1a3a, 0xffffff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(im: &Image, x: usize, y: usize) -> u32 {
        let i = (y * im.w + x) * 3;
        (im.px[i] as u32) << 16 | (im.px[i + 1] as u32) << 8 | im.px[i + 2] as u32
    }

    /// Drawing in map metres: a line is as wide as asked where it runs and nowhere else, a
    /// polygon filled inside and not out, lettering drawn round its point with its halo; nothing
    /// is drawn off the picture.
    #[test]
    fn lines_fills_and_letters_land_where_the_map_says() {
        let mut im = Image::new(100.0, 200.0, 150.0, 240.0, 2.0);
        assert_eq!((im.w, im.h), (100, 80));
        im.line(&[[105.0, 210.0], [145.0, 210.0]], 4.0, 0xff0000);
        assert_eq!(rgb(&im, 50, 20), 0xff0000);
        assert_eq!(rgb(&im, 50, 23), 0xff0000);
        assert_eq!(rgb(&im, 50, 26), 0, "the line is wider than 4 m");
        assert_eq!(rgb(&im, 2, 20), 0, "the line runs past its end");
        im.fill(&[[110.0, 220.0], [130.0, 220.0], [130.0, 235.0], [110.0, 235.0]], 0x00ff00);
        assert_eq!((rgb(&im, 40, 50), rgb(&im, 21, 41), rgb(&im, 59, 69)), (0x00ff00, 0x00ff00, 0x00ff00));
        assert_eq!((rgb(&im, 18, 50), rgb(&im, 62, 50), rgb(&im, 40, 72)), (0, 0, 0));
        im.text([140.0, 230.0], "AB", 1, 0x0000ff, 0xffffff);
        let around = |c: u32| (70..96).flat_map(|x| (54..66).map(move |y| (x, y))).filter(|(x, y)| rgb(&im, *x, *y) == c).count();
        assert!(around(0x0000ff) > 10 && around(0xffffff) > 10, "no letters at their point");
        // off the picture: nothing, and no panic
        im.line(&[[-500.0, -500.0], [-400.0, -400.0]], 3.0, 0xffff00);
        im.text([1000.0, 1000.0], "X", 2, 0xffff00, 0xffff00);
        assert!(!im.px.chunks(3).any(|p| p == [255, 255, 0]));
    }

    /// The PNG is a PNG of this picture: its signature, a header of its size, every chunk's
    /// CRC right, and the stored zlib stream giving back each row of pixels after its filter byte.
    #[test]
    fn the_png_holds_the_picture_byte_for_byte() {
        let mut im = Image::new(0.0, 0.0, 130.0, 300.0, 2.0);
        for (k, p) in im.px.iter_mut().enumerate() {
            *p = (k * 7 % 251) as u8;
        }
        let png = im.png();
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
        let crc = |d: &[u8]| {
            let table: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 })).collect();
            !d.iter().fold(0xffff_ffffu32, |c, b| table[((c ^ *b as u32) & 0xff) as usize] ^ (c >> 8))
        };
        let mut at = 8;
        let mut chunks = vec![];
        while at < png.len() {
            let n = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            let body = &png[at + 4..at + 8 + n];
            assert_eq!(u32::from_be_bytes(png[at + 8 + n..at + 12 + n].try_into().unwrap()), crc(body), "a bad CRC");
            chunks.push((String::from_utf8(body[..4].to_vec()).unwrap(), body[4..].to_vec()));
            at += 12 + n;
        }
        assert_eq!(chunks.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), vec!["IHDR", "IDAT", "IEND"]);
        assert_eq!(chunks[0].1, [&260u32.to_be_bytes()[..], &600u32.to_be_bytes(), &[8, 2, 0, 0, 0]].concat());
        // inflate the stored blocks
        let z = &chunks[1].1;
        let (mut i, mut raw) = (2, vec![]);
        loop {
            let last = z[i] & 1 == 1;
            let n = u16::from_le_bytes([z[i + 1], z[i + 2]]) as usize;
            assert_eq!(!u16::from_le_bytes([z[i + 3], z[i + 4]]) as usize, n);
            raw.extend_from_slice(&z[i + 5..i + 5 + n]);
            i += 5 + n;
            if last {
                break;
            }
        }
        assert!(raw.len() > 65535, "one block only: the test does not cover the split");
        let (mut a, mut b) = (1u32, 0u32);
        for v in &raw {
            a = (a + *v as u32) % 65521;
            b = (b + a) % 65521;
        }
        assert_eq!(&z[i..], &((b << 16) | a).to_be_bytes());
        for y in 0..im.h {
            let row = &raw[y * (im.w * 3 + 1)..(y + 1) * (im.w * 3 + 1)];
            assert_eq!(row[0], 0);
            assert_eq!(&row[1..], &im.px[y * im.w * 3..(y + 1) * im.w * 3], "row {y}");
        }
    }

    /// The town's map: a long main road is drawn in its colour along its middle.
    #[test]
    fn the_map_draws_a_road_in_its_class_colour() {
        let net = net();
        let e = net.edges.iter().filter(|e| e.class == Class::Main).max_by(|a, b| a.len.total_cmp(&b.len)).unwrap();
        let m = e.at(e.len * 0.5).0;
        let im = render(net, m[0] - 40.0, m[1] - 40.0, m[0] + 40.0, m[1] + 40.0, 2.0, 0);
        assert_eq!(rgb(&im, 80, 80), fill_of(Class::Main));
        assert_eq!(fill_of(Class::Street), 0xffffff);
        assert_ne!(casing(Class::Main), fill_of(Class::Main));
    }
}
