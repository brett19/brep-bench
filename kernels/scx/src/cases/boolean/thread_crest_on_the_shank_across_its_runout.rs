//! The shank turned from its outline, united with the thread's ridge: the trapezoid section
//! screwed about the z axis at pitch 1.25 over more than its length, then cut square at
//! z = 6.25 and z = 15.625 (its common part with a slab-like cylinder between those heights).
use crate::kit::*;

pub fn build() -> R<Brep> {
    let p = 1.25;
    let r1 = 4.0 - 5.0 * 3f64.sqrt() * p / 16.0;
    let shank = revolve_z(
        &region(
            polygon(&[[0.0, 0.0], [4.0, 0.0], [4.0, 7.5], [r1, 10.625], [r1, 18.125], [0.0, 18.125]]),
            vec![],
        )?,
        360.0,
    )?;
    // the ridge's section in the half-plane y = 0, centred on z = 5 (k = 4): w(ρ) wide at ρ
    let w = |rho: f64| p / 8.0 + (4.0 - rho) * 2.0 / 3f64.sqrt();
    let c = 4.0 * p;
    let section = region(
        polygon(&[
            [r1, c - w(r1) / 2.0],
            [4.0, c - w(4.0) / 2.0],
            [4.0, c + w(4.0) / 2.0],
            [r1, c + w(r1) / 2.0],
        ]),
        vec![],
    )?;
    let motion = scx_make::Screw { pitch: p, turns: 10.0, law: vec![], walls: scx_make::Walls::Pieces };
    let helix = scx_make::screw(&section, &xz(), scx_make::ScrewAxis::of(&xz()), &motion, &doc())?.body;
    let ridge = common(&helix, &zcyl(0.0, 0.0, 5.0, 6.25, 15.625)?)?;
    union(&shank, &ridge)
}
