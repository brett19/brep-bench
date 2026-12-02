use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = zcyl(0.0, 0.0, 5.0, 0.0, 10.0)?;
    fillet(&b, on_circle(&b, [0.0, 0.0, 10.0], 5.0), 1.0)
}
