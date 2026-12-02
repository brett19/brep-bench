use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    grow_round(&drilled(20.0, 30.0, 4.0)?, 20.0)
}
