use crate::kit::*;
use crate::kit_fillet::*;
use crate::params::param;

pub fn build() -> R<Brep> {
    let (r, h) = (param("radius", 5.0), param("height", 10.0));
    let b = zcyl(0.0, 0.0, r, 0.0, h)?;
    fillet(&b, on_circle(&b, [0.0, 0.0, h], r), param("round", 1.0))
}
