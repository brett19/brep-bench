use crate::kit::*;
use crate::kit_fillet::*;

/// The side is the case's rational quadratic NURBS. scx's NURBS face takes no boundary that
/// meets itself (the whole of a closed surface), so the side is two faces of that one surface,
/// u from 0 to 1/2 and from 1/2 to 1; with the two flat end discs they are stitched into a
/// solid, and the top rim rounded.
pub fn build() -> R<Brep> {
    let c = [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [-1.0, 1.0], [-1.0, 0.0], [-1.0, -1.0], [0.0, -1.0], [1.0, -1.0], [1.0, 0.0]];
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for (i, ci) in c.iter().enumerate() {
        for z in [0.0, 10.0] {
            points.push([5.0 * ci[0], 5.0 * ci[1], z]);
            weights.push(if i % 2 == 1 { h } else { 1.0 });
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0];
    let side = nurbs_surface((2, knots), (1, vec![0.0, 0.0, 1.0, 1.0]), 9, points, Some(weights))?;
    let a = nurbs_face(&side, [0.0, 0.5], [0.0, 1.0])?;
    let b = nurbs_face(&side, [0.5, 1.0], [0.0, 1.0])?;
    // each end disc bounded by two half circles, ending where the side's two faces meet
    let disc = || vec![arc([0.0, 0.0], [5.0, 0.0], [-5.0, 0.0], true), arc([0.0, 0.0], [-5.0, 0.0], [5.0, 0.0], true)];
    let bottom = flat(disc(), &at([0.0; 3]))?;
    let top = flat(disc(), &at([0.0, 0.0, 10.0]))?;
    let body = stitch(&[&a, &b, &bottom, &top])?;
    fillet(&body, on_circle(&body, [0.0, 0.0, 10.0], 5.0), 1.0)
}
