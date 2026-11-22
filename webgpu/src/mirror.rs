//! Mirrors the core's scene description (`chore_core::gfx::Scene`) into Bevy entities: one entity
//! per node, carrying the mesh itself when the node has a single surface and one child per
//! surface otherwise.
use crate::mats::{Mats, Paint};
use bevy::{
    asset::RenderAssetUsages,
    camera::{primitives::Aabb, visibility::VisibilityRange},
    light::NotShadowCaster,
    mesh::Indices,
    prelude::*,
    render::render_resource::PrimitiveTopology,
};
use chore_core::gfx::{self, Changes};
use chore_core::meshgen::MeshData;
use std::collections::HashMap;
use std::sync::{Arc, Weak};

/// Marks the entity of a scene node.
#[derive(Component)]
pub struct NodeTag;

#[derive(Default)]
pub struct Mirror {
    ents: Vec<Option<Entity>>,
    meshes: HashMap<u64, (Weak<MeshData>, Handle<Mesh>, Aabb)>,
    /// nodes made and removed, for whoever grows grass on the ground (`grass.rs`)
    pub seen: crate::grass::Seen,
}

pub fn v3(v: &chore_core::meshgen::V3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

fn quat(q: &chore_core::nalgebra::UnitQuaternion<f32>) -> Quat {
    Quat::from_xyzw(q.i, q.j, q.k, q.w)
}

fn transform(n: &gfx::Node) -> Transform {
    Transform { translation: v3(&n.pos), rotation: quat(&n.rot), scale: v3(&n.scale) }
}

fn visibility(n: &gfx::Node) -> Visibility {
    if n.visible { Visibility::Inherited } else { Visibility::Hidden }
}

fn convert(m: &MeshData) -> (Mesh, Aabb) {
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let (mut pos, mut nor, mut uv, mut tan) = (Vec::with_capacity(m.v.len()), Vec::with_capacity(m.v.len()), Vec::with_capacity(m.v.len()), Vec::with_capacity(m.v.len()));
    for v in &m.v {
        let p = v3(&v.position);
        lo = lo.min(p);
        hi = hi.max(p);
        pos.push([p.x, p.y, p.z]);
        nor.push([v.normal.x, v.normal.y, v.normal.z]);
        uv.push([v.tex_coord.x, v.tex_coord.y]);
        tan.push([v.tangent.x, v.tangent.y, v.tangent.z, v.tangent.w]);
    }
    let idx: Vec<u32> = m.t.iter().flat_map(|t| t.0).collect();
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tan);
    mesh.insert_indices(Indices::U32(idx));
    if m.v.is_empty() {
        (lo, hi) = (Vec3::ZERO, Vec3::ZERO);
    }
    (mesh, Aabb::from_min_max(lo, hi))
}

impl Mirror {
    fn mesh(&mut self, m: &Arc<MeshData>, meshes: &mut Assets<Mesh>) -> (Handle<Mesh>, Aabb) {
        if let Some((_, h, a)) = self.meshes.get(&m.id) {
            return (h.clone(), *a);
        }
        let (mesh, aabb) = convert(m);
        let h = meshes.add(mesh);
        self.meshes.insert(m.id, (Arc::downgrade(m), h.clone(), aabb));
        (h, aabb)
    }

    /// Applies one frame's changes. Nodes made this frame are spawned with their present state;
    /// the rest are updated through `nodes`.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(&mut self, scene: &mut gfx::Scene, mats: &mut Mats, materials: &mut Assets<StandardMaterial>, paints: &mut Assets<Paint>, commands: &mut Commands, meshes: &mut Assets<Mesh>, nodes: &mut Query<(&mut Transform, &mut Visibility), With<NodeTag>>) {
        let Changes { removed, created, relinked, dirty } = scene.take_changes();
        for h in &removed {
            self.seen.gone.push(h.0);
            if let Some(e) = self.ents.get_mut(h.0 as usize).and_then(Option::take) {
                // a parent's despawn takes its children too, so a child may already be gone
                commands.entity(e).try_despawn();
            }
        }
        if !removed.is_empty() {
            // meshes nobody holds any more (dropped map cells, mostly) are freed with their handles
            self.meshes.retain(|_, (w, _, _)| w.strong_count() > 0);
        }
        for h in &created {
            let Some(n) = scene.get(*h) else { continue };
            if n.surfs.iter().any(|s| crate::grass::Seen::wanted(&s.1)) {
                self.seen.made.push((h.0, n.surfs.iter().filter(|s| crate::grass::Seen::wanted(&s.1)).cloned().collect()));
            }
            let mut e = commands.spawn((NodeTag, transform(n), visibility(n)));
            if n.surfs.len() == 1 {
                let (mesh, aabb) = self.mesh(&n.surfs[0].0, meshes);
                e.insert((Mesh3d(mesh), aabb));
                if let Some((near, far)) = n.range {
                    // a level of detail: cross-faded with its neighbours over the last few metres
                    let fade = 10.0f32.min(near * 0.5);
                    e.insert(VisibilityRange { start_margin: (near - fade).max(0.0)..near, end_margin: if far < 1e9 { (far - fade)..far } else { f32::MAX..f32::MAX }, use_aabb: true });
                }
                mats.get(n.surfs[0].1, materials, paints).insert(&mut e);
                if !n.shadows {
                    e.insert(NotShadowCaster);
                }
            }
            let id = e.id();
            if n.surfs.len() > 1 {
                for (m, mat) in &n.surfs {
                    let (mesh, aabb) = self.mesh(m, meshes);
                    let mut c = commands.spawn((Mesh3d(mesh), aabb, Transform::IDENTITY, ChildOf(id)));
                    mats.get(*mat, materials, paints).insert(&mut c);
                    if !n.shadows {
                        c.insert(NotShadowCaster);
                    }
                }
            }
            let i = h.0 as usize;
            if self.ents.len() <= i {
                self.ents.resize(i + 1, None);
            }
            self.ents[i] = Some(id);
        }
        for h in &relinked {
            let Some(p) = scene.get(*h).and_then(|n| n.parent) else { continue };
            if let (Some(c), Some(p)) = (self.ents[h.0 as usize], self.ents[p.0 as usize]) {
                commands.entity(c).insert(ChildOf(p));
            }
        }
        for h in &dirty {
            let (Some(n), Some(e)) = (scene.get(*h), self.ents[h.0 as usize]) else { continue };
            // (an entity spawned above is not in the world yet: it already has this state)
            if let Ok((mut t, mut v)) = nodes.get_mut(e) {
                *t = transform(n);
                let want = visibility(n);
                if *v != want {
                    *v = want;
                }
            }
        }
    }
}
