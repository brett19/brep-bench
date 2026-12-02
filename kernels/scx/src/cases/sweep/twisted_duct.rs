use crate::kit::*;
use crate::kit_sweep::*;

/// The loft from the square ABCD at y = 0 to the diamond A'B'C'D' at y = 40. Each section is
/// drawn in the frame at its y whose x is +x and y is -z, so (x, z) is drawn at (x, -z).
pub fn build() -> R<Brep> {
    let at = |y: f64, pts: [[f64; 2]; 4]| -> R<Section> {
        let p: Vec<[f64; 2]> = pts.iter().map(|q| [q[0], -q[1]]).collect();
        Ok(section(frame([0.0, y, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?, polygon(&p)))
    };
    let square = at(0.0, [[10.0, -10.0], [-10.0, -10.0], [-10.0, 10.0], [10.0, 10.0]])?;
    let diamond = at(40.0, [[0.0, -12.0], [-12.0, 0.0], [0.0, 12.0], [12.0, 0.0]])?;
    loft(&[square, diamond])
}
