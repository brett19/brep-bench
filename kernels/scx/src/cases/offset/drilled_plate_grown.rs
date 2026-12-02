use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&drilled(3.0, 10.0, 4.0)?, 1.0)
}
