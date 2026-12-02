use crate::kit::*;
use crate::kit_edit::*;

/// The grooved shaft is its section turned about z.
pub fn build() -> R<Brep> {
    let shaft = turned(vec![
        ln([0.0, 0.0], [5.0, 0.0]),
        ln([5.0, 0.0], [5.0, 8.5]),
        arc([5.0, 10.0], [5.0, 8.5], [5.0, 11.5], false),
        ln([5.0, 11.5], [5.0, 20.0]),
        ln([5.0, 20.0], [0.0, 20.0]),
        ln([0.0, 20.0], [0.0, 0.0]),
    ])?;
    delete_at(&shaft, &[rz(3.5, 10.0)])
}
