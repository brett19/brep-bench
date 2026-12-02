use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let r = rounded(&[([-25.0, -15.0], 4.0), ([25.0, -15.0], 4.0), ([25.0, 15.0], 4.0), ([-25.0, 15.0], 4.0)]);
    let b = cut(&boxed([-40.0, -30.0, 0.0], [40.0, 30.0, 16.0])?, &prism(r, 6.0, 11.0)?)?;
    fillet(&b, at_height(&b, 6.0), 4.0)
}
