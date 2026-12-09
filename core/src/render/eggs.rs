//! The three eggs' things (`eggs.rs`; what to draw is `Render::eggs_show`, handed over by the
//! feature each frame):
//!
//! - the clock trees. A map cell's trees are three nodes (one a level of detail) drawn with the
//!   trees' atlas; while the trees are soft each has a twin beside it, the same mesh (shared, so
//!   nothing is built or uploaded) drawn with the clock trees' atlas (`T_SOFTTREES`: the same
//!   layout, silver bark, soft watches where the sprays of leaves were), and is itself hidden.
//!   `NEAR_CELLS` cells a frame are changed, the nearest first, so the hour comes over the woods
//!   from where he stands and goes the same way, and no frame does more than make a few nodes.
//!   Beyond the loaded cells the far map's woods are blobs in a few greens: its chunks' trees are
//!   made again in the watches' colours (`soften`), `FAR_CHUNKS` chunks a frame (`render/far.rs`);
//! - the mushrooms growing in the tiles round him, and the bag of dust;
//! - the Genie's funnel: two ribbons of smoke wound round the one his figure has, turning against
//!   each other and wobbling, wisps of smoke going up it, and him lifted off the ground and
//!   leaning the way he goes (a pose of its own over the figure's, after it: nothing of the walk
//!   is changed), and his arms, which hang and drift where a walker's would swing (`arms`);
//! - the arcade's set piece (`eggs/arcade.rs`): the lightning, the ball of light, the two's
//!   moves (`arcade.rs` here).
use crate::footing::{self, Asker, Hint};
use super::*;
use crate::eggs::{Drawn, Show};
use crate::tex::{T_DIAL, T_SOFTTREES, T_TREES};
use std::f32::consts::TAU;

mod arcade;

/// Map cells whose trees are changed in a frame (each two or three nodes made or taken away).
const NEAR_CELLS: usize = 3;
/// Chunks of the far map whose woods are made again in a frame (`far.rs`).
pub(super) const FAR_CHUNKS: usize = 1;
/// The mushrooms and the bag are drawn within this of him.
const NEAR: f32 = 140.0;
/// The far woods in the soft hour: enamel, brass and silver for the greens.
const SOFT_FAR: [u32; 3] = [0xcfc5a4, 0xa98a45, 0x9a968c];
/// The mushroom: its stalk, and the glow under its cap after dark.
const STALK: u32 = 0xe9e2cf;
const GILLS: u32 = 0x8a7a5c;
const LUME: u32 = 0x8fd0a0;
/// The bag: sackcloth, its string, and the dust.
const SACK: u32 = 0xb5a682;
const STRING: u32 = 0x6b5a3c;
const DUST: u32 = 0xf2efe6;
/// The funnel's ribbons: soot and sulphur.
const SOOT: u32 = 0x34312d;
const SULPHUR: u32 = 0x7d7350;
/// How high the Genie rides over the ground, and how far he bobs.
const HOVER: (f32, f32) = (0.14, 0.05);
/// The Genie's arms as he floats, radians: out from his trunk, the elbow's bend, how far each
/// drifts, and how far they trail behind him at a run.
const ARMS: (f32, f32, f32, f32) = (0.11, 0.2, 0.035, 0.12);

#[derive(Default)]
pub(crate) struct EggsGfx {
    /// The cells whose trees are drawn soft: the cell's node, and each tree node with its twin.
    soft: HashMap<(i32, i32), (H, Vec<(H, H)>)>,
    /// The mushrooms drawn, by name (`eggs::mushroom::key`), what they were made for, and their
    /// mesh.
    mush: HashMap<(i32, i32), H>,
    mush_for: Option<((i32, i32), bool, usize)>,
    mush_surf: Option<Surfs>,
    bag: Option<(H, (f32, f32))>,
    /// The funnel's two ribbons.
    tail: Option<[H; 2]>,
    /// How far the Genie's arms are his own (hanging) and not the figure's, 0..1, eased.
    arms: f32,
    /// The arcade's things.
    arcade: arcade::ArcadeGfx,
}

