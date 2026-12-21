use crate::kit::*;
use crate::kit_shell::*;

/// The block, its upright edges rounded to 6; shelled inward to 2, open at its top; a post of
/// radius 4 on each corner round's axis from the floor to z = 20; and a blind hole of radius 1.5
/// down each post to z = 10.
pub fn build() -> R<Brep> {
    let block = boxed([-40.0, -25.0, 0.0], [40.0, 25.0, 25.0])?;
    let upright = edges_mid(&block, |m| near(m[0].abs(), 40.0) && near(m[1].abs(), 25.0));
    let rounded = fillet(&block, upright, 6.0)?;
    let tub = shell(&rounded, &[[0.0, 0.0, 25.0]], -2.0, Join::Extend)?;
    let axes = [[34.0, 19.0], [-34.0, 19.0], [-34.0, -19.0], [34.0, -19.0]];
    let posts: Vec<Brep> = axes.iter().map(|a| zcyl(a[0], a[1], 4.0, 2.0, 20.0)).collect::<R<_>>()?;
    let body = boolean_all(&tub, &posts, BooleanOp::Union)?;
    let holes: Vec<Brep> = axes.iter().map(|a| zcyl(a[0], a[1], 1.5, 10.0, 21.0)).collect::<R<_>>()?;
    boolean_all(&body, &holes, BooleanOp::Subtract)
}
