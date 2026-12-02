use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let plate = cut(&boxed([0.0; 3], [10.0, 10.0, 2.0])?, &boxed([3.0, 3.0, -1.0], [7.0, 7.0, 3.0])?)?;
    grow_round(&plate, 1.0)
}
