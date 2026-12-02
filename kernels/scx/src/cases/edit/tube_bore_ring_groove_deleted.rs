use crate::kit::*;
use crate::kit_edit::*;

/// The grooved tube is its section turned about z.
pub fn build() -> R<Brep> {
    let tube = turned_poly(&[
        [4.0, 0.0], [10.0, 0.0], [10.0, 20.0], [4.0, 20.0],
        [4.0, 12.0], [6.0, 12.0], [6.0, 8.0], [4.0, 8.0],
    ])?;
    delete_at(&tube, &[rz(6.0, 10.0), rz(5.0, 12.0), rz(5.0, 8.0)])
}
