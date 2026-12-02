//! The disc less the counterbore, then the hole, then the countersink (a cone from its point at
//! z = −4 to the circle of radius 4 on the floor), each its own cut.
use crate::kit::*;

pub fn build() -> R<Brep> {
    let disc = zcyl(0.0, 0.0, 100.0, -20.0, 20.0)?;
    let disc = cut(&disc, &zcyl(0.0, 0.0, 60.0, 0.0, 21.0)?)?;
    let disc = cut(&disc, &zcyl(59.9, 0.0, 3.5, -15.0, 0.0)?)?;
    cut(&disc, &cone([59.9, 0.0, -4.0], [0.0, 0.0, 1.0], 0.0, 4.0, 4.0)?)
}
