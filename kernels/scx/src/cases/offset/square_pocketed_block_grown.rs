use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let block = cut(&boxed([0.0; 3], [20.0, 20.0, 6.0])?, &boxed([6.0, 6.0, 3.0], [14.0, 14.0, 7.0])?)?;
    grow_round(&block, 1.0)
}
