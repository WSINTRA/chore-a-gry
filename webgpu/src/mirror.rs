//! Mirrors the core's scene description (`chore_core::gfx::Scene`) into Bevy entities: one entity
//! per node, carrying the mesh itself when the node has a single surface and one child per
//! surface otherwise.
use crate::mats::{Mats, Paint};
use bevy::{
    asset::RenderAssetUsages,
    camera::{primitives::Aabb, visibility::{DynamicSkinnedMeshBounds, VisibilityRange}},
    light::NotShadowCaster,
    mesh::{
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
        Indices, VertexAttributeValues,
    },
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

/// A surface the core asks to cast a sun shadow that this client does not let cast one
/// (`shadow_free`), so that `gfx shadow_cull 0` can give it back.
#[derive(Component)]
pub struct ShadowCulled;

/// Surfaces whose sun shadow nobody would miss, and that each cost a draw in every cascade they
/// reach (harness/tasks/gpu.md, GP3: the four cascades were ~60% of the town centre's draws):
/// - the flat ground of a map cell (roads, pavements, setts, verges, fields, sand, the beck's
///   banks, the allotments' beds, water): it lies on the terrain, which casts none itself, and a kerb's shadow is a
///   few centimetres; the boards and graffiti on walls (`T_DECALS`), flat on them, likewise;
/// - things that glow (lamp lanterns, police lights, a job's column of light): small, and lit;
/// - the middle and far forms of a cell's trees (drawn from 85 m out, where a tree's shadow is a
///   blur at the cascade's resolution; the near form, within 85 m, still casts).
fn shadow_free(mat: &gfx::Mat, range: Option<(f32, f32)>) -> bool {
    use chore_core::tex;
    if range.is_some_and(|(near, _)| near > 0.0) {
        return true;
    }
    match mat {
        gfx::Mat::Glow | gfx::Mat::Lamp | gfx::Mat::CarLamp | gfx::Mat::Beam => true,
        gfx::Mat::Tex(t) => matches!(*t, tex::T_TARMAC | tex::T_PAVE | tex::T_GRASS | tex::T_SAND | tex::T_COBBLE | tex::T_WATER | tex::T_FIELD | tex::T_BANK | tex::T_WETSAND | tex::T_BRACKEN | tex::T_SCAR | tex::T_SOIL | tex::T_DECALS),
        _ => false,
    }
}

/// A small thing (no side of its box over `SMALL` metres: a person, a car, a bench, a bin, a
/// sign; not a map cell's merged buildings, nor a bus) that casts a sun shadow only within
/// `shadow_small` metres of the camera (`far_casters`). Beyond that its shadow is a few texels of
/// the last cascade, and each costs a draw or more in it (GP3: "small street furniture beyond
/// ~60 m"; the fair's hundred people).
#[derive(Component)]
pub struct SmallCaster;

/// On a `SmallCaster` while it is too far away to cast.
#[derive(Component)]
pub struct FarNoShadow;

const SMALL: f32 = 6.0;

fn small(aabb: &Aabb, scale: Vec3) -> bool {
    (Vec3::from(aabb.half_extents) * scale.abs()).max_element() * 2.0 <= SMALL
}

/// Turns the sun shadows of small things off beyond `gfx shadow_small` metres (0 = never), and
/// on again within (5 m either side, so that one walking about the line does not flicker).
/// Every eighth frame: things move a few metres in that time.
pub fn far_casters(tune: Res<crate::sky::Tune>, feed: Res<crate::Feed>, mut frame: Local<u32>, mut commands: Commands, q: Query<(Entity, &GlobalTransform, &Aabb, Has<FarNoShadow>), With<SmallCaster>>) {
    *frame += 1;
    if *frame % 8 != 0 {
        return;
    }
    let reach = tune.shadow_small;
    for (e, gt, aabb, off) in q.iter() {
        let d = gt.transform_point(Vec3::from(aabb.center)).distance(feed.cam);
        let want = reach > 0.0 && if off { d > reach - 5.0 } else { d > reach + 5.0 };
        if want != off {
            if want {
                commands.entity(e).insert((NotShadowCaster, FarNoShadow));
            } else {
                commands.entity(e).remove::<(NotShadowCaster, FarNoShadow)>();
            }
        }
    }
}

/// Gives back (or takes again) the sun shadows of the culled surfaces when `gfx shadow_cull`
/// changes.
pub fn recull(tune: Res<crate::sky::Tune>, mut was: Local<Option<bool>>, mut commands: Commands, culled: Query<Entity, With<ShadowCulled>>) {
    let on = tune.shadow_cull > 0.5;
    if was.replace(on).is_none_or(|w| w == on) {
        return;
    }
    for e in culled.iter() {
        if on {
            commands.entity(e).insert(NotShadowCaster);
        } else {
            commands.entity(e).remove::<NotShadowCaster>();
        }
    }
}

#[derive(Default)]
pub struct Mirror {
    ents: Vec<Option<Entity>>,
    meshes: HashMap<u64, (Weak<MeshData>, Handle<Mesh>, Aabb)>,
    /// nodes made and removed, for whoever grows grass on the ground (`grass.rs`)
    pub seen: crate::grass::Seen,
    /// The inverse bind poses of each skinned mesh's skeleton, by mesh id: every figure that
    /// shares the mesh shares them.
    binds: HashMap<u64, Handle<SkinnedMeshInverseBindposes>>,
}

pub fn v3(v: &chore_core::math::V3) -> Vec3 {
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
    // A skinned mesh (the characters) stays in the main world as well: Bevy works out its bounds
    // every frame from the mesh's per-joint boxes and where the joints are
    // (`DynamicSkinnedMeshBounds`), and reads those boxes from the asset.
    let skinned = !m.w.is_empty();
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, if skinned { RenderAssetUsages::default() } else { RenderAssetUsages::RENDER_WORLD });
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tan);
    mesh.insert_indices(Indices::U32(idx));
    if skinned {
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(m.w.iter().map(|w| w.bone.map(u16::from)).collect()));
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, m.w.iter().map(|w| w.weight.map(|x| x as f32 / 255.0)).collect::<Vec<[f32; 4]>>());
        if let Err(e) = mesh.generate_skinned_mesh_bounds() {
            warn!("skinned mesh without bounds: {e}");
        }
    }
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
    /// What makes a mesh entity a skinned one: the bone entities as its joints, and the inverse
    /// bind poses (a move by minus each bone's bind pivot). Bevy then puts every vertex where its
    /// joints take it whatever the entity's own transform is, turns normals and tangents with
    /// them, and writes the previous frame's joints for motion vectors.
    fn skin(&mut self, mesh: u64, skin: &gfx::Skin, binds: &mut Assets<SkinnedMeshInverseBindposes>) -> (SkinnedMesh, DynamicSkinnedMeshBounds) {
        let inverse_bindposes = self.binds.entry(mesh).or_insert_with(|| binds.add(skin.bind.iter().map(|p| Mat4::from_translation(-v3(p))).collect::<Vec<_>>())).clone();
        // a bone that is not there (it never should be) leaves its vertices in the rest pose
        let joints = skin.bones.iter().map(|b| self.ents.get(b.0 as usize).copied().flatten().unwrap_or(Entity::PLACEHOLDER)).collect();
        (SkinnedMesh { inverse_bindposes, joints }, DynamicSkinnedMeshBounds)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn apply(&mut self, scene: &mut gfx::Scene, cull: bool, mats: &mut Mats, materials: &mut Assets<StandardMaterial>, paints: &mut Assets<Paint>, marked: &mut Assets<crate::mats::MarkedMat>, commands: &mut Commands, meshes: &mut Assets<Mesh>, binds: &mut Assets<SkinnedMeshInverseBindposes>, nodes: &mut Query<(&mut Transform, &mut Visibility), With<NodeTag>>) {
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
            let meshes = &self.meshes;
            self.binds.retain(|id, _| meshes.contains_key(id));
        }
        for h in &created {
            let Some(n) = scene.get(*h) else { continue };
            if n.surfs.iter().any(|s| crate::grass::Seen::wanted(&s.1)) {
                self.seen.made.push((h.0, n.surfs.iter().filter(|s| crate::grass::Seen::wanted(&s.1)).cloned().collect()));
            }
            // (the bones of a skinned node were made before it, so their entities are known)
            let skins: Vec<_> = n.skin.as_ref().map_or(vec![], |s| n.surfs.iter().map(|(m, _)| self.skin(m.id, s, binds)).collect());
            let mut skins = skins.into_iter();
            let mut e = commands.spawn((NodeTag, transform(n), visibility(n)));
            if n.surfs.len() == 1 {
                let (mesh, aabb) = self.mesh(&n.surfs[0].0, meshes);
                e.insert((Mesh3d(mesh), aabb));
                if let Some((near, far)) = n.range {
                    // a level of detail: cross-faded with its neighbours over the last few metres
                    let fade = 10.0f32.min(near * 0.5);
                    e.insert(VisibilityRange { start_margin: (near - fade).max(0.0)..near, end_margin: if far < 1e9 { (far - fade)..far } else { f32::MAX..f32::MAX }, use_aabb: true });
                }
                if let Some(s) = skins.next() {
                    e.insert(s);
                }
                mats.get(n.surfs[0].1, materials, paints, marked).insert(&mut e);
                if !n.shadows {
                    e.insert(NotShadowCaster);
                } else if shadow_free(&n.surfs[0].1, n.range) {
                    e.insert(ShadowCulled);
                    if cull {
                        e.insert(NotShadowCaster);
                    }
                } else if small(&aabb, v3(&n.scale)) {
                    e.insert(SmallCaster);
                }
            }
            let id = e.id();
            if n.surfs.len() > 1 {
                for (m, mat) in &n.surfs {
                    let (mesh, aabb) = self.mesh(m, meshes);
                    let mut c = commands.spawn((Mesh3d(mesh), aabb, Transform::IDENTITY, ChildOf(id)));
                    if let Some(s) = skins.next() {
                        c.insert(s);
                    }
                    mats.get(*mat, materials, paints, marked).insert(&mut c);
                    if !n.shadows {
                        c.insert(NotShadowCaster);
                    } else if shadow_free(mat, n.range) {
                        c.insert(ShadowCulled);
                        if cull {
                            c.insert(NotShadowCaster);
                        }
                    } else if small(&aabb, v3(&n.scale)) {
                        c.insert(SmallCaster);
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
