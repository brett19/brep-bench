use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    thick(&cup_sheet(5.0, 1.0, 8.0)?, toward(rz(4.5, 6.0), 3.0), Join::Extend)
}
