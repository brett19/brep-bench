use crate::kit::*;
use crate::kit_shell::*;

pub fn build() -> R<Brep> {
    let block = boxed([0.0; 3], [40.0, 30.0, 15.0])?;
    let pocket = prism_of(
        rounded(&[([8.0, 8.0], 4.0), ([32.0, 8.0], 4.0), ([32.0, 22.0], 4.0), ([8.0, 22.0], 4.0)]),
        5.0,
        16.0,
    )?;
    let b = cut(&block, &pocket)?;
    let k = 4.0 * FRAC_1_SQRT_2;
    let mut at = vec![[8.0, 15.0, 10.0], [32.0, 15.0, 10.0], [20.0, 8.0, 10.0], [20.0, 22.0, 10.0]];
    for (x, y, sx, sy) in [(12.0, 12.0, -1.0, -1.0), (28.0, 12.0, 1.0, -1.0), (28.0, 18.0, 1.0, 1.0), (12.0, 18.0, -1.0, 1.0)] {
        at.push([x + sx * k, y + sy * k, 10.0]);
    }
    draft(&b, &at, 5.0, 5.0, false)
}
