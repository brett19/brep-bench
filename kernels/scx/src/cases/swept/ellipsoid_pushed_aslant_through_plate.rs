use crate::kit::*;
use crate::kit_swept::*;

/// The ellipsoid is the unit ball stretched by (3, 2, 1.5) and moved to its centre; it is slid
/// by (4, 3, 12) and its sweep cut from the plate.
pub fn build() -> R<Brep> {
    let stretch = Affine::from_axes(v3([3.0, 0.0, 0.0]), v3([0.0, 2.0, 0.0]), v3([0.0, 0.0, 1.5]), p3([-2.0, -1.5, -4.0]));
    let egg = moved(&ball([0.0; 3], 1.0)?, &stretch)?;
    let hole = swept(&egg, slide([4.0, 3.0, 12.0]))?;
    cut_big(&boxed([-15.0, -15.0, 0.0], [15.0, 15.0, 4.0])?, &hole)
}
