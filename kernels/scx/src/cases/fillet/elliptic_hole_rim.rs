use crate::kit::*;
use crate::kit_fillet::*;

pub fn build() -> R<Brep> {
    let b = cut(&boxed([-15.0, -10.0, 0.0], [15.0, 10.0, 4.0])?, &prism(ellipse(0.0, 0.0, 6.0, 3.0), -1.0, 6.0)?)?;
    let rim = edges_all(&b, |p| near(p[2], 4.0) && p[0].abs() <= 6.01 && p[1].abs() <= 3.01);
    fillet(&b, rim, 1.0)
}
