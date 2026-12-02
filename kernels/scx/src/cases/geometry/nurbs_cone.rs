use crate::kit::*;
use crate::kit_misc::*;

/// scx makes no face on a closed NURBS surface over its whole domain (its boundary meets
/// itself), so the given 9 x 2 net (the base circle to nine copies of the apex) is carried on
/// one NURBS surface whose v first runs in from the base's center to the circle (the disk) and
/// then up the given net to the apex: a pole at each end, closed by nurbs_solid, the side and the
/// base one face creased at the rim.
pub fn build() -> R<Brep> {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let c = [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [-1.0, 1.0], [-1.0, 0.0], [-1.0, -1.0], [0.0, -1.0], [1.0, -1.0], [1.0, 0.0]];
    let (mut pts, mut w) = (Vec::new(), Vec::new());
    for i in 0..9 {
        let wi = if i % 2 == 1 { h } else { 1.0 };
        pts.extend([[0.0, 0.0, 0.0], [5.0 * c[i][0], 5.0 * c[i][1], 0.0], [0.0, 0.0, 10.0]]);
        w.extend([wi; 3]);
    }
    let ku = vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0];
    nurbs_solid(nurbs_surface([2, 1], ku, vec![0.0, 0.0, 1.0, 2.0, 2.0], 9, pts, Some(w))?)
}
