//! The light clusters' buffers, which Bevy makes anew every frame: as few as Bevy allows, and
//! destroyed as soon as the frame that used them is submitted (harness/tasks/performance.md,
//! PF19).
//!
//! wgpu never calls `destroy` on the web: a buffer Bevy drops is freed only when the browser
//! collects its JavaScript object, which may be many seconds and hundreds of megabytes later.
//! Bevy 0.20 gives each view new cluster buffers every frame. Clustering on the GPU (its default
//! where compute shaders exist) made five a frame, ~0.5 MB (the index lists, 256 KB, and the
//! offsets and counts, 115 KB, made mapped with their contents; the Z slices, 115 KB, a scratch
//! pad and a metadata buffer, in a module that is not public), 28 MB a second and 2 GB over a
//! drive; and it read a buffer back from the GPU every frame. Clustering on the CPU (Bevy's
//! older path, and its fallback) makes two: the offsets and counts (115 KB) and the index lists
//! (a few bytes by day, as many indices as the lights touch clusters at night), both reachable
//! here, so both are destroyed once used. On the Studio the CPU path costs the main thread no
//! measurable time at the night spots (`gpuprobe`, within ±0.5 ms of noise); `?clusters=gpu`
//! in the page's address puts Bevy's GPU path back, to compare.
//!
//! Bevy offers no way to keep the buffers from frame to frame (the fields and the
//! clustered-object stream that `prepare_clusters_for_cpu_clustering` reads are private), so the
//! view's last ones are noted before the frame replaces them and, once the frame is submitted,
//! those no view holds any more are destroyed (WebGPU frees a destroyed buffer after the work
//! already submitted with it is done).
use bevy::{
    light::cluster::GlobalClusterSettings,
    pbr::ViewClusterBindings,
    prelude::*,
    render::{render_resource::{BindingResource, Buffer}, Render, RenderApp, RenderSystems},
};

/// The buffers that the views held at the start of this frame.
#[derive(Resource, Default)]
struct Spent(Vec<Buffer>);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, cpu_clusters);
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
    render_app.init_resource::<Spent>().add_systems(Render, (note.in_set(RenderSystems::Queue), destroy.in_set(RenderSystems::Cleanup)));
}

/// Clusters the lights on the CPU, unless the page's address has `clusters=gpu`.
fn cpu_clusters(mut s: ResMut<GlobalClusterSettings>) {
    let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    if !search.trim_start_matches('?').split('&').any(|kv| kv == "clusters=gpu") {
        s.gpu_clustering = None;
    }
}

fn buffers(b: &ViewClusterBindings) -> impl Iterator<Item = Buffer> + '_ {
    [b.clusterable_object_index_lists_binding(), b.offsets_and_counts_binding()].into_iter().flatten().filter_map(|r| match r {
        BindingResource::Buffer(b) => Some(Buffer::from(b.buffer.clone())),
        _ => None,
    })
}

fn note(views: Query<&ViewClusterBindings>, mut spent: ResMut<Spent>) {
    spent.0.extend(views.iter().flat_map(buffers));
}

fn destroy(views: Query<&ViewClusterBindings>, mut spent: ResMut<Spent>) {
    let live: Vec<Buffer> = views.iter().flat_map(buffers).collect();
    for b in spent.0.drain(..) {
        // (compared as wgpu's buffers: `Buffer::from` gives each wrapper an id of its own)
        if !live.iter().any(|l| **l == *b) {
            b.destroy();
        }
    }
}
