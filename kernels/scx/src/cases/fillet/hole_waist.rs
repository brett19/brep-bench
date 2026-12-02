use crate::kit::*;
use crate::kit_fillet::*;

/// Both rims of the hole through the 2-thick plate rounded 1: the rounds meet at the waist.
pub fn build() -> R<Brep> {
    let b = cut(&boxed([-10.0, -10.0, 0.0], [10.0, 10.0, 2.0])?, &zcyl(0.0, 0.0, 3.0, -1.0, 3.0)?)?;
    let mut rims = on_circle(&b, [0.0, 0.0, 2.0], 3.0);
    rims.extend(on_circle(&b, [0.0; 3], 3.0));
    fillet(&b, rims, 1.0)
}
