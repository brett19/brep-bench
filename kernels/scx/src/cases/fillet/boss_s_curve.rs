use crate::kit::*;
use crate::kit_fillet::*;

/// The boss's top rim and its root both rounded 2.
pub fn build() -> R<Brep> {
    let b = union(&boxed([-20.0, -20.0, 0.0], [20.0, 20.0, 4.0])?, &zcyl(0.0, 0.0, 5.0, 4.0, 8.0)?)?;
    let mut rims = on_circle(&b, [0.0, 0.0, 8.0], 5.0);
    rims.extend(on_circle(&b, [0.0, 0.0, 4.0], 5.0));
    fillet(&b, rims, 2.0)
}
