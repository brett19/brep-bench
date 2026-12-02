use crate::kit::*;
use crate::kit_edit::*;

/// The beveled frustum is its section turned about z.
pub fn build() -> R<Brep> {
    let body = turned_poly(&[[0.0, 0.0], [6.0, 0.0], [3.5, 5.0], [2.0, 6.0], [0.0, 6.0]])?;
    delete_at(&body, &[rz(2.75, 5.5)])
}
