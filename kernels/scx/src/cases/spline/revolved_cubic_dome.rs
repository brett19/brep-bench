use crate::kit::*;

/// The region in (x, z) bounded by the axis, the base and the cubic Bézier, turned a whole turn.
pub fn build() -> R<Brep> {
    let r = region(
        vec![
            Segment::line(p2(0.0, 0.0), p2(9.0, 0.0)),
            Segment::cubic(p2(9.0, 0.0), p2(12.0, 4.0), p2(9.0, 10.0), p2(0.0, 10.0)),
            Segment::line(p2(0.0, 10.0), p2(0.0, 0.0)),
        ],
        vec![],
    )?;
    revolve_z(&r, 360.0)
}
