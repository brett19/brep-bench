use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let pocket = extrude(&region(rounded_rect(10.0, 7.0, 2.0), vec![])?, &at([0.0; 3]), 4.0, 11.0)?;
    let block = cut(&boxed([-20.0, -15.0, 0.0], [20.0, 15.0, 10.0])?, &pocket)?;
    grow_round(&block, 3.0)
}
