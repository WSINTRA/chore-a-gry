//! The match on a pub's outdoor screen (`garden.rs`): the pitch as a camera high on the halfway
//! line sees it, the far touchline narrower than the near, the stripes of the mowing, its lines;
//! the players in their sides' shirts after the ball, the ball, and the score bug in the top
//! corner (the sides, the score, the minute; "GOAL" across the middle when one goes in), all
//! lit from within (`Mat::Glow`) so that it reads at dusk. Made when the camera comes within
//! `NEAR` of a screen while the match is on, hidden otherwise (the screen's black glass is the
//! tile's, `town/pubs.rs`).
use super::*;
use std::f32::consts::TAU;
use crate::matchday::{screens, Telly};
use crate::town::{SCREEN_H, SCREEN_W};

/// Nearer than this the match is drawn.
const NEAR: f32 = 140.0;

struct ScreenGfx {
    root: H,
    players: [H; 10],
    ball: H,
    bug: Option<H>,
    bug_key: String,
    shirts: [u32; 2],
}

#[derive(Default)]
pub(super) struct TellyGfx {
    screens: Vec<Option<ScreenGfx>>,
}

/// The picture's width and height (inside the bezel).
const PW: f32 = SCREEN_W - 0.12;
const PH: f32 = SCREEN_H - 0.12;

/// A point of the pitch (across 0 near .. 1 far touchline, along 0 .. 1 goal to goal) on the
/// picture, in the screen's node (x to the viewer's right, y up, z out of the glass), and how
/// big things are there.
fn on_pitch(across: f32, along: f32) -> (f32, f32, f32) {
    let k = 1.0 - 0.24 * across;
    ((along - 0.5) * PW * 0.94 * k, -PH * 0.5 + 0.06 + across * PH * 0.6, k)
}

fn flat(g: &mut Geo, hex: u32, q: [(f32, f32); 4], z: f32) {
    g.uv_fix = Some(crate::meshgen::pal_uv(hex));
    g.quad(q.map(|(x, y)| v3(x, y, z)), [(0.0, 0.0); 4]);
}

