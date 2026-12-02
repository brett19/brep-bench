use crate::kit::*;

pub fn build() -> R<Brep> {
    let main = cyl([-15.0, 0.0, 0.0], [1.0, 0.0, 0.0], 5.0, 30.0)?;
    common(&main, &cyl([0.0, -15.0, 2.0], [0.0, 1.0, 0.0], 3.0, 30.0)?)
}
