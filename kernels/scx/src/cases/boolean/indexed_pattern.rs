use crate::kit::*;

pub fn build() -> R<Brep> {
    let mut disk = zcyl(0.0, 0.0, 20.0, -5.0, 0.0)?;
    for k in 0..6 {
        let a = (60.0 * f64::from(k)).to_radians();
        disk = cut(&disk, &zcyl(12.0 * a.cos(), 12.0 * a.sin(), 2.0, -6.0, 1.0)?)?;
    }
    Ok(disk)
}
