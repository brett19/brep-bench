use crate::kit::*;
use crate::kit_edit::*;

/// The beveled cylinder is its section turned about z.
pub fn build() -> R<Brep> {
    let body = turned_poly(&[[0.0, 0.0], [6.0, 0.0], [6.0, 8.0], [4.0, 10.0], [0.0, 10.0]])?;
    delete_at(&body, &[rz(5.0, 9.0)])
}
