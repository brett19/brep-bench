use crate::kit::*;
use crate::kit_misc::*;

/// scx's revolve turns no Bezier segment: the section, the parabola x^2 = 8z from its vertex
/// to (8, 8) (the quadratic Bezier on its ends and (4, 0), where their tangents meet) and back
/// along z = 8 to the axis, as one B-spline turned about z: a NURBS surface of revolution with
/// its flat end creased on, closed by nurbs_solid.
pub fn build() -> R<Brep> {
    nurbs_turned(
        &[([0.0, 0.0], 1.0), ([4.0, 0.0], 1.0), ([8.0, 8.0], 1.0), ([4.0, 8.0], 1.0), ([0.0, 8.0], 1.0)],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0],
    )
}
