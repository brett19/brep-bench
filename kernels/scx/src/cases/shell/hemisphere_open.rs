use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = turned(vec![
        arc([0.0, 0.0], [0.0, -5.0], [5.0, 0.0], true),
        line([5.0, 0.0], [0.0, 0.0]),
        line([0.0, 0.0], [0.0, -5.0]),
    ])?;
    shell(&b, &[rz(2.0, 0.0)], -1.0, Join::Extend)
}
