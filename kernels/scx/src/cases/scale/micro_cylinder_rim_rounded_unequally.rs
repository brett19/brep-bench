use crate::kit::*;
use crate::kit_misc::*;

/// scx's blends take a conic section only with equal feet, and it turns an ellipse to a
/// procedural surface it neither meshes nor writes: the pin's section (the axis, the floor, the
/// side to z = 0.07, the quarter ellipse as the rational quadratic it is, on its ends and the
/// corner (0.05, 0.1) weighted sqrt 2/2, and the top) as one rational B-spline turned about z,
/// a NURBS surface of revolution creased at the rims, closed by nurbs_solid.
pub fn build() -> R<Brep> {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    nurbs_turned(
        &[
            ([0.0, 0.0], 1.0), ([0.025, 0.0], 1.0), ([0.05, 0.0], 1.0), ([0.05, 0.035], 1.0), ([0.05, 0.07], 1.0),
            ([0.05, 0.1], h), ([0.04, 0.1], 1.0), ([0.02, 0.1], 1.0), ([0.0, 0.1], 1.0),
        ],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0, 4.0],
    )
}
