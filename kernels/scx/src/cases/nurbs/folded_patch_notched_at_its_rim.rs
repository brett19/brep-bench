use crate::kit::*;
use super::cuspidal_patch_sliced_through_its_cusp::{block_by_replacing, patch};

/// The block (made by face replacement) under the part 13/20 ≤ u ≤ 1 of the folded quartic patch, less the box.
pub fn build() -> R<Brep> {
    let s = patch(&[1.0, 0.0, -1.0 / 3.0, 0.0, 1.0], &[0.8, 0.2, 0.8, 0.2, 0.8])?;
    let a = block_by_replacing(s, 0.65, 0.0)?;
    cut(&a, &boxed([0.05, -1.0, -1.0], [0.5, 0.5, 3.0])?)
}
