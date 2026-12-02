use crate::kit::*;
use crate::kit_edit::*;

/// The grooved frustum is its section turned about z.
pub fn build() -> R<Brep> {
    let body = turned_poly(&[
        [0.0, 0.0], [6.0, 0.0], [4.8, 8.0], [4.0, 8.0],
        [4.0, 12.0], [4.2, 12.0], [3.0, 20.0], [0.0, 20.0],
    ])?;
    delete_at(&body, &[rz(4.0, 10.0), rz(4.4, 8.0), rz(4.1, 12.0)])
}
