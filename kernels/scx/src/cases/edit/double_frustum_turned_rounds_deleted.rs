use crate::kit::*;
use crate::kit_edit::*;

/// The upper frustum is made in a frame turned 2 rad about z; every torus face (the round) is deleted.
pub fn build() -> R<Brep> {
    let turn = frame([0.0, 0.0, 4.0], [0.0, 0.0, 1.0], [2.0f64.cos(), 2.0f64.sin(), 0.0])?;
    let upper = with_cx(|cx| scx_make::cone(&turn, [mm(5.0), mm(2.0)], mm(4.0), cx))?.body;
    let body = union(&upper, &cone([0.0; 3], [0.0, 0.0, 1.0], 3.0, 5.0, 4.0)?)?;
    let body = fillet(&body, rim(&body, 4.0, 5.0), 1.0)?;
    delete_tori(&body)
}
