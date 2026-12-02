use crate::kit::*;
use crate::kit_misc::*;

/// The standard biquadratic NURBS ball of radius 5, closed on its one face.
pub fn build() -> R<Brep> {
    nurbs_solid(nurbs_ball([5.0; 3])?)
}
