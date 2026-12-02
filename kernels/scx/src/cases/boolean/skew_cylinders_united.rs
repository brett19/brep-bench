use crate::kit::*;

pub fn build() -> R<Brep> {
    let d = [6.0, 3.0, -1.0];
    let n = (36.0f64 + 9.0 + 1.0).sqrt();
    let first = zcyl(0.0, 0.0, 7.5, -15.0, 15.0)?;
    union(&first, &cyl([-10.0, -8.0, 5.0], d.map(|c| c / n), 7.5, 30.0)?)
}
