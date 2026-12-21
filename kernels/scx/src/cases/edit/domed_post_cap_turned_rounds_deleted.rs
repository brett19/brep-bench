use crate::kit::*;
use crate::kit_edit::*;

/// The dome's ball is made in a frame turned 1.5 rad about z; every torus face (the round) is deleted.
pub fn build() -> R<Brep> {
    let turn = frame([0.0, 0.0, 3.0], [0.0, 0.0, 1.0], [1.5f64.cos(), 1.5f64.sin(), 0.0])?;
    let dome = with_cx(|cx| scx_make::sphere(&turn, mm(5.0), cx))?.body;
    let cap = common(&dome, &boxed([-6.0, -6.0, 6.0], [6.0, 6.0, 9.0])?)?;
    let post = union(&cap, &zcyl(0.0, 0.0, 4.0, 0.0, 6.0)?)?;
    let post = fillet(&post, rim(&post, 6.0, 4.0), 1.0)?;
    delete_tori(&post)
}
