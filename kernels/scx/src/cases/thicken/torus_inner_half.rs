use crate::kit::*;
use crate::kit_offset::*;

/// The torus face (6, 2) over v 1/4..3/4 (the half of its tube toward the axis), thickened
/// away from the middle circle.
pub fn build() -> R<Brep> {
    let sheet = face_sheet(torus_surface(at([0.0; 3]), 6.0, 2.0)?, 0.0, 0.25, 1.0, 0.75)?;
    thick(&sheet, toward(rz(3.5, 0.0), 1.0), Join::Extend)
}
