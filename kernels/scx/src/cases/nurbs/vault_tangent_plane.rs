use crate::kit::*;
use crate::kit_sweep::*;

/// The vaulted block. scx's stitch does not join the patch's rational edge to an arched side
/// ("waits on fit"), so the block is the arched section (the weighted quadratic drawn as the
/// arc of radius 15 about (y, z) = (0, 1) that it is) extruded from x = −12 to 12, its top face
/// then put on the rational patch (degree 1 along x, 2 along y) by scx's face replacement.
pub fn vault() -> R<Brep> {
    let row = |x: f64| vec![[x, -12.0, 10.0], [x, 0.0, 26.0], [x, 12.0, 10.0]];
    let w = vec![vec![1.0, 0.6, 1.0]; 2];
    let top = surface(bezier_knots(1)?, bezier_knots(2)?, &[row(-12.0), row(12.0)], Some(&w))?;
    let arch = region(
        vec![
            Segment::line(p2(-12.0, 0.0), p2(12.0, 0.0)),
            Segment::line(p2(12.0, 0.0), p2(12.0, 10.0)),
            Segment::arc(p2(0.0, 1.0), p2(12.0, 10.0), p2(-12.0, 10.0), scx_planar::Sense::Forward),
            Segment::line(p2(-12.0, 10.0), p2(-12.0, 0.0)),
        ],
        vec![],
    )?;
    let block = extrude(&arch, &frame([-12.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?, 0.0, 24.0)?;
    let face = face_at(&block, [0.0, 0.0, 16.0])?;
    let s = scx_surface::Surface::Nurbs(std::sync::Arc::new(top));
    Ok(with_cx(|cx| scx_local::replace_faces(&block, &[(face, s)], cx))?.body)
}

/// The vaulted block less the box above z = 16.
pub fn build() -> R<Brep> {
    cut(&vault()?, &boxed([-20.0, -20.0, 16.0], [20.0, 20.0, 40.0])?)
}
