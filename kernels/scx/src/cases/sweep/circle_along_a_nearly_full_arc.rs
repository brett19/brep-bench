use crate::kit::*;
use crate::kit_sweep::*;

pub fn build() -> R<Brep> {
    let plane = frame([10.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    let most = arc([0.0; 3], [0.0, 0.0, 1.0], [10.0, 0.0, 0.0], 350f64.to_radians())?;
    sweep(&region(circle(0.0, 0.0, 2.0), vec![])?, &plane, &[most])
}
