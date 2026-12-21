use crate::kit::*;
use crate::kit_fillet::*;

/// The bar on the rectangle from (-a, -b) to (a, b), 40 high, its walls leaning in 2 degrees,
/// every edge rounded to 8.
fn bar(a: f64, b: f64) -> R<Brep> {
    let d = 40.0 * 2f64.to_radians().tan();
    let (ta, tb) = (a - d, b - d);
    let corners = [
        [-a, -b, 0.0], [a, -b, 0.0], [a, b, 0.0], [-a, b, 0.0],
        [-ta, -tb, 40.0], [ta, -tb, 40.0], [ta, tb, 40.0], [-ta, tb, 40.0],
    ];
    let rings = vec![vec![3, 2, 1, 0], vec![4, 5, 6, 7], vec![0, 1, 5, 4], vec![1, 2, 6, 5], vec![2, 3, 7, 6], vec![3, 0, 4, 7]];
    let p = polyhedron(&corners, &rings)?;
    fillet(&p, all_edges(&p), 8.0)
}

/// The two rounded bars crossed and united; the four creases where they meet, in the planes
/// x = y and x = -y, rounded 8 along their whole run.
pub fn build() -> R<Brep> {
    let cross = union(&bar(60.0, 20.0)?, &bar(20.0, 60.0)?)?;
    let creases = edges_all(&cross, |p| (p[0].abs() - p[1].abs()).abs() < 1e-4 && p[0].abs() > 1.0);
    fillet(&cross, creases, 8.0)
}