/// The eggs' posing (`render::POSING`): after the player's and the effects' (the funnel is hung
/// on his figure as posed; its wisps are added to the frame's sprites).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Player, |r, cx| {
    if let Some(show) = r.handed.take::<Show>() {
        r.eggs_show = show;
    }
    let show = r.eggs_show.clone();
    r.far.soft = show.soft;
    let Render { eggs, cells, mats, player, time, humans, .. } = r;
    eggs.trees(cx.scene, cells, cx.sim, show.soft);
    eggs.mushrooms(cx.scene, mats, cx.sim, &show);
    eggs.the_bag(cx.scene, mats, cx.sim, show.bag);
    eggs.funnel(cx.scene, mats, cx.sim, player, *time, show.genie, (cx.load.carrying, cx.dt));
    eggs.arcade.pose(cx.scene, mats, humans, &show.arcade, *time);
})];

impl Render {
    /// How much is drawn soft now, for the feature's snapshot.
    pub(crate) fn eggs_drawn(&self) -> Drawn {
        Drawn { cells: self.eggs.soft.values().filter(|c| !c.1.is_empty()).count() as u32, chunks: self.far.chunks.values().filter(|c| c.soft).count() as u32 }
    }
}

/// The far map's woods in the clock trees' colours: every vertex in one of the blobs' greens
/// (`town::BLOB_PINE`, `BLOB_LEAF`) put in enamel, brass or silver. (Hedges and walls are in
/// other colours and stay as they are.)
pub(super) fn soften(g: &mut Geo) {
    let from: Vec<(f32, f32)> = crate::town::BLOB_PINE.iter().chain(crate::town::BLOB_LEAF.iter()).map(|h| meshgen::pal_uv(*h)).collect();
    let to: Vec<(f32, f32)> = SOFT_FAR.iter().map(|h| meshgen::pal_uv(*h)).collect();
    for v in &mut g.v {
        if let Some(k) = from.iter().position(|f| (f.0 - v.tex_coord.x).abs() < 1e-4 && (f.1 - v.tex_coord.y).abs() < 1e-4) {
            let t = to[k % to.len()];
            v.tex_coord.x = t.0;
            v.tex_coord.y = t.1;
        }
    }
}

/// A quad seen from the side its normals point to.
fn quad_out(g: &mut Geo, p: [V3; 4], uv: [(f32, f32); 4], n: [V3; 4]) {
    let face = (p[1] - p[0]).cross(&(p[2] - p[0])) + (p[2] - p[0]).cross(&(p[3] - p[0]));
    if face.dot(&(n[0] + n[1] + n[2] + n[3])) >= 0.0 {
        g.quad_n(p, uv, n);
    } else {
        g.quad_n([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]], [n[3], n[2], n[1], n[0]]);
    }
}

/// A mushroom, its foot at the origin: a pale stalk, and for a cap a little watch face gone soft
/// (`T_DIAL`), drooping at its edge, a faint glow under it after dark.
fn mushroom_parts() -> Parts {
    let mut p = Parts::default();
    let (h, r) = (0.2, 0.15);
    p.col(STALK).prism(&Matrix4::new_translation(&v3(0.0, 0.0, 0.0)), 0.03, 0.022, h, 8, false);
    p.col(GILLS).prism(&Matrix4::new_translation(&v3(0.0, h - 0.035, 0.0)), 0.03, r * 0.82, 0.035, 12, false);
    p.lamp(LUME).prism(&Matrix4::new_translation(&v3(0.0, h - 0.05, 0.0)), 0.034, 0.05, 0.012, 8, false);
    // the cap: rings out from its middle, falling away and drooping unevenly at the rim
    let (rings, sectors) = (5, 14);
    let at = |i: usize, j: usize| {
        let rho = i as f32 / rings as f32;
        let th = j as f32 / sectors as f32 * TAU;
        let droop = 0.085 * rho * rho * (1.0 + 0.45 * (2.0 * th + 0.6).sin() * rho);
        let pos = v3(r * rho * th.sin(), h + 0.05 - droop, r * rho * th.cos());
        let n = v3(th.sin() * rho, 1.2 - 0.6 * rho, th.cos() * rho).normalize();
        (pos, n, (0.5 + 0.5 * rho * th.sin(), 0.5 - 0.5 * rho * th.cos()))
    };
    let cap = p.tex(T_DIAL);
    for i in 0..rings {
        for j in 0..sectors {
            let c = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
            quad_out(cap, c.map(|x| x.0), c.map(|x| x.2), c.map(|x| x.1));
        }
    }
    p
}

