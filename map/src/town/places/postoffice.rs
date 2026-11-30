//! The post office: a town-centre block (`centre_block`) with the newsagent's on the corner, the
//! pillar box and a red board over its door, on a site that faces its road at any angle.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "postoffice",
    build: Some(build),
    far: Some(SiteKit::centre_far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    let c = at.f;
    centre_block(g, &c, Some(F_SHOP_NEWS));
    // the pillar box and a red board over the door
    let (x, z) = c.p(-19.5, -31.0);
    g.prop(PropKind::Postbox, x, z, 0.0, 0xc01c1c);
    let base = g.level(&sub(&c, -24.0, -28.5), 0.0, 0.0, 48.0, 10.0);
    g.lifted(base, |g| {
        g.cbox(&c, 0xb01c1c, -24.0, -28.75, -18.0, -28.56, 2.75, 3.45);
        g.sign(&c, "POST OFFICE", -21.0, 2.92, -28.78, 0.07, 0xf2efe2);
    });
}
