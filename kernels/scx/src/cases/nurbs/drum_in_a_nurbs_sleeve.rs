use crate::kit::*;
use crate::kit_sweep::*;
use std::f64::consts::FRAC_1_SQRT_2;

/// The sleeve is the cylinder of radius 7 (z from 2 to 8) less a slug sewn from its faces: the
/// NURBS bore (as two sheets, each half of its domain round the axis, since scx's NURBS sheet
/// takes no boundary that meets itself at a seam) and the two flat discs at its rims, each
/// bounded by two half circles that meet where the bore's sheets do. The drum is united with it.
pub fn build() -> R<Brep> {
    let c: [[f64; 2]; 9] = [
        [0.0, 5.0], [-5.0, 5.0], [-5.0, 0.0], [-5.0, -5.0], [0.0, -5.0], [5.0, -5.0], [5.0, 0.0], [5.0, 5.0], [0.0, 5.0],
    ];
    let wt = |i: usize| if i % 2 == 1 { FRAC_1_SQRT_2 } else { 1.0 };
    let net: Vec<Vec<[f64; 3]>> = c.iter().map(|p| vec![[p[0], p[1], 2.0], [p[0], p[1], 8.0]]).collect();
    let w: Vec<Vec<f64>> = (0..9).map(|i| vec![wt(i), wt(i)]).collect();
    let ku = knots(2, &[0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0])?;
    let bore = surface(ku, bezier_knots(1)?, &net, Some(&w))?;
    let half = |u0: f64, u1: f64| -> R<Brep> {
        let b = scx_num::extent2d::Extent2d::from_bounds(u0, 0.0, u1, 1.0).ok_or_else(|| Refusal("box".into()))?;
        Ok(with_cx(|cx| scx_make::nurbs_sheet(bore.clone(), Some(&scx_make::Bound::Box(b)), cx))?.body)
    };
    let disc = |z: f64| {
        let (top, bottom) = (p2(0.0, 5.0), p2(0.0, -5.0));
        let fwd = scx_planar::Sense::Forward;
        flat(&at([0.0, 0.0, z]), vec![Segment::arc(p2(0.0, 0.0), top, bottom, fwd), Segment::arc(p2(0.0, 0.0), bottom, top, fwd)])
    };
    let slug = stitched(&[half(0.0, 0.5)?, half(0.5, 1.0)?, disc(2.0)?, disc(8.0)?])?;
    let sleeve = cut(&zcyl(0.0, 0.0, 7.0, 2.0, 8.0)?, &slug)?;
    union(&zcyl(0.0, 0.0, 5.0, 0.0, 10.0)?, &sleeve)
}
