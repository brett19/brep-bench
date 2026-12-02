use crate::kit::*;
use crate::kit_misc::*;

/// The drilled plate with every face moved out 30, its convex edges and corners rounded.
pub fn build() -> R<Brep> {
    let plate = cut(&boxed([-100.0, -100.0, 0.0], [100.0, 100.0, 40.0])?, &zcyl(0.0, 0.0, 30.0, -1.0, 41.0)?)?;
    grown(&plate, 30.0, true)
}
