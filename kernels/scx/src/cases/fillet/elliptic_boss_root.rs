use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = union(&boxed([-20.0, -15.0, 0.0], [20.0, 15.0, 4.0])?, &prism(ellipse(0.0, 0.0, 10.0, 6.0), 4.0, 6.0)?)?;
    let root = edges_all(&b, |p| near(p[2], 4.0) && p[0].abs() <= 10.01 && p[1].abs() <= 6.01);
    fillet(&b, root, 2.0)
}
