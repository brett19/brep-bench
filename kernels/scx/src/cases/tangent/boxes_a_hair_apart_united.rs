use crate::kit::*;

pub fn build() -> R<Brep> {
    let a = boxed([0.0; 3], [10.0, 6.0, 4.0])?;
    union(&a, &boxed([-1e-7, 2e-7, -1e-5], [10.0 + 1e-6, 6.0 - 1e-8, 4.0 + 5e-8])?)
}
