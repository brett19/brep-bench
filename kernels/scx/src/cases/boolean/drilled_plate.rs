use crate::kit::*;

pub fn build() -> R<Brep> {
    let mut plate = boxed([0.0; 3], [100.0, 20.0, 10.0])?;
    for i in 1..=9 {
        plate = cut(&plate, &zcyl(10.0 * f64::from(i), 10.0, 2.0, -1.0, 11.0)?)?;
    }
    Ok(plate)
}
