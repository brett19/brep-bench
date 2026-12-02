use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_sharp(&boxed([0.0; 3], [10.0, 8.0, 6.0])?, -1.0)
}
