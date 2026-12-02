use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    thick(&bent_sheet()?, toward([-5.0, 4.0, 1.5], 3.0), Join::Extend)
}
