use crate::kit::*;
use crate::kit_misc::*;

/// scx turns this arc to a procedural surface it neither meshes nor writes: the arc of radius 5
/// about (-3, 0) from (0, -4) to (0, 4) as the rational quadratic it is (its ends and (16/3, 0),
/// where their tangents meet, weighted cos 53.13 = 3/5), turned about z as a NURBS surface of
/// revolution with a pole at each end, closed by nurbs_solid.
pub fn build() -> R<Brep> {
    nurbs_turned(&[([0.0, -4.0], 1.0), ([16.0 / 3.0, 0.0], 0.6), ([0.0, 4.0], 1.0)], vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0])
}