/// The picture that does not move: the far stand, the pitch in stripes, its lines.
fn pitch_geo() -> Geo {
    let mut g = Geo::default();
    let (x0, x1, y0, y1) = (-PW * 0.5, PW * 0.5, -PH * 0.5, PH * 0.5);
    // the far stand and its crowd, dark, flecked
    let (_, top, _) = on_pitch(1.0, 0.0);
    flat(&mut g, 0x1a1c22, [(x0, top), (x1, top), (x1, y1), (x0, y1)], 0.004);
    for k in 0..90u32 {
        let h = crate::math::hash(k as i32, 1, 961);
        let (x, y) = (x0 + (h % 1000) as f32 / 1000.0 * PW, top + 0.02 + ((h >> 10) % 1000) as f32 / 1000.0 * (y1 - top - 0.04));
        let c = [0x6a3a3a, 0x3a4a6a, 0x7a7a6a, 0x5a5a3a][(h >> 20) as usize % 4];
        flat(&mut g, c, [(x - 0.012, y - 0.01), (x + 0.012, y - 0.01), (x + 0.012, y + 0.01), (x - 0.012, y + 0.01)], 0.005);
    }
    // the grass in front of the stand, and the pitch's stripes
    flat(&mut g, 0x1f5a24, [(x0, y0), (x1, y0), (x1, top), (x0, top)], 0.004);
    for s in 0..10 {
        let (a, b) = (s as f32 / 10.0, (s + 1) as f32 / 10.0);
        let p = |c: f32, l: f32| {
            let q = on_pitch(c, l);
            (q.0, q.1)
        };
        flat(&mut g, if s % 2 == 0 { 0x2f7a32 } else { 0x2a6e2e }, [p(0.0, a), p(0.0, b), p(1.0, b), p(1.0, a)], 0.005);
    }
    // the lines: touchlines, goal lines, halfway, the boxes, the centre circle
    let line = |g: &mut Geo, a: (f32, f32), b: (f32, f32)| {
        let (pa, pb) = (on_pitch(a.0, a.1), on_pitch(b.0, b.1));
        let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
        let l = dx.hypot(dy).max(1e-4);
        let w = 0.006;
        let (nx, ny) = (-dy / l * w, dx / l * w);
        flat(g, 0xe8eee8, [(pa.0 - nx, pa.1 - ny), (pb.0 - nx, pb.1 - ny), (pb.0 + nx, pb.1 + ny), (pa.0 + nx, pa.1 + ny)], 0.006);
    };
    for (a, b) in [((0.0, 0.0), (0.0, 1.0)), ((1.0, 0.0), (1.0, 1.0)), ((0.0, 0.0), (1.0, 0.0)), ((0.0, 1.0), (1.0, 1.0)), ((0.0, 0.5), (1.0, 0.5))] {
        line(&mut g, a, b);
    }
    for end in [0.0f32, 1.0] {
        let d = if end == 0.0 { 1.0 } else { -1.0 };
        let (a, b) = (end + d * 0.16, end + d * 0.06);
        line(&mut g, (0.22, end), (0.22, a));
        line(&mut g, (0.78, end), (0.78, a));
        line(&mut g, (0.22, a), (0.78, a));
        line(&mut g, (0.38, end), (0.38, b));
        line(&mut g, (0.62, end), (0.62, b));
        line(&mut g, (0.38, b), (0.62, b));
        // the goal, a white frame stood on the line
        let (p, q) = (on_pitch(0.45, end), on_pitch(0.55, end));
        flat(&mut g, 0xf4f4f4, [(p.0 - 0.004, p.1), (p.0 + 0.004, p.1), (q.0 + 0.004, q.1 + 0.04), (q.0 - 0.004, q.1 + 0.04)], 0.007);
    }
    let n = 24;
    for k in 0..n {
        let (a0, a1) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
        line(&mut g, (0.5 + 0.14 * a0.cos(), 0.5 + 0.09 * a0.sin()), (0.5 + 0.14 * a1.cos(), 0.5 + 0.09 * a1.sin()));
    }
    g
}

/// The score bug (and "GOAL" across the picture just after one): white capitals on dark bars.
fn bug_geo(tv: &Telly) -> Geo {
    let mut g = Geo::default();
    let text = |g: &mut Geo, s: &str, x0: f32, ytop: f32, px: f32, hex: u32| {
        let mut x = x0;
        for ch in s.chars() {
            if let Some(rows) = crate::tex::glyph_rows(ch) {
                for (r, bits) in rows.iter().enumerate() {
                    for c in 0..5 {
                        if bits & (0x10 >> c) != 0 {
                            let (a, b) = (x + c as f32 * px, ytop - r as f32 * px);
                            flat(g, hex, [(a, b - px), (a + px, b - px), (a + px, b), (a, b)], 0.012);
                        }
                    }
                }
            }
            x += 6.0 * px;
        }
    };
    let px = 0.011;
    let s = format!("{} {}-{} {}", tv.sides[0], tv.score[0], tv.score[1], tv.sides[1]);
    let (x0, y0) = (-PW * 0.5 + 0.05, PH * 0.5 - 0.05);
    let w = s.chars().count() as f32 * 6.0 * px + 0.04;
    flat(&mut g, 0x101418, [(x0, y0 - 9.0 * px), (x0 + w, y0 - 9.0 * px), (x0 + w, y0), (x0, y0)], 0.010);
    // the sides' colours by their names
    for (k, c) in tv.shirts.iter().enumerate() {
        let x = x0 + 0.02 + if k == 0 { 0.0 } else { 8.0 * 6.0 * px };
        flat(&mut g, *c, [(x, y0 - 8.6 * px), (x + 3.0 * 6.0 * px - px, y0 - 8.6 * px), (x + 3.0 * 6.0 * px - px, y0 - 8.0 * px), (x, y0 - 8.0 * px)], 0.011);
    }
    text(&mut g, &s, x0 + 0.02, y0 - px, px, 0xf4f4f0);
    let m = format!("{}'", tv.minute);
    let mx = x0 + w + 0.01;
    let mw = m.chars().count() as f32 * 6.0 * px + 0.03;
    flat(&mut g, 0xe8e8e0, [(mx, y0 - 9.0 * px), (mx + mw, y0 - 9.0 * px), (mx + mw, y0), (mx, y0)], 0.010);
    text(&mut g, &m, mx + 0.015, y0 - px, px, 0x101418);
    if tv.since_goal < 4.0 {
        let big = 0.034;
        let w = 4.0 * 6.0 * big;
        flat(&mut g, 0x101418, [(-w * 0.5 - 0.06, -0.16), (w * 0.5 + 0.03, -0.16), (w * 0.5 + 0.03, 0.14), (-w * 0.5 - 0.06, 0.14)], 0.0105);
        text(&mut g, "GOAL", -w * 0.5, 0.11, big, 0xffe24a);
    }
    g
}

