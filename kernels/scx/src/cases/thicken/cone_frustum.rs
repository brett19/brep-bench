use crate::kit::*;
use crate::kit_offset::*;

/// The cone face (radius 6 at z = 0, narrowing 3 in 4) over v 0..4, thickened along its
/// natural normal, away from the axis.
pub fn build() -> R<Brep> {
    let c = scx_surface::Cone::new(at([0.0; 3]), mm(6.0), -(0.75_f64).atan(), scx_num::frame::Sense::Forward)?;
    let sheet = face_sheet(scx_surface::Surface::Cone(c), 0.0, 0.0, 1.0, 4.0)?;
    thick(&sheet, Thicken::Out(mm(1.0)), Join::Extend)
}
