use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let sheet = rect_sheet(&at([0.0; 3]), 10.0, 8.0)?;
    thick(&sheet, toward([5.0, 4.0, 1.0], 2.0), Join::Extend)
}
