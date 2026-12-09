//! The building site's night watchman's dog (`site.rs`; where it is and what it is at is
//! `Render::site_dog`, handed over by the feature each frame): the hound, as the warehouse's
//! guard dogs are (`render/stealthgfx.rs`).
use super::*;

#[derive(Default)]
pub(crate) struct SiteGfx {
    dog: Option<Rig>,
}

/// The site's posing (`render::POSING`).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Around, |r, cx| {
    if let Some(dog) = r.handed.take::<Option<crate::site::DogView>>() {
        r.site_dog = dog;
    }
    let dog = r.site_dog;
    match (dog, r.site.dog.is_some()) {
        (Some(_), false) => {
            let hound_mat = r.mats.tex[crate::tex::T_HOUND].clone();
            r.site.dog = Some(build_rig(cx.scene, &hound_mat, &r.hound_surf, true));
        }
        (None, true) => {
            if let Some(rig) = r.site.dog.take() {
                cx.scene.remove(rig.root);
            }
        }
        _ => {}
    }
    if let (Some(d), Some(rig)) = (dog, r.site.dog.as_ref()) {
        animate_dog(cx.scene, rig, d.x, d.z, d.h, d.speed, d.stride, if d.speed < 0.3 { DogMood::Held } else { DogMood::Loose }, r.time);
    }
})];
