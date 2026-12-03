//! Chore-A-Gry, the WebGPU client: Bevy draws the scene description that `chore_core` poses.
//! The simulation, animation, harness commands and the bridge to the page are all in the core
//! (`chore_core::app::App`); this crate is only what is specific to Bevy: downloading assets
//! (`assets`), materials (`mats`), mirroring the scene (`mirror`) and the sky, light and
//! post-processing (`sky`).
#![cfg(target_arch = "wasm32")]
mod air;
mod assets;
mod character;
mod clusters;
mod fire;
mod grade;
mod grass;
mod lights;
mod mats;
mod mirror;
mod quality;
mod rain;
mod screen;
mod sky;
mod slabs;
mod stars;
mod surfaces;
mod water;

use bevy::{asset::AssetMetaCheck, light::GlobalAmbientLight, post_process::bloom::Bloom, prelude::*};
use chore_core::{app::App as Game, js, meshgen, tex};
use mirror::NodeTag;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use wasm_bindgen::prelude::*;

/// How much the renderer spends: a preset the player chooses in the menu or in the page's
/// address (`?quality=low|medium|high`), `high` unless chosen otherwise (`quality.rs`: what each
/// one changes, and a change applied while the game runs).
#[derive(Resource, Clone, Copy)]
pub struct Quality {
    /// the preset now
    pub level: Level,
    /// the preset the page started on: what is made once at start-up (the wet roads' and the
    /// open water's materials, `surfaces.rs`) follows this one until the page is reloaded
    pub boot: Level,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    Low,
    Medium,
    High,
}

impl Quality {
    pub fn high(&self) -> bool {
        self.level == Level::High
    }
}

/// What the systems that run after `frame` need to know about it: where the camera is, the
/// hour, and the light sources the core listed.
#[derive(Resource, Default)]
pub struct Feed {
    pub cam: Vec3,
    pub fwd: Vec3,
    pub hour: f32,
    /// 0 by day, 1 at night
    pub dark: f32,
    /// seconds of game time, for things that move by themselves (wind, rain)
    pub time: f32,
    pub lights: Vec<chore_core::gfx::Light>,
    /// fire, smoke and sparks this frame (`fire.rs`)
    pub sprites: Vec<chore_core::gfx::Sprite>,
    /// how far under a roof the camera is (`chore_core::gfx::Scene::indoor`)
    pub indoor: f32,
}

/// Set by the page when the player clicks to play (`main`).
static STARTED: AtomicBool = AtomicBool::new(false);

/// Everything that is not a Bevy resource: the game itself and its mirror. Not `Send` (the page
/// bridge is JavaScript), which on the web's single thread costs nothing.
#[derive(Default)]
struct Client {
    game: Option<Game>,
    mirror: mirror::Mirror,
    load: Loading,
    told_ready: bool,
    /// the render resolution's cap last asked of the page (`screen.rs`)
    cap: (f32, f32),
    frames: u32,
    steady: u32,
}

/// Start-up work, done a piece per frame behind the title screen's progress bar: download the
/// shipped models and atlases and the baked procedural textures, decode them, and generate the
/// procedural textures that are not baked (all of them with the PNGs, `?tex=png`).
#[derive(Default)]
struct Loading {
    started: bool,
    /// procedural textures still to generate
    generate: Vec<usize>,
    /// the procedural textures baked by `tools/maps` (`ktx2/gen/index.txt`), by name
    baked: HashMap<String, mats::Baked>,
    /// the baked textures being downloaded, by texture id: their files as they arrive, in the
    /// order of `Baked::parts`; and those whose files are all in
    gen_files: HashMap<usize, Vec<Option<Vec<u8>>>>,
    assemble: Vec<usize>,
    /// downloaded atlases waiting to be decoded, by texture id (with what `tools/maps` said of
    /// it, for a compressed copy)
    decode: Vec<(usize, Vec<u8>, Option<mats::KtxFlags>)>,
    /// downloaded normal (0) and roughness (1) maps, by the name they share, each with whether it
    /// is a compressed copy; decoded as a pair
    maps: HashMap<String, [Option<(Vec<u8>, bool)>; 2]>,
    /// the textures that have compressed copies (`ktx2/index.txt`), and how many of the two
    /// indexes (that and the baked textures') are still awaited
    ktx: HashMap<String, mats::KtxFlags>,
    index_wait: u8,
    waiting: usize,
    models: HashMap<String, Vec<u8>>,
    total: usize,
    done: usize,
    failed: bool,
    /// when the work began, and the milliseconds spent decoding atlases, generating textures,
    /// decoding maps and unpacking meshes (logged once loading is done)
    t_start: f64,
    ms: [f64; 4],
}

