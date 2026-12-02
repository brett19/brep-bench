//! The disk of radius 20 about (0, 0, 18) in the plane x = 0 turned a quarter turn about the y
//! axis (+z towards +x), united with a leg of length 40 back from each end of the turn.
//! (Turning only the disk's part z >= 0, which the leg along -x covers the rest of, gets past
//! the revolve but the spindle-torus wall it makes is NURBS, which scx's Boolean refuses.)
use crate::kit::*;

pub fn build() -> R<Brep> {
    // sketch x along world z, sketch y along world y: the frame's y axis is the bend axis
    let section = frame([0.0; 3], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0])?;
    let disk = region(circle(18.0, 0.0, 20.0), vec![])?;
    let turn = revolve(&disk, &section, Some((0.0, FRAC_PI_2)))?;
    let leg_x = cyl([-40.0, 0.0, 18.0], [1.0, 0.0, 0.0], 20.0, 40.0)?;
    let leg_z = zcyl(18.0, 0.0, 20.0, -40.0, 0.0)?;
    union(&union(&turn, &leg_x)?, &leg_z)
}
