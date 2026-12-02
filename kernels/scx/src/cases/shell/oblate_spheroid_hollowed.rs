use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let (a, c) = (6.0, 3.0);
    let b = turned(vec![
        quarter([0.0, 0.0], a, c, [0.0, -c], [a, 0.0]),
        quarter([0.0, 0.0], a, c, [a, 0.0], [0.0, c]),
        line([0.0, c], [0.0, -c]),
    ])?;
    shell(&b, &[], -1.0, Join::Extend)
}
