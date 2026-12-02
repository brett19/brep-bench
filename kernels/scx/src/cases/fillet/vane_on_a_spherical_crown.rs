use crate::kit::*;
use crate::kit_fillet::*;

/// The disc turned about z from its (radius, height) section: the rim up to 3, then the arc of
/// the sphere of radius 800 centred on the axis below in to the axis. The obround vane from
/// z = 1 to 31 joined to it, and the loop where the vane meets the crown rounded 2.
pub fn build() -> R<Brep> {
    let zc = 3.0 - 100.0 * 63.0_f64.sqrt();
    let section = vec![
        ln([0.0, 0.0], [100.0, 0.0]),
        ln([100.0, 0.0], [100.0, 3.0]),
        arc([0.0, zc], [100.0, 3.0], [0.0, zc + 800.0], true),
        ln([0.0, zc + 800.0], [0.0, 0.0]),
    ];
    let disc = revolve_z(&region(section, vec![])?, 360.0)?;
    let obround = vec![
        ln([22.0, -2.0], [88.0, -2.0]),
        arc([88.0, 0.0], [88.0, -2.0], [88.0, 2.0], true),
        ln([88.0, 2.0], [22.0, 2.0]),
        arc([22.0, 0.0], [22.0, 2.0], [22.0, -2.0], true),
    ];
    let body = union(&disc, &prism(obround, 1.0, 30.0)?)?;
    // the foot: the edges on the vane's side (2 from the segment) below its top
    let off = |p: [f64; 3]| {
        let x = p[0].clamp(22.0, 88.0);
        (p[0] - x).hypot(p[1])
    };
    let foot = edges_all(&body, |p| (off(p) - 2.0).abs() < 1e-6 && p[2] > 3.0 && p[2] < 30.0);
    fillet(&body, foot, 2.0)
}
