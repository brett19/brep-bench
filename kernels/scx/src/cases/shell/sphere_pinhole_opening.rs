use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let z0: f64 = 3.9999;
    let x = (25.0 - z0 * z0).sqrt();
    let b = turned(vec![
        arc([0.0, 0.0], [0.0, -5.0], [x, z0], true),
        line([x, z0], [0.0, z0]),
        line([0.0, z0], [0.0, -5.0]),
    ])?;
    shell(&b, &[rz(x / 2.0, z0)], -1.0, Join::Extend)
}
