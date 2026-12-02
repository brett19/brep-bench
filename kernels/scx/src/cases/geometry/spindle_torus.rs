use crate::kit::*;
use crate::kit_misc::*;

/// scx's torus is a ring torus only, and its revolve of the outer arc is a procedural surface
/// it neither meshes nor writes: the arc of radius 5 about (3, 0) from (0, -4) through (8, 0) to
/// (0, 4), as two rational quadratics (each on its ends and where their tangents meet, (8, -10)
/// and (8, 10), weighted cos 63.43 = 1/sqrt 5), turned about z as a NURBS surface of revolution
/// with a pole at each end, closed by nurbs_solid.
pub fn build() -> R<Brep> {
    let w = 1.0 / 5f64.sqrt();
    nurbs_turned(
        &[([0.0, -4.0], 1.0), ([8.0, -10.0], w), ([8.0, 0.0], 1.0), ([8.0, 10.0], w), ([0.0, 4.0], 1.0)],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0],
    )
}
