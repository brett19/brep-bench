use crate::kit::*;
use crate::kit_sweep::*;

pub fn build() -> R<Brep> {
    let plane = frame([10.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    let quarter = arc([0.0; 3], [0.0, 0.0, 1.0], [10.0, 0.0, 0.0], FRAC_PI_2)?;
    sweep(&region(circle(0.0, 0.0, 2.0), vec![])?, &plane, &[quarter])
}
