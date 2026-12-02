use crate::kit::*;
use crate::kit_edit::*;

/// The grooved shaft is its section turned about z.
pub fn build() -> R<Brep> {
    let shaft = turned_poly(&[
        [0.0, 0.0], [5.0, 0.0], [5.0, 8.0], [3.0, 10.0], [5.0, 12.0], [5.0, 20.0], [0.0, 20.0],
    ])?;
    delete_at(&shaft, &[rz(4.0, 9.0), rz(4.0, 11.0)])
}
