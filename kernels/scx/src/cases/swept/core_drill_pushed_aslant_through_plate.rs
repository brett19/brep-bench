use crate::kit::*;
use crate::kit_swept::*;

/// The tube (radii 1.5 and 2.5, 12 long) along u, 30 degrees from z, pushed 24 along u through
/// the plate.
pub fn build() -> R<Brep> {
    let u = [sind(30.0), 0.0, cosd(30.0)];
    let o = along([0.0, 0.0, 2.0], -18.0, u);
    let tube = cut(&cyl(o, u, 2.5, 12.0)?, &cyl(o, u, 1.5, 12.0)?)?;
    let hole = swept(&tube, slide([24.0 * u[0], 0.0, 24.0 * u[2]]))?;
    cut_big(&boxed([-10.0, -10.0, 0.0], [10.0, 10.0, 4.0])?, &hole)
}
