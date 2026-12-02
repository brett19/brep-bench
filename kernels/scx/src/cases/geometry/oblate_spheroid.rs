use crate::kit::*;
use crate::kit_misc::*;

/// scx turns an ellipse to a procedural surface it neither meshes nor writes: the rational
/// NURBS ball of radius 1 stretched by 6, 6 and 3 (its net scaled), closed on its one face.
pub fn build() -> R<Brep> {
    nurbs_solid(nurbs_ball([6.0, 6.0, 3.0])?)
}
