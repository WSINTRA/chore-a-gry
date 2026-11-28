//! The air: Earth's atmosphere with haze and valley fog in it (a Bevy `ScatteringMedium`), and
//! the mist changed while the game runs without building the medium again.
//!
//! Bevy turns a medium into two tables on the GPU, the larger 1024 x 1024 of four floats: 16 MB,
//! worked out on the CPU and uploaded whole whenever the asset is touched. The haze and the fog
//! follow the hour, and the hour runs in play, so that was an 80 to 120 ms frame every two or
//! three seconds (harness/tasks/playthrough/popping.md, P82). So the asset is made once and
//! never touched: `Air::set` only notes the mist wanted, and a system in the render world writes
//! the part of the tables that mist changes (the columns of the lowest ten kilometres, where
//! there is any haze) into the textures Bevy made, a band of rows a frame, exactly the numbers
//! Bevy would have put there. `harness/gpu/clockcost.mjs --day --check` holds it to that.
use bevy::{
    color::ColorToComponents,
    curve::{FunctionCurve, Interval},
    light::atmosphere::{Falloff, PhaseFunction, ScatteringMedium, ScatteringTerm},
    pbr::GpuScatteringMedium,
    prelude::*,
    render::{
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::RenderAssets,
        render_resource::{Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, Texture, TextureAspect, TextureId},
        renderer::RenderQueue,
        Render, RenderApp, RenderSystems,
    },
};

/// Depth of the air that is drawn, metres. Falloffs are fractions of it. The real thing has no
/// top, and Bevy's stock earth takes 100 km; 40 km holds all but a hundredth of the air and the
/// ozone layer, and makes the table below two and a half times finer where it matters.
pub const DEPTH: f32 = 40_000.0;
/// Samples of the medium over that depth, and of its phase functions over the angle to the light.
/// The two must be the same number: Bevy 0.20.1 builds the scattering table with the two axes
/// confused (`bevy_pbr/src/medium.rs`: the column is taken modulo the phase resolution), which
/// only comes out right for a square table. With the 1024 x 256 this client used to ask for, the
/// single-scattering table was nonsense and the sky was lit by multiple scattering alone, which
/// is much of why distance used to go milky white. The samples are 39 m apart (the lowest at
/// 20 m), so that is as thin as a layer of fog can be.
const STEPS: u32 = 1024;
/// Rows of the scattering table written a frame while the mist changes (an eighth of it).
const ROWS: u32 = STEPS / 8;
/// Haze counts for nothing this many of its scale heights up (a millionth of the air's own
/// scattering there at the most), so the columns above are left as they are whatever the haze.
const HAZE_TOP: f32 = 22.0;

/// What is in the air near the ground, each as scattering per metre at sea level: haze, thinning
/// to a third over `haze_h` metres, and fog, thinning to nothing `fog_h` metres up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mist {
    pub haze: f32,
    pub haze_h: f32,
    pub fog: f32,
    pub fog_h: f32,
}

/// Earth's air with two things added near the ground. Haze thins slowly with height and scatters
/// blue a little more than red: it is the aerial perspective, the veil that makes two kilometres
/// look like two kilometres. Fog lies on the low ground and is white: the mist in the beck
/// valley, over the town and on the sands at dawn, which the moor tops (80 to 90 m) stand clear
/// of.
fn terms(m: Mist) -> Vec<ScatteringTerm> {
    let top = m.fog_h.max(1.5 * DEPTH / STEPS as f32);
    vec![
        // the air itself: 8 km scale height
        ScatteringTerm { absorption: Vec3::ZERO, scattering: Vec3::new(5.802e-6, 13.558e-6, 33.100e-6), falloff: Falloff::Exponential { scale: 8_000.0 / DEPTH }, phase: PhaseFunction::Rayleigh },
        // dust high and low: 1.2 km
        ScatteringTerm { absorption: Vec3::splat(3.996e-6), scattering: Vec3::splat(0.444e-6), falloff: Falloff::Exponential { scale: 1_200.0 / DEPTH }, phase: PhaseFunction::Mie { asymmetry: 0.8 } },
        // ozone, about 25 km up (the falloff parameter is 1 on the ground and 0 at the top)
        ScatteringTerm { absorption: Vec3::new(0.650e-6, 1.881e-6, 0.085e-6), scattering: Vec3::ZERO, falloff: Falloff::Tent { center: 1.0 - 25_000.0 / DEPTH, width: 30_000.0 / DEPTH }, phase: PhaseFunction::Isotropic },
        ScatteringTerm {
            absorption: Vec3::splat(m.haze * 0.04),
            scattering: Vec3::new(0.78, 0.89, 1.0) * m.haze,
            falloff: Falloff::Exponential { scale: m.haze_h / DEPTH },
            phase: PhaseFunction::Mie { asymmetry: 0.6 },
        },
        // (there with no fog too, adding nothing: the tables are the same sums either way)
        ScatteringTerm {
            absorption: Vec3::splat(m.fog * 0.03),
            scattering: Vec3::new(0.95, 0.97, 1.0) * m.fog,
            falloff: Falloff::from_curve(FunctionCurve::new(Interval::UNIT, move |p: f32| (1.0 - (1.0 - p) * DEPTH / top).max(0.0))),
            phase: PhaseFunction::Mie { asymmetry: 0.7 },
        },
    ]
}

/// The air and the mist in it. The medium is made once (`new`) for the atmosphere to hold;
/// `set` changes the mist.
#[derive(Resource, ExtractResource, Clone)]
#[extract_app(RenderApp)]
pub struct Air {
    medium: Handle<ScatteringMedium>,
    /// the mist the medium was made with
    made: Mist,
    /// the mist wanted now
    now: Mist,
}

