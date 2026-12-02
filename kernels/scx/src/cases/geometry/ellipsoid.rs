use crate::kit::*;
use crate::kit_misc::*;

/// scx has no ellipsoid: the rational NURBS ball of radius 1 stretched by 6, 4 and 3 (its net
/// scaled), closed on its one face.
pub fn build() -> R<Brep> {
    nurbs_solid(nurbs_ball([6.0, 4.0, 3.0])?)
}
