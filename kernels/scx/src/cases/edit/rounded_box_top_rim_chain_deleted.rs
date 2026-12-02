use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let r2 = std::f64::consts::FRAC_1_SQRT_2;
    let block = boxed([0.0; 3], [20.0, 12.0, 8.0])?;
    let corners = [[0.0, 0.0, 4.0], [20.0, 0.0, 4.0], [20.0, 12.0, 4.0], [0.0, 12.0, 4.0]];
    let block = fillet(&block, edges_at(&block, &corners), 3.0)?;
    let top = edges_where(&block, |a, b| near(a[2], 8.0) && near(b[2], 8.0));
    let block = fillet(&block, top, 1.0)?;
    let mut at = vec![
        [10.0, 1.0 - r2, 7.0 + r2],
        [10.0, 11.0 + r2, 7.0 + r2],
        [1.0 - r2, 6.0, 7.0 + r2],
        [19.0 + r2, 6.0, 7.0 + r2],
    ];
    let out = (2.0 + r2) * r2;
    for (x, y, sx, sy) in [(3.0, 3.0, -1.0, -1.0), (17.0, 3.0, 1.0, -1.0), (17.0, 9.0, 1.0, 1.0), (3.0, 9.0, -1.0, 1.0)] {
        at.push([x + sx * out, y + sy * out, 7.0 + r2]);
    }
    delete_at(&block, &at)
}
