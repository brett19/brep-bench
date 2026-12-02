use crate::kit::*;
use crate::kit_offset::*;

/// The floor and the wall rising from the y axis at 60 degrees over it, stitched, thickened
/// to the outside of the crease (below the floor).
pub fn build() -> R<Brep> {
    let s3 = 3.0_f64.sqrt();
    let floor = rect_sheet(&at([0.0; 3]), 10.0, 8.0)?;
    let wall = rect_sheet(&fr([0.0; 3], [-s3 / 2.0, 0.0, 0.5], [0.5, 0.0, s3 / 2.0])?, 10.0, 8.0)?;
    thick(&stitched(&[floor, wall])?, toward([5.0, 4.0, -0.5], 1.0), Join::Extend)
}
