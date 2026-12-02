use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = prism(ellipse(0.0, 0.0, 10.0, 6.0), 0.0, 8.0)?;
    fillet(&b, at_height(&b, 8.0), 2.0)
}
