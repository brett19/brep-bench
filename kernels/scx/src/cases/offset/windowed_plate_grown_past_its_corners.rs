use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let window = extrude(&region(rounded_rect(10.0, 7.0, 2.0), vec![])?, &at([0.0; 3]), -1.0, 5.0)?;
    let plate = cut(&boxed([-20.0, -15.0, 0.0], [20.0, 15.0, 4.0])?, &window)?;
    grow_round(&plate, 3.0)
}
