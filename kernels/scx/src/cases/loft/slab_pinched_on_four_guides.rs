use crate::kit::*;
use crate::kit_sweep::*;

/// The rectangles at the foot and the top, the loft held to the four Bézier guides (scx's loft on
/// rails).
pub fn build() -> R<Brep> {
    on_guides([[12.0, 3.2, 0.0], [18.0, -2.8, 8.0], [15.0, 0.2, 19.0], [3.0, 12.2, 24.0]])
}

/// The loft through the rectangles at the ends of the guide `g` and its mirror images in the xz
/// plane, the yz plane and both, held to those four guides.
pub fn on_guides(g: [[f64; 3]; 4]) -> R<Brep> {
    let signs = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
    let mut rails = Vec::new();
    for (sx, sy) in signs {
        let pts: Vec<[f64; 3]> = g.iter().map(|p| [sx * p[0], sy * p[1], p[2]]).collect();
        rails.push(curve(bezier_knots(3)?, pts, None)?);
    }
    let rectangle = |p: [f64; 3]| -> Vec<Segment> {
        let c: Vec<[f64; 2]> = signs.iter().map(|(sx, sy)| [sx * p[0], sy * p[1]]).collect();
        polygon(&c)
    };
    let sections = [section(at([0.0, 0.0, g[0][2]]), rectangle(g[0])), section(at([0.0, 0.0, g[3][2]]), rectangle(g[3]))];
    let made = scx_make::loft::loft_rails(
        &sections,
        &Loft::new(),
        &rails,
        RailFit::Scale,
        tol(1e-5)?,
        &doc(),
        &mut Budget::unlimited(),
        &Stop::new(),
    )?;
    Ok(made.body)
}
