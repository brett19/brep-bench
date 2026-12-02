use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let s5 = 5.0_f64.sqrt();
    let tangent = [2.0 / s5, 12.0 - 4.0 / s5];
    let top = [0.0, 13.0 - s5];
    let b = turned(vec![
        line([0.0, 0.0], [6.0, 0.0]),
        line([6.0, 0.0], tangent),
        arc([0.0, 12.0 - s5], tangent, top, true),
        line(top, [0.0, 0.0]),
    ])?;
    shell(&b, &[rz(3.0, 0.0)], -1.5, Join::Extend)
}
