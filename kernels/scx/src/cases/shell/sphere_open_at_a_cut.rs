use crate::kit::*;
use crate::kit_shell::*;
use crate::params::param;

pub fn build() -> R<Brep> {
    let (r, height, t) = (param("radius", 5.0), param("height", 8.0), param("thickness", 1.0));
    let z0 = height - r;
    let x = (r * r - z0 * z0).sqrt();
    let b = turned(vec![
        arc([0.0, 0.0], [0.0, -r], [x, z0], true),
        line([x, z0], [0.0, z0]),
        line([0.0, z0], [0.0, -r]),
    ])?;
    shell(&b, &[rz(x / 2.0, z0)], -t, Join::Extend)
}
