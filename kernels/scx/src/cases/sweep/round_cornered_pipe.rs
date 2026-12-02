use crate::kit::*;

/// The two runs (each the disk swept straight: a cylinder) and the wedge outside the corner: the
/// half of the disk there turned a quarter turn about the z axis, from -y to +x.
pub fn build() -> R<Brep> {
    let first = cyl([-30.0, 0.0, 0.0], [1.0, 0.0, 0.0], 3.0, 30.0)?;
    let second = cyl([0.0; 3], [0.0, 1.0, 0.0], 3.0, 30.0)?;
    let half = region(
        vec![
            Segment::arc(p2(0.0, 0.0), p2(0.0, -3.0), p2(0.0, 3.0), scx_planar::Sense::Forward),
            Segment::line(p2(0.0, 3.0), p2(0.0, -3.0)),
        ],
        vec![],
    )?;
    let wedge = revolve(&half, &xz(), Some((-FRAC_PI_2, 0.0)))?;
    boolean_all(&first, &[second, wedge], BooleanOp::Union)
}
