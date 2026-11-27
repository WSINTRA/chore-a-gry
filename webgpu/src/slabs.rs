//! How Bevy packs meshes into GPU buffers ("slabs": one buffer holds many meshes of the same
//! vertex size, or their indices). Bevy's defaults grow one slab by 1.5x up to 512 MB, copying the
//! old buffer into the new each time; the town's tiles filled a 292 MB vertex slab, and the first
//! far-map rebuild then grew it to 448 MB in one frame (harness/tasks/performance.md, PF3).
//!
//! Here a slab starts at 8 MB, grows once to its cap of 32 MB (one 8 MB copy), and is never
//! bigger: when it is full a new one is made, so no frame makes more than one 32 MB buffer
//! however much the player has seen. The far map's meshes (4-9 MB each) stay in the slabs and
//! reuse the space their last copy left, rather than each rebuild making buffers of their own;
//! the browser frees a buffer Bevy drops only when it collects the JavaScript object
//! (wgpu does not call `destroy` on the web), so buffers made and dropped as the player drives
//! linger. Smaller slabs also empty out and are dropped as tiles unload: on `drive.mjs --route
//! garth` the mesh buffers are ~420 MB in 17 slabs against 517 MB in 8 with the defaults.
//! The 8 MB start is what each kind of small slab (characters' vertices, mesh metadata, fire,
//! rain) costs at least. WebGPU allows buffers to 4 GB on the M2 Air, so the limit is not a
//! concern at these sizes.
use bevy::{
    prelude::*,
    render::{mesh::allocator::MeshAllocatorSettings, slab_allocator::SlabAllocatorSettings, RenderApp},
};

const MB: u64 = 1024 * 1024;

pub fn plugin(app: &mut App) {
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
    render_app.insert_resource(MeshAllocatorSettings {
        slab_allocator_settings: SlabAllocatorSettings {
            min_slab_size: 8 * MB,
            max_slab_size: 32 * MB,
            // a mesh over this has a buffer of its own (none does today; the biggest is a
            // far-map layer at ~9 MB): half a slab, so one mesh does not leave a slab half empty
            large_threshold: 16 * MB,
            // 8 MB -> 32 MB in one step
            growth_factor: 4.0,
        },
        ..default()
    });
}
