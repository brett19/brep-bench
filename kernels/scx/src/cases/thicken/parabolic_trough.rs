use crate::kit::*;
use crate::kit_offset::*;

/// The case's own B-spline (degree 2 by 1, control points (-4, y, 2), (0, y, -2), (4, y, 2)
/// at y = 0 and 10), thickened 1 toward its concave side.
pub fn build() -> R<Brep> {
    use scx_nurbs::KnotVector;
    use scx_nurbs_surface::{Net, NurbsSurface};
    let net = Net::new(3, 2, vec![
        [-4.0, 0.0, 2.0], [-4.0, 10.0, 2.0],
        [0.0, 0.0, -2.0], [0.0, 10.0, -2.0],
        [4.0, 0.0, 2.0], [4.0, 10.0, 2.0],
    ])?;
    let ku = KnotVector::new(2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0])?;
    let kv = KnotVector::new(1, vec![0.0, 0.0, 1.0, 1.0])?;
    let sheet = made(|cx| Ok(scx_make::nurbs_sheet(NurbsSurface::new(ku, kv, net, None)?, None, cx)?))?.body;
    thick(&sheet, toward([0.0, 5.0, 0.5], 1.0), Join::Extend)
}
