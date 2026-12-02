use crate::kit::*;
use crate::kit_misc::*;

/// The rims of radius 5 at z = -5 and 5 joined by straight lines a quarter turn apart, with the
/// two disks: scx's ruled surface takes no closed side, so the side and the disks are one
/// rational NURBS face (round the axis, and linear from pole to rim to rim to pole, the ruling
/// its middle piece), closed by nurbs_solid.
pub fn build() -> R<Brep> {
    twisted_drum(5.0, 5.0)
}
