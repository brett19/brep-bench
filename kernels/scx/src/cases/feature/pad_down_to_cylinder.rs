use crate::kit::*;

/// The square at z = 15 extruded down to the cylinder (scx's extrude to next), then joined.
pub fn build() -> R<Brep> {
    let rod = cyl([-20.0, 0.0, 0.0], [1.0, 0.0, 0.0], 10.0, 40.0)?;
    let square = rect(-3.0, -3.0, 3.0, 3.0)?;
    let up_to = scx_prismatic::UpTo { profile: &square, plane: frame([0.0, 0.0, 15.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0])?, reach: 20.0 };
    let pad = with_cx(|cx| scx_prismatic::extrude_to_next(&up_to, &[&rod], cx))?;
    union(&rod, pad.kept.body.body())
}
