use crate::kit::*;

/// The L section in xz extruded along y; its inside edge chamfered 7 on both faces, adding
/// material.
pub fn build() -> R<Brep> {
    // the frame's x is the world's x and its z the world's y, so its y is the world's -z
    let f = frame([0.0; 3], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    let l = [[0.0, 0.0], [10.0, 0.0], [10.0, 3.0], [3.0, 3.0], [3.0, 10.0], [0.0, 10.0]];
    let pts: Vec<[f64; 2]> = l.iter().map(|p| [p[0], -p[1]]).collect();
    let body = extrude(&region(polygon(&pts), vec![])?, &f, 0.0, 10.0)?;
    let inside = edges_mid(&body, |m| near(m[0], 3.0) && near(m[2], 3.0));
    chamfer(&body, inside, 7.0)
}
