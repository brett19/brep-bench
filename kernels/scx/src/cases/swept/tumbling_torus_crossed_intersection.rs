use crate::kit::*;
use crate::kit_swept::*;

/// The crossed forward and reverse sweeps (each as its own case builds it), combined.
pub fn build() -> R<Brep> {
    let a = tumbling_torus([3.0, 0.0, 2.0], 0.22, 0.7, 45.0, 20.0, 0.7071, -1.0, -100.0, 100.0)?;
    let b = tumbling_torus([3.0, 0.0, 2.0], 0.22, 0.7, 45.0, 20.0, 0.7071, 1.0, -100.0, 100.0)?;
    common(&a, &b)
}
