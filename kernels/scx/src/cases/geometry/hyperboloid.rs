use crate::kit::*;
use crate::kit_misc::*;

/// scx's sections have no hyperbola to turn: the section, from the axis at z = -6 out to the
/// rim, along the hyperbola x^2/16 - z^2/36 = 1 (the rational quadratic on its ends and
/// (2 sqrt 2, 0), where their tangents meet, weighted cosh T = sqrt 2) and back to the axis at
/// z = 6, as one rational B-spline turned about z: a NURBS surface of revolution with its ends
/// creased on, closed by nurbs_solid.
pub fn build() -> R<Brep> {
    let r = 4.0 * 2f64.sqrt();
    nurbs_turned(
        &[([0.0, -6.0], 1.0), ([r / 2.0, -6.0], 1.0), ([r, -6.0], 1.0), ([r / 2.0, 0.0], 2f64.sqrt()), ([r, 6.0], 1.0), ([r / 2.0, 6.0], 1.0), ([0.0, 6.0], 1.0)],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 3.0],
    )
}
