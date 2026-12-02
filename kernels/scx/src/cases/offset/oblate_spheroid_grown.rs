use crate::kit::*;
use crate::kit_offset::*;

/// The spheroid as its half section (two quarter ellipses) turned about z, grown by 1.
pub fn build() -> R<Brep> {
    grow_round(&rev(spheroid_section(6.0, 3.0))?, 1.0)
}