fn fail(what: &str) {
    error!("{what}");
    js::loading(-1.0);
}

/// The URL of a shipped texture (`<stem>` is its PNG's name without `.png`): its compressed copy
/// where there is one in the family the GPU takes, else the PNG (`dir` is where that is).
fn texture_url(l: &Loading, family: mats::TexFamily, dir: &str, stem: &str) -> String {
    if family != mats::TexFamily::Png && l.ktx.contains_key(stem) {
        format!("{}/ktx2/{stem}.{}", mats::MAPS_DIR, family.ext())
    } else {
        format!("{dir}/{stem}.png")
    }
}

/// Starts every download.
fn request(l: &mut Loading, family: mats::TexFamily) {
    for t in 0..tex::T_COUNT {
        match tex::shipped_png(t) {
            Some(file) => {
                assets::fetch(texture_url(l, family, "assets", file.trim_end_matches(".png")));
                l.waiting += 1;
                // its normal map and roughness/metallic map (the horse's coats share one pair)
                if let Some(name) = mats::maps_name(t).filter(|n| !l.maps.contains_key(*n)) {
                    l.maps.insert(name.to_string(), [None, None]);
                    assets::fetch(texture_url(l, family, mats::MAPS_DIR, &format!("{name}_n")));
                    assets::fetch(texture_url(l, family, mats::MAPS_DIR, &format!("{name}_r")));
                    l.waiting += 2;
                }
            }
            None => match l.baked.get(tex::name(t)) {
                // baked: its files, in the family the GPU takes
                Some(b) if family != mats::TexFamily::Png => {
                    let parts = b.parts();
                    for p in &parts {
                        assets::fetch(format!("{}/ktx2/gen/{}{p}.{}", mats::MAPS_DIR, tex::name(t), family.ext()));
                    }
                    l.waiting += parts.len();
                    l.gen_files.insert(t, vec![None; parts.len()]);
                }
                _ => l.generate.push(t),
            },
        }
    }
    for name in meshgen::MODEL_FILES {
        // (zlib-compressed by tools/maps: the meshes are plain floats and halve)
        assets::fetch(format!("{}/{name}.hwm.z", mats::MAPS_DIR));
        l.waiting += 1;
    }
    // the vehicles' delivery notes: where the seat and the lamps are
    for name in meshgen::car_json_files() {
        assets::fetch(format!("assets/{name}.json"));
        l.waiting += 1;
    }
    // one step for each download, decode and generated texture, and one for building the world
    l.total = l.waiting + (0..tex::T_COUNT).filter(|t| tex::shipped_png(*t).is_some()).count() + l.maps.len() + l.generate.len() + l.gen_files.len() + 1;
}

/// The first step of loading: the palette, and the downloads asked for (or, first, the indexes
/// that say which copies of the textures to ask for).
fn begin(l: &mut Loading, mats: &mut mats::Mats, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    l.started = true;
    mats::make_palette(mats, materials, images);
    mats.tex = vec![Handle::default(); tex::T_COUNT];
    mats.lit = vec![false; tex::T_COUNT];
    mats.maps = vec![None; tex::T_COUNT];
    // which textures have compressed copies, and which generated ones are baked, is said by
    // their indexes, fetched first
    if mats.family == mats::TexFamily::Png {
        request(l, mats.family);
    } else {
        assets::fetch(format!("{}/ktx2/index.txt", mats::MAPS_DIR));
        assets::fetch(format!("{}/ktx2/gen/index.txt", mats::MAPS_DIR));
        l.index_wait = 2;
    }
    js::loading(0.0);
}

