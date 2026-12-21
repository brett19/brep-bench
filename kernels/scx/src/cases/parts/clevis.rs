use crate::kit::*;
use crate::kit_misc::*;

/// An ear, 6 thick from `x0`: in (y, z), the rectangle from y = -12 to 12 and z = 8 to 30
/// capped by the half disk of radius 12 about (0, 30).
fn ear(x0: f64) -> R<Brep> {
    let outline = vec![
        ln([-12.0, 8.0], [12.0, 8.0]),
        ln([12.0, 8.0], [12.0, 30.0]),
        arc([0.0, 30.0], [12.0, 30.0], [-12.0, 30.0], true),
        ln([-12.0, 30.0], [-12.0, 8.0]),
    ];
    extrude(&region(outline, vec![])?, &frame([x0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?, 0.0, 6.0)
}

/// The base and both ears united, then the pin's hole through both ears.
pub fn build() -> R<Brep> {
    let base = boxed([-20.0, -12.0, 0.0], [20.0, 12.0, 8.0])?;
    let body = boolean_all(&base, &[ear(-12.0)?, ear(6.0)?], BooleanOp::Union)?;
    cut(&body, &cyl([-13.0, 0.0, 30.0], [1.0, 0.0, 0.0], 5.0, 26.0)?)
}
