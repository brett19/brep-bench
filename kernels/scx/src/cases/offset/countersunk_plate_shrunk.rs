use crate::kit::*;
use crate::kit_offset::*;

/// The plate with a bore of radius 4 up to z = 6 and a 90 degree countersink to radius 8 at its
/// top, the hole's section turned about z, shrunk by 1.
pub fn build() -> R<Brep> {
    let hole = rev(polygon(&[[0.0, -1.0], [4.0, -1.0], [4.0, 6.0], [9.0, 11.0], [0.0, 11.0]]))?;
    let plate = cut(&boxed([-20.0, -20.0, 0.0], [20.0, 20.0, 10.0])?, &hole)?;
    grow_round(&plate, -1.0)
}
