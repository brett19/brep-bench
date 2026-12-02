use crate::kit::*;
use crate::kit_misc::*;

/// scx's sections have no hyperbola to turn: the section, the hyperbola z^2/9 - x^2/16 = 1 from
/// its vertex to (4 sqrt 3, 6) (the rational quadratic on its ends and (4/sqrt 3, 3), where
/// their tangents meet, weighted cosh(T/2) = sqrt(3/2)) and back along z = 6 to the axis, as one
/// rational B-spline turned about z: a NURBS surface of revolution with its flat end creased on,
/// closed by nurbs_solid.
pub fn build() -> R<Brep> {
    let r = 4.0 * 3f64.sqrt();
    nurbs_turned(
        &[([0.0, 3.0], 1.0), ([4.0 / 3f64.sqrt(), 3.0], 1.5f64.sqrt()), ([r, 6.0], 1.0), ([r / 2.0, 6.0], 1.0), ([0.0, 6.0], 1.0)],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0],
    )
}
