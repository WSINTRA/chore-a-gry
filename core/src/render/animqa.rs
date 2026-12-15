//! The animation audit's pose layer (harness/docs/anim.md): every animated action the game has
//! (`checks.rs`) played headless on a fresh game at the harness's fixed step, every frame of the
//! figure as drawn read out of the scene (`rec.rs`, `props.rs`) and measured (`measure.rs`). It
//! writes one line a measure; `node harness/anim.mjs` compares them with the baseline
//! (`harness/anim/baseline.txt`) and writes the report. Run by hand, never by `cargo test`'s
//! default run (the test is ignored), and never in the deploy:
//!
//!     ANIMQA_OUT=../harness/out/anim/pose.txt cargo test -p chore_core --release --lib animqa -- --ignored --nocapture
//!
//! `ANIMQA_ONLY=moto.*,foot.run` plays only the plays with a check of those names (a trailing
//! `*` matches the rest); `ANIMQA_THREADS` how many games at once (each play is its own fresh
//! game, so the order and the threads change nothing).
mod checks;
mod measure;
mod props;
mod rec;

use checks::{Kind, Play, View};
use measure::{m, Better, M};
use crate::math::V3;
use rec::{Played, Who, PELVIS, SOLE, WRIST};

fn wanted(name: &str, id: &str, only: &[String]) -> bool {
    only.is_empty()
        || only.iter().any(|o| match o.strip_suffix('*') {
            Some(pre) => name.starts_with(pre) || id.starts_with(pre),
            None => name == o || id == o,
        })
}

/// The measures of one check.
fn measure_view(p: &Played, v: &View, who: Who) -> Vec<M> {
    let mut out = vec![];
    let f = measure::window(p, v.from, v.to);
    let figs = f.iter().filter(|x| x.fig.is_some()).count();
    let props = f.iter().filter(|x| x.prop.is_some()).count();
    let driven = p.mark(v.from).is_some() && v.to.is_none_or(|t| p.mark(t).is_some()) && f.len() > 3 && (figs > 3 || (v.kind == Kind::Animal && props > 3));
    out.push(m("driven", driven as u8 as f32, "", Better::Higher, if driven { String::new() } else { format!("frames {} figure {} prop {} timeouts {:?}", f.len(), figs, props, p.timeouts) }));
    if !driven {
        return out;
    }
    // (a wait in the play that never came: the play went on, so its checks may measure
    // something else than they say)
    out.push(m("timeouts", p.timeouts.len() as f32, "", Better::Lower, p.timeouts.join("; ")));
    if figs > 3 {
        measure::pops(f, &mut out);
        measure::rot_pops(f, &mut out);
        measure::jerk(f, &mut out);
        measure::sanity(f, &mut out);
        measure::hand_goals(f, &mut out);
        measure::screen(f, &mut out);
        measure::liveliness(f, &mut out);
        // (a police truncheon in his hand: clear of himself)
        measure::stick(f, &mut out);
    }
    let afoot: Vec<rec::Frame> = f.iter().filter(|x| !x.seated && !x.rag).cloned().collect();
    match v.kind {
        Kind::Foot => {
            measure::feet(f, &mut out);
            if matches!(who, Who::Player | Who::LastPed | Who::Foe) {
                measure::drawn_off(f, &mut out);
            }
            measure::facing(f, &mut out);
            measure::head_shake(f, &mut out);
        }
        Kind::Still => measure::feet(f, &mut out),
        Kind::Board => {
            if afoot.len() > 30 {
                measure::feet(&afoot, &mut out);
            }
        }
        Kind::Rag => measure::feet(f, &mut out),
        Kind::Ride => {
            measure::contacts(f, &[("grip_l", WRIST[0], "grip_l"), ("grip_r", WRIST[1], "grip_r"), ("seat", PELVIS, "seat"), ("peg_l", SOLE[0], "peg_l"), ("peg_r", SOLE[1], "peg_r")], &mut out);
            measure::prop_ground(f, &mut out, "wheel");
            measure::lean(f, &mut out, true);
            measure::lean_named(f, &mut out, false, "body_");
            measure::rider_sway(f, &mut out);
            measure::head_shake(f, &mut out);
        }
        Kind::Seated => {
            measure::contacts(f, &[("seat", PELVIS, "seat")], &mut out);
            measure::head_shake(f, &mut out);
        }
        Kind::Shafts => {
            measure::contacts(f, &[("seat", PELVIS, "seat")], &mut out);
            measure::prop_ground(f, &mut out, "hoof_wheel");
            measure::prop_feet(f, &mut out);
            measure::prop_pops(f, &mut out);
            measure::head_shake(f, &mut out);
        }
        Kind::Animal => {
            measure::prop_pops(f, &mut out);
            measure::prop_feet(f, &mut out);
            measure::prop_ground(f, &mut out, "feet");
        }
    }
    // (a fight: the two men against each other, a man bowed over by a blow, one knocked along)
    if v.name.starts_with("fight.") && matches!(v.kind, Kind::Foot) {
        measure::clip(f, &mut out);
        measure::bow(f, &mut out);
    }
    if v.name.starts_with("fight.") && matches!(v.kind, Kind::Foot | Kind::Rag) {
        measure::carried(f, &mut out);
    }
    for e in v.edges {
        measure::edge(p, e, &mut out);
    }
    for (a, b, name) in v.spans {
        measure::span(p, a, b, name, &mut out);
    }
    if let Some(s) = v.settle {
        measure::settle(p, s, v.to, s, &mut out);
    }
    // (where: frames counted from the check's own first frame)
    let first = f.first().map_or(0, |x| x.k) as i64;
    for x in &mut out {
        if let Some(rest) = x.at.strip_prefix('f') {
            let (num, tail) = rest.split_at(rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len()));
            if let Ok(k) = num.parse::<i64>() {
                x.at = format!("f{}{tail}", k - first);
            }
        }
    }
    out
}

