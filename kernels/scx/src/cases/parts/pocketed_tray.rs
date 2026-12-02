use crate::kit::*;

/// The block less the pocket, then four tubes (each a cylinder less its blind hole) joined.
pub fn build() -> R<Brep> {
    let tray = cut(&boxed([-36.0, 0.0, -24.0], [36.0, 16.0, 24.0])?, &boxed([-33.0, 0.0, -21.0], [33.0, 13.0, 21.0])?)?;
    let mut tubes = Vec::new();
    for (x, z) in [(26.0, 14.0), (-26.0, 14.0), (-26.0, -14.0), (26.0, -14.0)] {
        let post = cyl([x, 5.0, z], [0.0, 1.0, 0.0], 5.0, 8.0)?;
        tubes.push(cut(&post, &cyl([x, 4.0, z], [0.0, 1.0, 0.0], 2.0, 9.0)?)?);
    }
    boolean_all(&tray, &tubes, BooleanOp::Union)
}