/// Takes in the files that have arrived since the last step: the indexes (after the second,
/// every other download is asked for), and each model, delivery note and texture file put
/// where the heavy work of `load_step` finds it. A file that did not come or does not unpack
/// fails the loading (`Loading::failed`).
fn receive(l: &mut Loading, mats: &mats::Mats) {
    for (file, r) in assets::arrived() {
        let t_in = js_sys::Date::now();
        let index = [("/ktx2/index.txt", false), ("/ktx2/gen/index.txt", true)].into_iter().find(|(f, _)| file.ends_with(f));
        if let Some((_, gen)) = index.filter(|_| l.index_wait > 0) {
            // (no index, or none for this build: the PNGs, and every procedural texture generated)
            l.index_wait -= 1;
            if let Ok(bytes) = r {
                let text = String::from_utf8_lossy(&bytes);
                if gen {
                    l.baked = mats::parse_baked(&text);
                } else {
                    l.ktx = mats::parse_index(&text);
                }
            }
            if l.index_wait == 0 {
                request(l, mats.family);
            }
            continue;
        }
        l.waiting -= 1;
        l.done += 1;
        match r {
            Err(e) => {
                l.failed = true;
                return fail(&format!("could not load {e}"));
            }
            Ok(bytes) => match file.rsplit('/').next().unwrap_or("").strip_suffix(".hwm.z") {
                Some(name) => match miniz_oxide::inflate::decompress_to_vec_zlib(&bytes) {
                    Ok(mesh) => {
                        l.ms[3] += js_sys::Date::now() - t_in;
                        l.models.insert(name.to_string(), mesh);
                    }
                    Err(e) => {
                        l.failed = true;
                        return fail(&format!("could not unpack {file}: {e}"));
                    }
                },
                None if file.ends_with(".json") => {
                    meshgen::provide_car_json(file.rsplit('/').next().unwrap_or("").trim_end_matches(".json"), &String::from_utf8_lossy(&bytes));
                }
                None if file.contains("/ktx2/gen/") => {
                    // a baked procedural texture's file: `<name><part>.<family>.ktx2`
                    let stem = file.rsplit('/').next().unwrap_or("").strip_suffix(&format!(".{}", mats.family.ext())).unwrap_or("");
                    let found = l.gen_files.keys().find_map(|t| {
                        let part = stem.strip_prefix(tex::name(*t))?;
                        Some((*t, l.baked.get(tex::name(*t))?.parts().iter().position(|p| *p == part)?))
                    });
                    if let Some((t, k)) = found {
                        let files = l.gen_files.get_mut(&t).expect("a baked texture being downloaded");
                        files[k] = Some(bytes);
                        if files.iter().all(|f| f.is_some()) {
                            l.assemble.push(t);
                        }
                    }
                }
                None => {
                    // a texture, known by the name of its PNG whichever copy came
                    let leaf = file.rsplit('/').next().unwrap_or("");
                    let ktx = leaf.strip_suffix(&format!(".{}", mats.family.ext())).filter(|_| file.contains("/ktx2/"));
                    let name = ktx.map_or(leaf.to_string(), |stem| format!("{stem}.png"));
                    let map = [("_n.png", 0), ("_r.png", 1)].into_iter().find_map(|(suffix, k)| Some((name.strip_suffix(suffix)?, k)));
                    if let Some((slot, k)) = map.and_then(|(n, k)| Some((l.maps.get_mut(n)?, k))) {
                        slot[k] = Some((bytes, ktx.is_some()));
                    } else if let Some(t) = (0..tex::T_COUNT).find(|t| tex::shipped_png(*t) == Some(name.as_str())) {
                        l.decode.push((t, bytes, ktx.and_then(|stem| l.ktx.get(stem).copied())));
                    }
                }
            },
        }
    }
}

