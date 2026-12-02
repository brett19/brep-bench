use crate::kit::*;

/// The region in (x, z) turned a whole turn. scx's planar segments have no rational kind, so the
/// weighted quadratic is given as the circular arc it is exactly: about the origin, radius 10,
/// from (5√3, −5) to (0, 10).
pub fn build() -> R<Brep> {
    let a = 5.0 * 3f64.sqrt();
    let r = region(
        vec![
            Segment::line(p2(0.0, -5.0), p2(a, -5.0)),
            Segment::arc(p2(0.0, 0.0), p2(a, -5.0), p2(0.0, 10.0), scx_planar::Sense::Forward),
            Segment::line(p2(0.0, 10.0), p2(0.0, -5.0)),
        ],
        vec![],
    )?;
    revolve_z(&r, 360.0)
}