/// A small upright mark on the picture, `w` by `h`, its foot at the origin.
fn mark(hex: u32, w: f32, h: f32) -> Geo {
    let mut g = Geo::default();
    flat(&mut g, hex, [(-w * 0.5, 0.0), (w * 0.5, 0.0), (w * 0.5, h), (-w * 0.5, h)], 0.0);
    g
}

/// The screens' posing (`render::POSING`).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Street, |r, cx| r.telly.sync(cx.scene, &r.mats, cx.sim, cx.sim.shot().pos))];

impl TellyGfx {
    pub(super) fn sync(&mut self, scene: &mut Scene, mats: &Mats, sim: &Sim, cam: V3) {
        let list = screens();
        if self.screens.len() < list.len() {
            self.screens.resize_with(list.len(), || None);
        }
        let on = crate::matchday::on(sim.hour);
        let tv = sim.crowd.showing(sim.time);
        let glow = |g: Geo| vec![(g.build(), mats.glow.clone())];
        for (i, sc) in list.iter().enumerate() {
            let near = on && (sc.x - cam.x).hypot(sc.z - cam.z) < NEAR;
            if !near {
                if let Some(s) = self.screens[i].take() {
                    scene.remove(s.root);
                }
                continue;
            }
            // a new match in other shirts: the players made again
            if self.screens[i].as_ref().is_some_and(|s| s.shirts != tv.shirts) {
                if let Some(s) = self.screens[i].take() {
                    scene.remove(s.root);
                }
            }
            let s = self.screens[i].get_or_insert_with(|| {
                let root = pivot(scene);
                set(scene, root, v3(sc.x, sc.y, sc.z), rot_y(sc.face[0].atan2(sc.face[1])));
                let pitch = mesh_node(scene, glow(pitch_geo()), false);
                scene.link(pitch, root);
                let players = std::array::from_fn(|k| {
                    let n = mesh_node(scene, glow(mark(tv.shirts[k / 5], 0.034, 0.07)), false);
                    scene.link(n, root);
                    n
                });
                let ball = mesh_node(scene, glow(mark(0xffffff, 0.016, 0.016)), false);
                scene.link(ball, root);
                ScreenGfx { root, players, ball, bug: None, bug_key: String::new(), shirts: tv.shirts }
            });
            for (k, p) in tv.players.iter().enumerate() {
                let (x, y, size) = on_pitch(p.0, p.1);
                scene.node(s.players[k]).set_position(v3(x, y, 0.008 + 0.0004 * k as f32)).set_scale(v3(size, size, 1.0));
            }
            let (bx, by, bs) = on_pitch(tv.ball.0, tv.ball.1);
            scene.node(s.ball).set_position(v3(bx, by + 0.004, 0.0125)).set_scale(v3(bs, bs, 1.0));
            let key = format!("{:?}{:?}{}{}", tv.sides, tv.score, tv.minute, tv.since_goal < 4.0);
            if key != s.bug_key {
                if let Some(b) = s.bug.take() {
                    scene.remove(b);
                }
                let b = mesh_node(scene, glow(bug_geo(&tv)), false);
                scene.link(b, s.root);
                s.bug = Some(b);
                s.bug_key = key;
            }
        }
    }
}
