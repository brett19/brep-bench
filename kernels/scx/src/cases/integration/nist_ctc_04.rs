use crate::kit::*;

/// A reference shape: the solid is the one in the case's STEP file, which a case may not read
/// at run time nor take in as its own faces.
pub fn build() -> R<Brep> {
    refuse("not modelled: the reference part has not been rebuilt feature by feature with scx's operations, and an implementation may not read the reference STEP file at run time")
}
