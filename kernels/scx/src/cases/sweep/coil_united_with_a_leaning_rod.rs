use crate::kit::*;

/// The disk about (7, 0.75) in the plane y = 0 screwed two turns about the z axis, rising 2.5 a
/// turn (scx's screw), united with the rod.
pub fn build() -> R<Brep> {
    let motion = scx_make::Screw { pitch: 2.5, turns: 2.0, law: vec![], walls: scx_make::Walls::Pieces };
    let coil = scx_make::screw(&region(circle(7.0, 0.75, 0.5), vec![])?, &xz(), scx_make::ScrewAxis::of(&xz()), &motion, &doc())?.body;
    let rod = cyl([2.5, -6.5, 0.5], [-1.0, 2.5, 1.0], 2.0, 15.0)?;
    union(&coil, &rod)
}
