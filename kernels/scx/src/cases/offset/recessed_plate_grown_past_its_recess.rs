use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let plate = cut(&boxed([-10.0, -10.0, 0.0], [10.0, 10.0, 4.0])?, &zcyl(0.0, 0.0, 3.0, 3.0, 5.0)?)?;
    grow_round(&plate, 4.0)
}
