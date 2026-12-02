use crate::kit::*;
use crate::kit_edit::*;

/// The beveled block is its side section extruded along y.
pub fn build() -> R<Brep> {
    let block = xz_prism(&[[0.0, 0.0], [20.0, 0.0], [20.0, 7.0], [17.0, 10.0], [0.0, 10.0]], 0.0, 10.0)?;
    delete_at(&block, &[[18.5, 5.0, 8.5]])
}
