use crate::kit::*;
use crate::kit_offset::*;

/// The whole sphere of radius 5 as one face with no solid, thickened outward.
pub fn build() -> R<Brep> {
    let sheet = face_sheet(sphere_surface(5.0)?, 0.0, 0.0, 1.0, 1.0)?;
    thick(&sheet, toward([0.0, 0.0, 5.5], 1.0), Join::Extend)
}
