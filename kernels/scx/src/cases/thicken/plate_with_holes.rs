use crate::kit::*;
use crate::kit_offset::*;

pub fn build() -> R<Brep> {
    let square = polygon(&[[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]]);
    let sheet = plane_sheet(&at([0.0; 3]), square, vec![circle(-5.0, 0.0, 3.0), circle(5.0, 0.0, 3.0)])?;
    thick(&sheet, Thicken::Both { out: mm(1.0), inside: mm(1.0) }, Join::Extend)
}
