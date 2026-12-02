use crate::kit::*;
use crate::kit_sweep::*;

/// The molding swept round the closed rectangle, starting mid-side at (0, -20, 0); scx's plain
/// sweep mitres the corners. The section is drawn with the frame's x up (z) and its y outward
/// (-y there), so a point (s, z) of the case is (z, s) here.
pub fn build() -> R<Brep> {
    let plane = frame([0.0, -20.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0])?;
    let sz: [[f64; 2]; 6] = [[0.0, 2.0], [3.0, 2.0], [3.0, 0.0], [8.0, 0.0], [8.0, 6.0], [0.0, 6.0]];
    let section: Vec<[f64; 2]> = sz.iter().map(|p| [p[1], p[0]]).collect();
    let pts = [
        [0.0, -20.0, 0.0],
        [30.0, -20.0, 0.0],
        [30.0, 20.0, 0.0],
        [-30.0, 20.0, 0.0],
        [-30.0, -20.0, 0.0],
        [0.0, -20.0, 0.0],
    ];
    let runs: Vec<Piece> = (0..5).map(|i| line(pts[i], pts[i + 1])).collect();
    sweep(&region(polygon(&section), vec![])?, &plane, &runs)
}