/// Plays one play on a fresh game and measures its checks: (check, measures) in order.
fn run(play: &Play, only: &[String]) -> Vec<(&'static str, Vec<M>)> {
    let mut a = rec::fresh();
    let p = rec::play(&mut a, &play.steps, play.who, play.prop);
    // `ANIMQA_DUMP=<check>[,<check>...]`: every frame of its window as numbers, to look into one
    if let Ok(d) = std::env::var("ANIMQA_DUMP") {
        for v in play.views.iter().filter(|v| d.split(',').any(|n| n.trim() == v.name)) {
            dump(&p, v);
        }
    }
    play.views.iter().filter(|v| wanted(v.name, play.id, only)).map(|v| (v.name, measure_view(&p, v, play.who))).collect()
}

/// A check's frames as text: `ANIMQA_DUMP=<check>` writes `<out dir>/frames-<check>.tsv`, a
/// frame a line: the frame, the root, then each of `rec::POINTS` (x y z) and the ground under
/// the six sole points, then the prop's points, then a truncheon's butt and tip, then each
/// hand's goal (x y z weight), then where the simulation has him.
fn dump(p: &Played, v: &View) {
    let mut t = format!("k\troot\t{}\tground\tprop\tstick\tgoal_l\tgoal_r\tsim\n", rec::POINTS.join("\t"));
    for x in measure::window(p, v.from, v.to) {
        let Some(g) = &x.fig else { continue };
        let xyz = |q: V3| format!("{:.4} {:.4} {:.4}", q.x, q.y, q.z);
        let pts: Vec<String> = g.p.iter().map(|q| xyz(*q)).collect();
        let prop = x.prop.as_ref().map_or(String::new(), |pr| pr.pts.iter().filter(|q| !q.0.starts_with("part:")).map(|q| format!("{}={}", q.0, xyz(q.1))).collect::<Vec<_>>().join(" "));
        let stick = g.stick.map_or(String::new(), |[a, b]| format!("{} {}", xyz(a), xyz(b)));
        let goal = g.goal.map(|(q, w)| format!("{} {w:.3}", xyz(q)));
        t.push_str(&format!("{}\t{}\t{}\t{:?}\t{prop}\t{stick}\t{}\t{}\t{}\n", x.k, xyz(g.root), pts.join("\t"), g.ground, goal[0], goal[1], xyz(x.sim_at)));
    }
    let out = std::env::var("ANIMQA_OUT").unwrap_or_else(|_| "../harness/out/anim/pose.txt".into());
    let dir = std::path::Path::new(&out).parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let _ = std::fs::write(dir.join(format!("frames-{}.tsv", v.name)), t);
}

fn fmt(x: f32) -> String {
    format!("{x:.3}")
}

#[test]
#[ignore = "the animation audit: run by node harness/anim.mjs, harness/docs/anim.md"]
fn animqa() {
    let only: Vec<String> = std::env::var("ANIMQA_ONLY").unwrap_or_default().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let out_file = std::env::var("ANIMQA_OUT").unwrap_or_else(|_| "../harness/out/anim/pose.txt".into());
    let list = checks::all();
    let todo: Vec<usize> = (0..list.len()).filter(|&i| list[i].views.iter().any(|v| wanted(v.name, list[i].id, &only))).collect();
    let threads = std::env::var("ANIMQA_THREADS").ok().and_then(|t| t.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()).min(12));
    eprintln!("animqa: {} plays, {} checks, {threads} at once", todo.len(), todo.iter().map(|&i| list[i].views.iter().filter(|v| wanted(v.name, list[i].id, &only)).count()).sum::<usize>());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results = std::sync::Mutex::new(Vec::<(usize, Vec<(&'static str, Vec<M>)>, f32)>::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn_scoped_big(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&i) = todo.get(k) else { break };
                let t0 = std::time::Instant::now();
                // (each thread builds its own list: the plays hold nothing shared)
                let plays = checks::all();
                let r = run(&plays[i], &only);
                let secs = t0.elapsed().as_secs_f32();
                eprintln!("  {:<16} {:>5.1} s  {}", plays[i].id, secs, r.iter().map(|x| x.0).collect::<Vec<_>>().join(" "));
                results.lock().unwrap().push((i, r, secs));
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);
    let mut text = String::from("# the animation audit's pose layer (core/src/render/animqa.rs): check, measure, value, unit, better, where the worst was\n");
    for (_, r, _) in &results {
        for (check, ms) in r {
            for x in ms {
                let better = match x.better {
                    Better::Lower => "lower".to_string(),
                    Better::Higher => "higher".to_string(),
                    Better::Near(_) => "near".to_string(),
                };
                text.push_str(&format!("{check}\t{}\t{}\t{}\t{better}\t{}\n", x.name, fmt(x.value), x.unit, x.at));
            }
        }
    }
    if let Some(dir) = std::path::Path::new(&out_file).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(&out_file, text).expect("write the pose layer's measures");
    eprintln!("animqa: wrote {out_file}");
}

/// A scoped thread with room on its stack for a whole game (`App::new` builds the town).
trait BigSpawn<'scope> {
    fn spawn_scoped_big<F: FnOnce() + Send + 'scope>(&'scope self, f: F);
}

impl<'scope, 'env> BigSpawn<'scope> for std::thread::Scope<'scope, 'env> {
    fn spawn_scoped_big<F: FnOnce() + Send + 'scope>(&'scope self, f: F) {
        std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(self, f).expect("a thread for a play");
    }
}
