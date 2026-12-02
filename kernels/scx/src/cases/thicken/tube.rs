use crate::kit::*;
use crate::kit_offset::*;

/// The whole cylinder face of radius 5 (u is arc length round it), z 0..10.
pub fn build() -> R<Brep> {
    let sheet = face_sheet(cylinder_surface(at([0.0; 3]), 5.0)?, 0.0, 0.0, TAU * 5.0, 10.0)?;
    thick(&sheet, toward(rz(5.5, 5.0), 1.0), Join::Extend)
}
