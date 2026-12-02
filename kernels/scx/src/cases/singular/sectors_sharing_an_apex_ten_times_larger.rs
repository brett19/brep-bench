use crate::kit::*;
use crate::kit_misc::*;

/// Two spherical sectors (a region turned about its axis), the second turned 60 about y.
pub fn build() -> R<Brep> {
    let a = sector(100.0, 45.0)?;
    let b = turned(&a, [0.0; 3], [0.0, 1.0, 0.0], 60.0)?;
    common(&a, &b)
}