fn load_step(c: &mut Client, mats: &mut mats::Mats, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    let l = &mut c.load;
    if l.failed {
        return;
    }
    if !l.started {
        begin(l, mats, materials, images);
        return;
    }
    receive(l, mats);
    if l.failed {
        return;
    }
    // heavy things for about a hundredth of a second a frame, so the bar keeps moving
    let t0 = js_sys::Date::now();
    if l.t_start == 0.0 {
        l.t_start = t0;
    }
    loop {
    let t1 = js_sys::Date::now();
    if t1 - t0 > 10.0 {
        break;
    }
    if let Some((t, bytes, ktx)) = l.decode.pop() {
        match mats::make_shipped(t, &bytes, ktx.map(|f| (f, mats.formats)), materials, images) {
            Ok((h, glass)) => {
                mats.tex[t] = h;
                if glass {
                    mats.glazed.insert(t);
                }
            }
            Err(e) => {
                l.failed = true;
                return fail(&format!("could not decode {}: {e}", tex::shipped_png(t).unwrap_or("?")));
            }
        }
        l.done += 1;
        l.ms[0] += js_sys::Date::now() - t1;
    } else if let Some(t) = l.assemble.pop() {
        let files: Vec<Vec<u8>> = l.gen_files.remove(&t).unwrap_or_default().into_iter().flatten().collect();
        let Some(b) = l.baked.get(tex::name(t)).copied() else { continue };
        match mats::make_baked(t, &b, &files, mats, materials, images) {
            Ok((h, lit)) => {
                mats.tex[t] = h;
                mats.lit[t] = lit;
            }
            Err(e) => {
                l.failed = true;
                return fail(&format!("could not load the baked texture {}: {e}", tex::name(t)));
            }
        }
        l.done += 1;
        l.ms[1] += js_sys::Date::now() - t1;
    } else if let Some(t) = l.generate.pop() {
        let (h, lit) = mats::make_generated(t, mats, materials, images);
        mats.tex[t] = h;
        mats.lit[t] = lit;
        l.done += 1;
        l.ms[1] += js_sys::Date::now() - t1;
    } else if let Some(name) = l.maps.iter().find(|(n, m)| m[0].is_some() && m[1].is_some() && (0..tex::T_COUNT).filter(|t| mats::maps_name(*t) == Some(n.as_str())).all(|t| mats.tex[t] != Handle::default())).map(|(n, _)| n.clone()) {
        // a pair of maps whose atlas (or atlases) are already materials
        let [n, r] = l.maps.remove(&name).unwrap_or_default();
        let ((n, nk), (r, rk)) = (n.unwrap_or_default(), r.unwrap_or_default());
        match mats::make_maps(&n, &r, [nk, rk], mats.formats, images) {
            Ok(maps) => {
                for t in (0..tex::T_COUNT).filter(|t| mats::maps_name(*t) == Some(name.as_str())) {
                    mats::add_maps(mats, t, &maps, materials);
                }
            }
            Err(e) => {
                l.failed = true;
                return fail(&format!("could not decode the maps of {name}: {e}"));
            }
        }
        l.done += 1;
        l.ms[2] += js_sys::Date::now() - t1;
    } else if l.waiting == 0 && l.index_wait == 0 {
        for (name, bytes) in l.models.drain() {
            meshgen::provide_model(&name, &bytes);
        }
        // this client draws everything: its own sky, levels of detail, the light by the hour,
        // sprites and lights
        c.game = Some(Game::new());
        mats.loaded = true;
        let t2 = js_sys::Date::now();
        info!("loaded in {:.0} ms: atlases {:.0}, generated textures {:.0}, maps {:.0}, unpacking {:.0}, world {:.0}", t2 - l.t_start, l.ms[0], l.ms[1], l.ms[2], l.ms[3], t2 - t1);
        js::loading(1.0);
        return;
    } else {
        break;
    }
    }
    // (nothing is counted until the texture index is in and the downloads are asked for: 0/0
    // would show as 99% and then fall back)
    if l.total > 0 {
        js::loading((l.done as f32 / l.total as f32).min(0.99));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn frame(
    mut c: NonSendMut<Client>,
    time: Res<Time>,
    mut commands: Commands,
    mut mats: ResMut<mats::Mats>,
    mut tune: ResMut<sky::Tune>,
    mut sky: (ResMut<sky::Sky>, ResMut<air::Air>),
    mut ambient: ResMut<GlobalAmbientLight>,
    mut assets: (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>, ResMut<Assets<mats::Paint>>, ResMut<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>, ResMut<Assets<mats::MarkedMat>>),
    mut nodes: Query<(&mut Transform, &mut Visibility), With<NodeTag>>,
    mut camera: Query<(&mut Transform, &mut Projection), (With<Camera3d>, Without<NodeTag>)>,
    mut sun: Query<(Entity, &mut Transform, &mut DirectionalLight), (With<sky::Sun>, Without<Camera3d>, Without<NodeTag>)>,
    mut moon: Query<&mut DirectionalLight, (With<sky::Moon>, Without<sky::Sun>)>,
    mut cam_fx: Query<(Entity, &mut bevy::camera::Exposure, &mut Bloom, &mut bevy::light::AtmosphereEnvironmentMapLight), With<Camera3d>>,
    mut feed: ResMut<Feed>,
    mut grass: ResMut<grass::Grass>,
    mut fire_tune: ResMut<fire::FireTune>,
) {
    let c = &mut *c;
    let (meshes, materials, images, paints, binds, marked) = (&mut *assets.0, &mut *assets.1, &mut *assets.2, &mut *assets.3, &mut *assets.4, &mut *assets.5);
    let Some(game) = c.game.as_mut() else {
        load_step(c, &mut mats, materials, images);
        return;
    };
    // the first frames after the world appears are slow (meshes upload, pipelines compile): the
    // page is told the game is ready once frames come steadily
    let dt = time.delta_secs();
    c.frames += 1;
    c.steady = if dt < 0.05 { c.steady + 1 } else { 0 };
    if !c.told_ready && STARTED.load(Ordering::Relaxed) && (c.steady >= 20 || c.frames > 900) {
        c.told_ready = true;
        js::ready();
    }
    game.frame(dt);
    for (name, v) in game.gfx.drain(..) {
        if !fire_tune.set(&name, v) {
            tune.set(&name, v);
        }
    }
    mats.retune(&tune, materials, paints, marked);
    if (tune.dpr, tune.mpix) != c.cap {
        c.cap = (tune.dpr, tune.mpix);
        screen::set(tune.dpr, tune.mpix);
    }
    c.mirror.apply(&mut game.scene, tune.shadow_cull > 0.5, &mut mats, materials, paints, marked, &mut commands, meshes, binds, &mut nodes);
    grass.note(&mut c.mirror.seen, &mats);
    let cam = game.camera();
    let (pos, target) = (mirror::v3(&cam.pos), mirror::v3(&cam.target));
    if let Ok((mut t, mut proj)) = camera.single_mut() {
        if (target - pos).length_squared() > 1e-6 {
            *t = Transform::from_translation(pos).looking_at(target, Vec3::Y);
        }
        // a story shot's lens (core/src/story): the field of view follows `cam.fov`
        if let Projection::Perspective(p) = &mut *proj {
            if (p.fov - cam.fov).abs() > 1e-4 {
                p.fov = cam.fov;
            }
        }
    }
    feed.cam = pos;
    feed.fwd = (target - pos).normalize_or(Vec3::NEG_Z);
    feed.hour = game.hour;
    feed.dark = sky::dark_at(game.hour);
    feed.indoor = game.scene.indoor;
    feed.time += dt * game.time_scale;
    feed.lights.clear();
    feed.lights.extend_from_slice(&game.scene.lights);
    std::mem::swap(&mut feed.sprites, &mut game.scene.sprites);
    sky::apply(game.hour, game.scene.indoor, &tune, &mut sky.0, &mut sky.1, &mats, &mut commands, materials, &mut ambient, &mut sun, &mut moon, &mut cam_fx);
}

/// Starts the engine and the loading. Called by the page as soon as the wasm is in; progress is
/// reported through `hw.loading`.
#[wasm_bindgen]
pub fn boot() {
    let quality = quality::at_boot();
    screen::install();
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window { title: "Chore-A-Gry".into(), fit_canvas_to_parent: true, prevent_default_event_handling: false, ..default() }),
                    ..default()
                })
                // nothing is loaded through Bevy's asset server, and it must not go looking for .meta files
                .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() }),
        )
        .add_plugins((mats::plugin, surfaces::plugin, fire::plugin, character::plugin, grade::plugin, slabs::plugin, clusters::plugin, air::plugin))
        .insert_non_send(Client::default())
        .insert_resource(quality)
        .init_resource::<Feed>()
        .init_resource::<grass::Grass>()
        .add_systems(Startup, ((sky::setup, surfaces::setup).chain(), mats::choose_family, lights::setup, rain::setup, stars::setup, fire::setup))
        .add_systems(Update, (quality::apply, surfaces::update, character::update, frame, (mirror::recull, mirror::far_casters, sky::probe_gate, grade::apply, lights::apply, grass::update, rain::update, stars::update, fire::update)).chain())
        .run();
}

/// The player clicked to play: show the HUD. (The simulation only advances while the page says
/// the game is active, exactly as in the other client.)
#[wasm_bindgen]
pub fn main() {
    STARTED.store(true, Ordering::Relaxed);
}
