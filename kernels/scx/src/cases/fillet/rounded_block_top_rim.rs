use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let plan = rounded(&[([-10.0, -6.0], 3.0), ([10.0, -6.0], 3.0), ([10.0, 6.0], 3.0), ([-10.0, 6.0], 3.0)]);
    let b = prism(plan, 0.0, 5.0)?;
    fillet(&b, at_height(&b, 5.0), 1.0)
}
