use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = turned(vec![
        arc([0.0, 0.0], [5.0, 0.0], [0.0, 5.0], true),
        line([0.0, 5.0], [0.0, 0.0]),
        line([0.0, 0.0], [5.0, 0.0]),
    ])?;
    let dome = rz(5.0 * FRAC_1_SQRT_2, 5.0 * FRAC_1_SQRT_2);
    shell(&b, &[dome], 2.0, Join::Extend)
}
