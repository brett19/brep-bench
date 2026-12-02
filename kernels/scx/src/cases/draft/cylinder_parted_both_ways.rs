use crate::kit::*;
use crate::kit_shell::*;

/// The cylinder's side split at the parting line z = 10 by `split_faces`, then each half drafted
/// away from it.
pub fn build() -> R<Brep> {
    let b = zcyl(0.0, 0.0, 10.0, 0.0, 20.0)?;
    let side = face_at(&b, rz(10.0, 5.0))?;
    let parting = scx_surface::Surface::Plane(scx_surface::Plane::new(at([0.0, 0.0, 10.0])));
    let tool = scx_boolean::Tool::Surface(&parting);
    let b = with_cx(|cx| scx_boolean::split_faces(&b, &[side], &[tool], cx))?.body;
    let b = draft(&b, &[rz(10.0, 15.0)], 10.0, 3.0, false)?;
    draft(&b, &[rz(10.0, 5.0)], 10.0, 3.0, true)
}
