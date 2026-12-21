use crate::kit::*;

/// Milled from the block by 27 channels down to z = 4, each its own cut: those along y, then
/// those along x.
pub fn build() -> R<Brep> {
    let mut body = boxed([0.0; 3], [60.0, 40.0, 14.0])?;
    let mut along_y = vec![(-1.0, 1.0)];
    along_y.extend((0..14).map(|i| (4.0 * f64::from(i) + 3.0, 4.0 * f64::from(i) + 5.0)));
    along_y.push((59.0, 61.0));
    for (x0, x1) in along_y {
        body = cut(&body, &boxed([x0, -1.0, 4.0], [x1, 41.0, 15.0])?)?;
    }
    let mut along_x = vec![(-1.0, 1.0)];
    along_x.extend((0..9).map(|j| (4.0 * f64::from(j) + 3.0, 4.0 * f64::from(j) + 5.0)));
    along_x.push((39.0, 41.0));
    for (y0, y1) in along_x {
        body = cut(&body, &boxed([-1.0, y0, 4.0], [61.0, y1, 15.0])?)?;
    }
    Ok(body)
}