/// The bag of dust, its foot at the origin: a small sack slumped on its side, tied at the neck,
/// and a little white dust spilt by it.
fn bag_parts() -> Parts {
    let mut p = Parts::default();
    p.col(SACK).ball(v3(0.0, 0.11, 0.0), v3(0.17, 0.115, 0.13), 10, 6, meshgen::pal_uv(SACK));
    p.col(SACK).ball(v3(0.16, 0.13, 0.0), v3(0.06, 0.05, 0.05), 8, 5, meshgen::pal_uv(SACK));
    p.col(STRING).ball(v3(0.125, 0.125, 0.0), v3(0.018, 0.058, 0.058), 8, 5, meshgen::pal_uv(STRING));
    p.col(DUST).ball(v3(0.3, 0.004, 0.05), v3(0.13, 0.008, 0.1), 10, 3, meshgen::pal_uv(DUST));
    p.col(DUST).ball(v3(0.21, 0.02, 0.0), v3(0.05, 0.03, 0.045), 8, 4, meshgen::pal_uv(DUST));
    p
}

/// One of the funnel's ribbons, its point at the origin: a band wound `turns` times up round the
/// funnel's shape, seen from both sides.
fn ribbon(hex: u32, turns: f32, width: f32, out: f32) -> Parts {
    let mut p = Parts::default();
    let g = p.col(hex);
    let n = 64;
    let at = |k: usize, up: f32| {
        let t = k as f32 / n as f32;
        // (from its point up to under the rope round his waist, thinning at both ends)
        let y = 0.05 + 0.74 * t + up * (4.0 * t * (1.0 - t)).min(1.0);
        let rad = (0.03 + 0.19 * t * t) * out;
        let a = t * turns * TAU;
        (v3(rad * a.cos(), y, rad * a.sin()), v3(a.cos(), 0.25, a.sin()).normalize())
    };
    for k in 0..n {
        let c = [at(k, 0.0), at(k + 1, 0.0), at(k + 1, width), at(k, width)];
        let (pos, nm) = (c.map(|x| x.0), c.map(|x| x.1));
        g.quad_n(pos, [(0.0, 0.0); 4], nm);
        g.quad_n([pos[3], pos[2], pos[1], pos[0]], [(0.0, 0.0); 4], [nm[3], nm[2], nm[1], nm[0]]);
    }
    p
}

impl EggsGfx {
    /// The loaded cells' trees: clock trees while `soft`, a few cells a frame, nearest first.
    fn trees(&mut self, scene: &mut Scene, cells: &HashMap<(i32, i32), H>, sim: &Sim, soft: bool) {
        // (a cell dropped, or built again, took its twins with it)
        self.soft.retain(|k, c| cells.get(k) == Some(&c.0));
        let (px, pz) = (sim.posing().him.x, sim.posing().him.z);
        let d2 = |k: &(i32, i32)| {
            let (x, z) = (crate::grid::road_x(k.0) + crate::grid::CELL * 0.5 - px, crate::grid::road_z(k.1) + crate::grid::CELL * 0.5 - pz);
            x * x + z * z
        };
        if soft {
            let mut todo: Vec<(i32, i32)> = cells.keys().filter(|k| !self.soft.contains_key(k)).copied().collect();
            todo.sort_by(|a, b| d2(a).total_cmp(&d2(b)).then(a.cmp(b)));
            let mut made = 0;
            for k in todo {
                if made >= NEAR_CELLS {
                    break;
                }
                let cell = cells[&k];
                let from: Vec<(H, Mesh, Option<(f32, f32)>)> = scene
                    .children(cell)
                    .iter()
                    .filter_map(|c| {
                        let n = scene.get(*c)?;
                        (n.surfs.len() == 1 && n.surfs[0].1 == Mat::Tex(T_TREES)).then(|| (*c, n.surfs[0].0.clone(), n.range))
                    })
                    .collect();
                let mut twins = vec![];
                for (tree, mesh, range) in from {
                    let twin = mesh_node(scene, vec![(mesh, Mat::Tex(T_SOFTTREES))], true);
                    scene.node(twin).range = range;
                    scene.link(twin, cell);
                    scene.node(tree).set_visibility(false);
                    twins.push((tree, twin));
                }
                made += !twins.is_empty() as usize;
                self.soft.insert(k, (cell, twins));
            }
        } else if !self.soft.is_empty() {
            let mut back: Vec<(i32, i32)> = self.soft.keys().copied().collect();
            back.sort_by(|a, b| d2(a).total_cmp(&d2(b)).then(a.cmp(b)));
            let mut made = 0;
            for k in back {
                if made >= NEAR_CELLS {
                    break;
                }
                let (_, twins) = self.soft.remove(&k).expect("a cell drawn soft");
                made += !twins.is_empty() as usize;
                for (tree, twin) in twins {
                    scene.remove(twin);
                    if scene.get(tree).is_some() {
                        scene.node(tree).set_visibility(true);
                    }
                }
            }
        }
    }

