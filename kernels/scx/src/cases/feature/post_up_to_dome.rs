use crate::kit::*;
use crate::kit_misc::*;

/// The dome: the plate and half ball of radius 20 turned from their section, less the half
/// ball of radius 18 inside them, a closed cavity. The post is extruded from the cavity's floor
/// up to the dome (scx's extrude to next), then joined.
pub fn build() -> R<Brep> {
    let outer = revolve_z(&solid_region(vec![
        ln([0.0, -2.0], [20.0, -2.0]),
        ln([20.0, -2.0], [20.0, 0.0]),
        arc([0.0, 0.0], [20.0, 0.0], [0.0, 20.0], true),
        ln([0.0, 20.0], [0.0, -2.0]),
    ])?, 360.0)?;
    let cavity = revolve_z(&solid_region(vec![
        ln([0.0, 0.0], [18.0, 0.0]),
        arc([0.0, 0.0], [18.0, 0.0], [0.0, 18.0], true),
        ln([0.0, 18.0], [0.0, 0.0]),
    ])?, 360.0)?;
    let dome = cut(&outer, &cavity)?;
    let disk = region(circle(0.0, 0.0, 3.0), vec![])?;
    let up_to = scx_prismatic::UpTo { profile: &disk, plane: at([0.0; 3]), reach: 25.0 };
    let post = with_cx(|cx| scx_prismatic::extrude_to_next(&up_to, &[&dome], cx))?;
    union(&dome, post.kept.body.body())
}
