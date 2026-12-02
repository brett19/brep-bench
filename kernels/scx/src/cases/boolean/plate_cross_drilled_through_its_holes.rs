use crate::kit::*;

pub fn build() -> R<Brep> {
    let plate = boxed([0.0; 3], [14.0, 8.0, 4.0])?;
    let plate = cut(&plate, &zcyl(3.5, 4.0, 1.25, -1.0, 5.0)?)?;
    let plate = cut(&plate, &zcyl(10.5, 4.0, 1.25, -1.0, 5.0)?)?;
    cut(&plate, &cyl([-1.0, 4.5, 2.0], [1.0, 0.0, 0.0], 1.4, 16.0)?)
}
