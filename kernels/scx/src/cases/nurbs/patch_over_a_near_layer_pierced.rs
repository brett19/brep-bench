use crate::kit::*;
use super::cuspidal_patch_sliced_through_its_cusp::{block_by_replacing, patch};

/// The block (made by face replacement) under the part 13/20 ≤ u ≤ 1 of the quartic patch, less the square hole.
pub fn build() -> R<Brep> {
    let s = patch(&[1.0, 0.0, -1.0 / 3.0, 0.0, 1.0], &[0.799, 0.2005, 0.8, 0.1995, 0.801])?;
    let a = block_by_replacing(s, 0.65, 0.0)?;
    cut(&a, &boxed([0.4, 0.3, -1.0], [0.7, 0.6, 3.0])?)
}
