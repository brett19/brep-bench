use crate::kit::*;
use crate::kit_fillet::at_height;
use crate::kit_shell::*;

/// The L-shaped block 20 tall, its six upright corners rounded to 5, the rim of its floor rounded
/// to 4, shelled 2 inward open at its top.
pub fn build() -> R<Brep> {
    let corners = [[0.0, 0.0], [60.0, 0.0], [60.0, 20.0], [20.0, 20.0], [20.0, 40.0], [0.0, 40.0]];
    let block = prism_of(rounded(&corners.map(|c| (c, 5.0))), 0.0, 20.0)?;
    let floor = at_height(&block, 0.0);
    let tray = fillet(&block, floor, 4.0)?;
    shell(&tray, &[[10.0, 10.0, 20.0]], -2.0, Join::Extend)
}
