use crate::kit::*;

/// The block under the Bézier dome, less the cylinder of radius 3 about x = 12, y = 8, run from
/// below the floor to above the dome.
pub fn build() -> R<Brep> {
    cut(&super::bezier_dome::block()?, &zcyl(12.0, 8.0, 3.0, -1.0, 20.0)?)
}
