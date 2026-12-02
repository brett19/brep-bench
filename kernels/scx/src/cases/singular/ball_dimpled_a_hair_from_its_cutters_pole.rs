use crate::kit::*;

/// Both balls with their poles on the verticals through their centers.
pub fn build() -> R<Brep> {
    let (z, a) = (5.501f64, 120f64.to_radians());
    let rho = (10.4f64 * 10.4 - z * z).sqrt();
    cut(&ball([0.0; 3], 10.0)?, &ball([rho * a.cos(), rho * a.sin(), z], 0.8)?)
}
