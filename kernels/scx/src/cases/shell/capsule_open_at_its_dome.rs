use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let b = turned(vec![
        line([0.0, 0.0], [5.0, 0.0]),
        line([5.0, 0.0], [5.0, 10.0]),
        arc([0.0, 10.0], [5.0, 10.0], [0.0, 15.0], true),
        line([0.0, 15.0], [0.0, 0.0]),
    ])?;
    shell(&b, &[rz(3.0, 14.0)], -1.0, Join::Extend)
}