    /// The mushrooms in the tiles round him that have not been picked (none while the trees are
    /// soft): made again only when he changes tile or one is picked.
    fn mushrooms(&mut self, scene: &mut Scene, mats: &Mats, sim: &Sim, show: &Show) {
        let cell = crate::grid::cell_of(sim.posing().him.x, sim.posing().him.z);
        let made_for = (cell, show.soft, show.picked.len());
        if self.mush_for == Some(made_for) {
            return;
        }
        self.mush_for = Some(made_for);
        let mut want: HashMap<(i32, i32), [f32; 2]> = HashMap::new();
        if !show.soft {
            for j in cell.1 - 1..=cell.1 + 1 {
                for i in cell.0 - 1..=cell.0 + 1 {
                    for p in crate::town::mushrooms::spots(i, j) {
                        let k = crate::eggs::mushroom::key(p);
                        if !show.picked.contains(&k) {
                            want.insert(k, p);
                        }
                    }
                }
            }
        }
        let gone: Vec<(i32, i32)> = self.mush.keys().filter(|k| !want.contains_key(k)).copied().collect();
        for k in gone {
            scene.remove(self.mush.remove(&k).expect("a mushroom drawn"));
        }
        for (k, p) in want {
            if self.mush.contains_key(&k) {
                continue;
            }
            let surf = self.mush_surf.get_or_insert_with(|| parts_surfaces(mats, mushroom_parts())).clone();
            let h = mesh_node(scene, surf, true);
            let turn = crate::math::hash(k.0, k.1, 997) % 628;
            set(scene, h, v3(p[0], ground_y(p[0], p[1]) - 0.01, p[1]), rot_y(turn as f32 / 100.0));
            scene.node(h).range = Some((0.0, NEAR));
            self.mush.insert(k, h);
        }
    }

    /// The bag of dust where it lies, while it is there and he is near.
    fn the_bag(&mut self, scene: &mut Scene, mats: &Mats, sim: &Sim, bag: Option<(f32, f32)>) {
        let (x, z) = bag.unwrap_or((0.0, 0.0));
        let near = (x - sim.posing().him.x).hypot(z - sim.posing().him.z) < NEAR;
        match (self.bag, bag.is_some() && near) {
            (None, true) => {
                let h = parts_node(scene, mats, bag_parts(), true);
                set(scene, h, v3(x, footing::at(x, z, Asker::Feet, Hint::NONE).y, z), rot_y(0.7));
                self.bag = Some((h, (x, z)));
            }
            // (gone, or it has been tucked in against its wall since it was drawn)
            (Some((h, at)), on) if !on || at != (x, z) => {
                scene.remove(h);
                self.bag = None;
            }
            _ => {}
        }
    }

