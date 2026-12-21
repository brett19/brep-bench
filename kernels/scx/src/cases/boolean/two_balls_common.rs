use crate::kit::*;
use crate::params::param;

pub fn build() -> R<Brep> {
    let (r, other) = (param("radius", 5.511), param("other", 3.317));
    let c = [param("x", 4.231), param("y", 3.467), param("z", 2.653)];
    common(&ball([0.0; 3], r)?, &ball(c, other)?)
}
