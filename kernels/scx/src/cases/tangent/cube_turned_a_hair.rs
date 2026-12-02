use crate::kit::*;

pub fn build() -> R<Brep> {
    let (s, c) = 0.001f64.to_radians().sin_cos();
    // the cube turned about z: its corner (-5, -5) turned, its x axis turned
    let turned = frame([-5.0 * c + 5.0 * s, -5.0 * s - 5.0 * c, 0.0], [0.0, 0.0, 1.0], [c, s, 0.0])?;
    union(&boxed([-5.0, -5.0, 0.0], [5.0, 5.0, 10.0])?, &block_in(&turned, [10.0; 3])?)
}
