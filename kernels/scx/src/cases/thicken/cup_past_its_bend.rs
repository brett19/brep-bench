use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    thick(&cup_sheet(4.0, 2.0, 10.0)?, toward(rz(5.0, 9.0), 3.0), Join::Extend)
}
