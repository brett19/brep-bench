use crate::kit::*;
use crate::params::{count, param};

pub fn build() -> R<Brep> {
    let (radius, t) = (param("radius", 20.0), param("thickness", 5.0));
    let (n, circle, hole) = (count("count", 6), param("circle", 12.0), param("hole", 2.0));
    let mut disk = zcyl(0.0, 0.0, radius, -t, 0.0)?;
    for k in 0..n {
        let a = TAU * k as f64 / n as f64;
        disk = cut(&disk, &zcyl(circle * a.cos(), circle * a.sin(), hole, -t - 1.0, 1.0)?)?;
    }
    Ok(disk)
}
