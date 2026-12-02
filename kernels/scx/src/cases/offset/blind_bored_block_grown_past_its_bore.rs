use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let block = cut(&boxed([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?, &zcyl(0.0, 0.0, 3.0, 2.0, 12.0)?)?;
    grow_round(&block, 4.0)
}
