//! Rain in the air (`gfx rain <0-1>`): thin pale streaks falling through a box that follows the
//! camera. Two copies of one mesh of streaks, one above the other, slide down and wrap, so the
//! fall never shows a seam; nothing is simulated. The rings on the puddles are `ground.wesl`'s.
use crate::sky::Tune;
use crate::Feed;
use bevy::{asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, light::NotShadowCaster, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology};

/// Side and height of the box of rain, metres, and how fast it falls.
const SIDE: f32 = 26.0;
const HIGH: f32 = 16.0;
const SPEED: f32 = 9.0;
const STREAKS: usize = 1800;

#[derive(Component)]
pub struct Rain(f32);

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut seed = 0x2545_f491u32;
    let mut r = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / 16_777_216.0
    };
    let (mut pos, mut idx) = (Vec::with_capacity(STREAKS * 8), Vec::with_capacity(STREAKS * 12));
    // the wind off the sea leans the rain
    let lean = Vec3::new(-0.1, -1.0, 0.07).normalize();
    for _ in 0..STREAKS {
        let p = Vec3::new((r() - 0.5) * SIDE, r() * HIGH, (r() - 0.5) * SIDE);
        let len = 0.35 + 0.35 * r();
        // two crossed slivers, so a streak has width from any side
        for side in [Vec3::X * 0.004, Vec3::Z * 0.004] {
            let b = pos.len() as u32;
            for q in [p - side, p + side, p + side + lean * len, p - side + lean * len] {
                pos.push([q.x, q.y, q.z]);
            }
            idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        }
    }
    let n = pos.len();
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; n]);
    mesh.insert_indices(Indices::U32(idx));
    let mesh = meshes.add(mesh);
    let material = materials.add(StandardMaterial { base_color: Color::srgba(0.75, 0.8, 0.86, 0.22), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
    for k in 0..2 {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster, NoFrustumCulling, Rain(k as f32 * HIGH)));
    }
}

pub fn update(feed: Res<Feed>, tune: Res<Tune>, mut rain: Query<(&Rain, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let on = tune.rain > 0.01;
    for (r, mut t, mut v, m) in &mut rain {
        let want = if on { Visibility::Visible } else { Visibility::Hidden };
        if *v != want {
            *v = want;
            if let Some(mut m) = materials.get_mut(&m.0) {
                // seen against lamps and sky it is pale; by day fainter
                m.base_color = Color::srgba(0.75, 0.8, 0.86, 0.10 + 0.16 * tune.rain.min(1.0));
            }
        }
        if on {
            let fall = (feed.time * SPEED + r.0).rem_euclid(2.0 * HIGH);
            t.translation = Vec3::new(feed.cam.x, feed.cam.y - HIGH * 0.5 + HIGH - fall, feed.cam.z);
        }
    }
}
