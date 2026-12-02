use crate::kit::*;

pub fn build() -> R<Brep> {
    let (s, c) = 1.2f64.to_radians().sin_cos();
    let turned = block_in(&frame([0.0; 3], [0.0, 0.0, 1.0], [c, s, 0.0])?, [0.001; 3])?;
    common(&boxed([0.0; 3], [0.001; 3])?, &turned)
}