    /// The Genie's funnel under him, and him riding on it.
    fn funnel(&mut self, scene: &mut Scene, mats: &Mats, sim: &Sim, figure: &HumanGfx, t: f32, genie: bool, (carrying, dt): (bool, f32)) {
        let root = figure.root;
        let p = sim.posing().him;
        let on = genie && p.look == Some(CastId::Genie) && p.car.is_none() && p.rag.is_none() && !p.dead;
        if !on {
            if let Some(tail) = self.tail.take() {
                for h in tail {
                    scene.remove(h);
                }
            }
            self.arms = 0.0;
            return;
        }
        self.arms(scene, sim, figure, t, carrying, dt);
        // his own pose, over the figure's: lifted, bobbing, leaning into the way he goes
        let lean = 0.16 * (p.speed / 4.2).min(1.6);
        let (pos, rot) = {
            let n = scene.node(root);
            n.pos.y += HOVER.0 + HOVER.1 * (t * 2.3).sin();
            n.rot *= rot_x(lean) * rot_z(0.03 * (t * 1.7).sin());
            (n.pos, n.rot)
        };
        let tail = *self.tail.get_or_insert_with(|| [parts_node(scene, mats, ribbon(SOOT, 2.6, 0.075, 1.2), false), parts_node(scene, mats, ribbon(SULPHUR, 1.9, 0.05, 1.42), false)]);
        // (his figure is drawn a little over life size: the ribbons with it)
        let size = Look::Cast(CastId::Genie).size();
        for (k, (h, spin)) in tail.into_iter().zip([5.2f32, -3.6]).enumerate() {
            let wob = rot_x(0.07 * (t * 3.1 + k as f32).sin()) * rot_z(0.07 * (t * 2.3 + 1.7 * k as f32).cos());
            let n = scene.node(h);
            n.pos = pos;
            n.rot = rot * wob * rot_y(t * spin);
            n.scale = v3(size, size, size);
        }
        // wisps going up the funnel and round it, thinning as they rise
        let up = rot * V3::y();
        for k in 0..10 {
            let f = (t * 0.55 + k as f32 / 10.0).fract();
            let a = k as f32 * 2.4 + t * 4.0;
            let rad = 0.06 + 0.24 * f;
            let at = pos + up * (0.08 + 0.95 * f) * size + rot * v3(a.cos() * rad, 0.0, a.sin() * rad);
            let shade = 0.36 + 0.2 * f;
            scene.sprites.push(crate::gfx::Sprite {
                kind: crate::gfx::SpriteKind::Smoke,
                pos: at,
                axis: V3::zeros(),
                size: 0.09 + 0.16 * f,
                rot: a,
                age: 0.3 + 0.4 * f,
                seed: k as f32 / 10.0,
                color: [shade, shade * 0.95, shade * 0.78, 0.5 * (1.0 - f) * (f * 6.0).min(1.0)],
                glow: [0.0; 4],
            });
        }
    }
}

