use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let s = 15.0_f64.sqrt();
    let b = turned(vec![
        line([0.0, 0.0], [s, 0.0]),
        arc([s, 1.0], [s, 0.0], [5.0 * s / 4.0, 1.25], true),
        arc([0.0, 0.0], [5.0 * s / 4.0, 1.25], [0.0, 5.0], true),
        line([0.0, 5.0], [0.0, 0.0]),
    ])?;
    shell(&b, &[], -2.0, Join::Extend)
}
