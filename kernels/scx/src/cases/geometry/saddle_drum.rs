use crate::kit::*;
use crate::kit_misc::*;

/// The cylinder of radius 8 with its top face given the bilinear saddle (scx's replace_faces).
pub fn build() -> R<Brep> {
    saddle_drum()
}