impl Air {
    pub fn new(mist: Mist, mediums: &mut Assets<ScatteringMedium>) -> Air {
        Air { medium: mediums.add(ScatteringMedium::new(STEPS, STEPS, terms(mist))), made: mist, now: mist }
    }

    /// The medium, for the `Atmosphere`.
    pub fn medium(&self) -> Handle<ScatteringMedium> {
        self.medium.clone()
    }

    pub fn mist(&self) -> Mist {
        self.now
    }

    /// Changes the mist: on the GPU over the next few frames, at no cost when it is the same.
    pub fn set(&mut self, mist: Mist) {
        self.now = mist;
    }
}

pub fn plugin(app: &mut App) {
    app.add_plugins(ExtractResourcePlugin::<Air>::default());
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
    render_app.add_systems(Render, write.in_set(RenderSystems::PrepareResources));
}

/// What the tables on the GPU hold, and the change being written into them.
#[derive(Default)]
struct Written {
    /// the scattering table these notes are about (Bevy makes another if the asset ever changes)
    table: Option<TextureId>,
    /// the mist it holds, and the heights every column of it was worked out with
    mist: Option<Mist>,
    whole: (f32, f32),
    job: Option<Job>,
}

/// A change of mist on its way into the scattering table: columns `x0..STEPS`, rows from `row`.
struct Job {
    mist: Mist,
    x0: u32,
    row: u32,
    /// each term's scattering, its density at each column written, and its phase function at
    /// each row (none: the term scatters nothing)
    scattering: Vec<Vec3>,
    density: Vec<Vec<f32>>,
    phase: Vec<Vec<Option<Vec3>>>,
}

/// The falloff parameter a column stands for: 1 on the ground, 0 at the top of the air.
fn falloff(x: u32) -> f32 {
    (x as f32 + 0.5) / STEPS as f32
}

fn bytes(texels: impl Iterator<Item = Vec3>) -> Vec<u8> {
    texels.flat_map(|v| [v.x, v.y, v.z, 0.0]).flat_map(f32::to_le_bytes).collect()
}

fn put(queue: &RenderQueue, table: &Texture, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
    queue.write_texture(
        TexelCopyTextureInfo { texture: table, mip_level: 0, origin: Origin3d { x, y, z: 0 }, aspect: TextureAspect::All },
        data,
        TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 16), rows_per_image: None },
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}

/// Writes the mist wanted into the medium's tables, as `GpuScatteringMedium::prepare_asset`
/// (bevy_pbr/src/medium.rs) fills them: the small density table at once, the scattering table
/// `ROWS` rows a frame, and only the columns the mist can change (all of them when its heights
/// have changed, which only a `gfx` command does).
fn write(air: Option<Res<Air>>, media: Res<RenderAssets<GpuScatteringMedium>>, queue: Res<RenderQueue>, mut st: Local<Written>) {
    let Some(air) = air else { return };
    let st = &mut *st;
    let Some(gpu) = media.get(air.medium.id()) else { return };
    if st.table != Some(gpu.scattering_lut.id()) {
        *st = Written { table: Some(gpu.scattering_lut.id()), mist: Some(air.made), whole: (air.made.haze_h, air.made.fog_h), job: None };
    }
    if st.job.is_none() && st.mist != Some(air.now) {
        let m = air.now;
        let terms = terms(m);
        // absorption in the first row, scattering in the second
        let row = |of: fn(&ScatteringTerm) -> Vec3| (0..STEPS).map(move |x| falloff(x)).map(|f| terms.iter().map(|t| of(t) * t.falloff.sample(f)).sum::<Vec3>()).collect::<Vec<_>>();
        let (absorb, scatter) = (row(|t| t.absorption), row(|t| t.scattering));
        put(&queue, &gpu.density_lut, 0, 0, STEPS, 2, &bytes(absorb.into_iter().chain(scatter)));
        let x0 = if (m.haze_h, m.fog_h) != st.whole { 0 } else { (STEPS as f32 * (1.0 - HAZE_TOP * m.haze_h / DEPTH)).floor().clamp(0.0, (STEPS - 2) as f32) as u32 };
        st.job = Some(Job {
            mist: m,
            x0,
            row: 0,
            scattering: terms.iter().map(|t| t.scattering).collect(),
            density: terms.iter().map(|t| (x0..STEPS).map(|x| t.falloff.sample(falloff(x))).collect()).collect(),
            phase: terms
                .iter()
                .map(|t| {
                    (0..STEPS)
                        .map(|y| {
                            // (Bevy's mapping of a row to the angle to the light: finer near the peaks)
                            let s = 2.0 * (y as f32 + 0.5) / STEPS as f32 - 1.0;
                            t.phase.sample(s.signum() * (1.0 - (1.0 - s.abs()).powf(2.0))).map(|p| p.to_vec3())
                        })
                        .collect()
                })
                .collect(),
        });
    }
    let Some(job) = st.job.as_mut() else { return };
    let (w, rows) = (STEPS - job.x0, ROWS.min(STEPS - job.row));
    let texels = (job.row..job.row + rows).flat_map(|y| (0..w as usize).map(move |i| (y as usize, i))).map(|(y, i)| {
        let mut sum = Vec3::ZERO;
        for k in 0..job.scattering.len() {
            if let Some(p) = job.phase[k][y] {
                sum += job.scattering[k] * p * job.density[k][i];
            }
        }
        sum
    });
    put(&queue, &gpu.scattering_lut, job.x0, job.row, w, rows, &bytes(texels));
    job.row += rows;
    if job.row >= STEPS {
        st.mist = Some(job.mist);
        st.whole = (job.mist.haze_h, job.mist.fog_h);
        st.job = None;
    }
}
