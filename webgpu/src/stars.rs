//! The night sky: stars and the moon, on a shell that follows the camera, added over the
//! atmosphere (which is black once the sun is well down) and faded in with the dark. The moon
//! stands where the moonlight of `sky.rs` comes from, high in the south. Nothing moves: a night
//! in the game is short.
use crate::sky::Tune;
use crate::Feed;
use bevy::{asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, light::NotShadowCaster, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology};

/// Radius of the shell, metres: inside the camera's far plane, beyond anything in the town.
const R: f32 = 1900.0;
const STARS: usize = 2600;

#[derive(Component)]
pub struct NightSky {
    /// the brightest it gets (the moon is brighter than the stars)
    peak: f32,
}

/// Where the moon is: the opposite of the way its light travels (`sky::setup`).
pub fn moon_dir() -> Vec3 {
    -Vec3::new(0.35, -0.8, -0.5).normalize()
}

fn mesh(pos: Vec<[f32; 3]>, col: Vec<[f32; 4]>, idx: Vec<u32>) -> Mesh {
    let n = pos.len();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    m.insert_indices(Indices::U32(idx));
    m
}

/// A square facing the middle of the shell at `d` (a unit vector), `size` metres across.
fn facing(pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, idx: &mut Vec<u32>, d: Vec3, size: f32, c: [f32; 4]) {
    let p = d * R;
    let a = d.cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize() * size * 0.5;
    let b = d.cross(a).normalize() * size * 0.5;
    let base = pos.len() as u32;
    for q in [p - a - b, p + a - b, p + a + b, p - a + b] {
        pos.push(q.to_array());
        col.push(c);
    }
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut seed = 0x9e37_79b9u32;
    let mut r = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / 16_777_216.0
    };
    let (mut pos, mut col, mut idx) = (vec![], vec![], vec![]);
    for _ in 0..STARS {
        // evenly over the sky above 4 degrees
        let y = 0.07 + 0.93 * r();
        let a = r() * std::f32::consts::TAU;
        let s = (1.0 - y * y).sqrt();
        let d = Vec3::new(s * a.cos(), y, s * a.sin());
        // most faint, a few bright; whiter or a touch blue or warm
        let m = r();
        let k = 0.25 + 2.6 * m.powi(6);
        let t = r();
        let tint = if t < 0.15 { [0.8, 0.88, 1.0] } else if t > 0.9 { [1.0, 0.86, 0.7] } else { [1.0, 1.0, 1.0] };
        facing(&mut pos, &mut col, &mut idx, d, 2.6 + 2.2 * m.powi(4), [tint[0] * k, tint[1] * k, tint[2] * k, 1.0]);
    }
    let stars = meshes.add(mesh(pos, col, idx));
    // the moon: a pale disc with a darker sea or two, and a faint halo
    let (mut pos, mut col, mut idx) = (vec![], vec![], vec![]);
    let d = moon_dir();
    let (a, b) = (d.cross(Vec3::Y).normalize(), d.cross(d.cross(Vec3::Y)).normalize());
    let disc = |pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, idx: &mut Vec<u32>, off: Vec2, rad: f32, inner: [f32; 4], outer: [f32; 4], lift: f32| {
        let c = d * (R - lift) + (a * off.x + b * off.y);
        let base = pos.len() as u32;
        pos.push(c.to_array());
        col.push(inner);
        let n = 32;
        for k in 0..=n {
            let t = k as f32 / n as f32 * std::f32::consts::TAU;
            pos.push((c + (a * t.cos() + b * t.sin()) * rad).to_array());
            col.push(outer);
        }
        for k in 0..n as u32 {
            idx.extend_from_slice(&[base, base + 1 + k, base + 2 + k]);
        }
    };
    disc(&mut pos, &mut col, &mut idx, Vec2::ZERO, 95.0, [0.05, 0.06, 0.08, 1.0], [0.0, 0.0, 0.0, 1.0], 2.0);
    disc(&mut pos, &mut col, &mut idx, Vec2::ZERO, 24.0, [2.3, 2.3, 2.1, 1.0], [1.9, 1.9, 1.8, 1.0], 1.0);
    disc(&mut pos, &mut col, &mut idx, Vec2::new(-6.0, 5.0), 8.0, [-0.45, -0.45, -0.4, 1.0], [-0.3, -0.3, -0.25, 1.0], 0.5);
    disc(&mut pos, &mut col, &mut idx, Vec2::new(7.0, -3.0), 6.0, [-0.35, -0.35, -0.3, 1.0], [-0.2, -0.2, -0.18, 1.0], 0.5);
    let moon = meshes.add(mesh(pos, col, idx));
    for (m, peak) in [(stars, 1.0f32), (moon, 1.0)] {
        let material = materials.add(StandardMaterial { base_color: Color::BLACK, unlit: true, alpha_mode: AlphaMode::Add, cull_mode: None, fog_enabled: false, ..default() });
        commands.spawn((Mesh3d(m), MeshMaterial3d(material), Transform::default(), Visibility::Hidden, NotShadowCaster, NoFrustumCulling, NightSky { peak }));
    }
}

pub fn update(feed: Res<Feed>, tune: Res<Tune>, mut sky: Query<(&NightSky, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>, mut materials: ResMut<Assets<StandardMaterial>>, mut last: Local<f32>) {
    // they come out as the twilight goes from the sky (the sun 4 to 9 degrees down), and fade
    // behind the mist and the rain
    let k = (1.0 - crate::sky::smooth(crate::sky::sun_elevation(feed.hour), -9.0, -4.0)) * tune.stars * (1.0 - tune.rain.min(1.0) * 0.9);
    let changed = (k - *last).abs() > 0.005;
    if changed {
        *last = k;
    }
    for (s, mut t, mut v, m) in &mut sky {
        let want = if k > 0.005 { Visibility::Visible } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
        if changed {
            if let Some(mut m) = materials.get_mut(&m.0) {
                let b = k * s.peak;
                m.base_color = Color::linear_rgb(b, b, b);
            }
        }
        if k > 0.005 {
            t.translation = feed.cam;
        }
    }
}
