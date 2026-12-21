use crate::kit::*;
use crate::kit_edit::*;

/// The cone is made in a frame turned 1 rad about z; every torus face (the round) is deleted.
pub fn build() -> R<Brep> {
    let turn = frame([0.0, 0.0, 6.0], [0.0, 0.0, 1.0], [1.0f64.cos(), 1.0f64.sin(), 0.0])?;
    let tip = with_cx(|cx| scx_make::cone(&turn, [mm(5.0), mm(2.0)], mm(4.0), cx))?.body;
    let body = union(&tip, &zcyl(0.0, 0.0, 5.0, 0.0, 6.0)?)?;
    let body = fillet(&body, rim(&body, 6.0, 5.0), 1.0)?;
    delete_tori(&body)
}
