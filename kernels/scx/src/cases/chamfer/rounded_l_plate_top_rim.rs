use crate::kit::*;
use crate::kit_fillet::*;

/// The L-shaped plate 12 thick, its six corners rounded to 5, its top rim chamfered 2.
pub fn build() -> R<Brep> {
    let l = rounded(&[
        ([0.0, 0.0], 5.0),
        ([60.0, 0.0], 5.0),
        ([60.0, 20.0], 5.0),
        ([20.0, 20.0], 5.0),
        ([20.0, 40.0], 5.0),
        ([0.0, 40.0], 5.0),
    ]);
    let b = prism(l, 0.0, 12.0)?;
    chamfer(&b, at_height(&b, 12.0), 2.0)
}