impl EggsGfx {
    /// The Genie's arms, over the figure's: where a walker's would swing to his stride (stood,
    /// walking, running) they hang a little out from his trunk, drift, and trail as he goes.
    /// Whatever else has his hands keeps them (his fists up, a gun aimed, a gesture, a bale, a
    /// climb up onto something, a jump, a roll, the water): eased between the two.
    fn arms(&mut self, scene: &mut Scene, sim: &Sim, g: &HumanGfx, t: f32, carrying: bool, dt: f32) {
        use crate::sim::moves::Move;
        let p = sim.posing().him;
        let boxing = crate::fight::of(sim).fists && crate::boxing::pose(&crate::fight::of(sim).me, t).is_some();
        let free = p.aim_t <= 0.0 && !boxing && p.perf.gesture == 0 && p.perf.pose == 0 && p.board.is_none() && !carrying && !p.moves.swim && matches!(p.moves.state, Move::Ground | Move::Land);
        self.arms += (if free { 1.0 } else { 0.0 } - self.arms) * (dt * 9.0).min(1.0);
        if self.arms < 1e-3 {
            return;
        }
        let (out, bend, drift, trail) = ARMS;
        let back = trail * (p.speed / 6.0).min(1.0);
        for k in 0..2 {
            let sx = if k == 0 { 1.0 } else { -1.0 };
            let ph = k as f32 * 2.1;
            let ua = rot_z(sx * (out + drift * (t * 0.7 + ph).sin())) * rot_x(back + drift * (t * 0.9 + 1.3 * ph).sin());
            let fa = rot_x(-(bend + drift * (t * 1.1 + ph).cos()));
            for (h, q) in [(g.arm[k], ua), (g.fore[k], fa)] {
                let n = scene.node(h);
                n.rot = blend(n.rot, q, self.arms);
            }
        }
        pose_helpers(scene, g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The far woods' greens go to the watches' colours and nothing else moves.
    #[test]
    fn the_far_woods_take_the_watches_colours() {
        let mut g = Geo::default();
        let other = meshgen::pal_uv(0x7a2e26);
        for hex in crate::town::BLOB_PINE.iter().chain(crate::town::BLOB_LEAF.iter()) {
            g.ball(V3::zeros(), v3(1.0, 1.0, 1.0), 6, 4, meshgen::pal_uv(*hex));
        }
        g.ball(V3::zeros(), v3(1.0, 1.0, 1.0), 6, 4, other);
        let before: Vec<V3> = g.v.iter().map(|v| v.position).collect();
        soften(&mut g);
        let soft: Vec<(f32, f32)> = SOFT_FAR.iter().map(|h| meshgen::pal_uv(*h)).collect();
        let is = |v: &meshgen::Vertex, c: (f32, f32)| (v.tex_coord.x - c.0).abs() < 1e-5 && (v.tex_coord.y - c.1).abs() < 1e-5;
        let n_other = g.v.iter().filter(|v| is(v, other)).count();
        assert!(n_other > 0 && g.v.iter().all(|v| is(v, other) || soft.iter().any(|c| is(v, *c))));
        assert_eq!(n_other * 8, g.v.len());
        assert!(g.v.iter().zip(&before).all(|(v, p)| v.position == *p));
    }

    /// A cell's trees get their twins a few cells a frame, share their meshes with them, and
    /// are themselves again when the hour has gone; a dropped cell takes its twins with it.
    #[test]
    fn the_trees_change_a_few_cells_a_frame_and_change_back() {
        let l = crate::clocks::layout().unwrap();
        let mut sim = Sim::new(5);
        sim.stand(l.c[0] + 30.0, l.c[1], 0.0);
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene);
        r.sync(&mut scene, &mut sim, 1.0 / 60.0);
        let nodes = scene.len();
        let wooded = |r: &Render, scene: &Scene| r.cells.values().filter(|c| scene.children(**c).iter().any(|n| scene.get(*n).is_some_and(|n| n.surfs.len() == 1 && n.surfs[0].1 == Mat::Tex(T_TREES)))).count();
        let cells = wooded(&r, &scene);
        assert!(cells > 6, "{cells} wooded cells loaded round the clearing");
        r.eggs_show.soft = true;
        r.sync(&mut scene, &mut sim, 1.0 / 60.0);
        assert_eq!(r.eggs_drawn().cells as usize, NEAR_CELLS, "a few cells a frame");
        let mut frames = 1;
        while (r.eggs_drawn().cells as usize) < cells {
            r.sync(&mut scene, &mut sim, 1.0 / 60.0);
            frames += 1;
            assert!(frames < 400);
        }
        assert!(frames >= cells / NEAR_CELLS);
        // each tree node hidden, its twin drawn with the same mesh in the clock trees' atlas
        for (_, twins) in r.eggs.soft.values() {
            for (tree, twin) in twins {
                let (a, b) = (scene.get(*tree).unwrap(), scene.get(*twin).unwrap());
                assert!(!a.visible && b.visible && a.range == b.range);
                assert!(Arc::ptr_eq(&a.surfs[0].0, &b.surfs[0].0) && b.surfs[0].1 == Mat::Tex(T_SOFTTREES));
            }
        }
        assert!(scene.len() > nodes);
        // the far map's chunks follow, one a frame
        for _ in 0..200 {
            r.sync(&mut scene, &mut sim, 1.0 / 60.0);
        }
        assert!(r.eggs_drawn().chunks > 0 && r.far.chunks.values().all(|c| c.soft));
        // and back
        r.eggs_show.soft = false;
        for _ in 0..400 {
            r.sync(&mut scene, &mut sim, 1.0 / 60.0);
        }
        assert_eq!(r.eggs_drawn(), Drawn::default());
        assert_eq!(scene.len(), nodes, "every twin taken away");
        assert!(r.cells.values().all(|c| scene.children(*c).iter().all(|n| scene.get(*n).unwrap().visible || scene.get(*n).unwrap().surfs.is_empty() || scene.get(*n).unwrap().surfs[0].1 != Mat::Tex(T_TREES))));
    }
}
