use crate::kit::*;
use crate::kit_fillet::*;

/// The block from (-40, -40, 0) to (40, 40, 16) less the pocket on the square from (-25, -25)
/// to (25, 25), its corners rounded to 4, from z = 6 up. Its floor's rim rounded: 4 round each
/// corner, and along each side a radius running linearly from 4 at its ends to 6 at its middle
/// (a degree-one B-spline law with its corner at the middle).
pub fn build() -> R<Brep> {
    let r = rounded(&[([-25.0, -25.0], 4.0), ([25.0, -25.0], 4.0), ([25.0, 25.0], 4.0), ([-25.0, 25.0], 4.0)]);
    let b = cut(&boxed([-40.0, -40.0, 0.0], [40.0, 40.0, 16.0])?, &prism(r, 6.0, 11.0)?)?;
    let mut asks = Vec::new();
    // each side's edge, by its middle and one end
    for (mid, end) in [
        ([0.0, -25.0, 6.0], [-21.0, -25.0, 6.0]),
        ([25.0, 0.0, 6.0], [25.0, -21.0, 6.0]),
        ([0.0, 25.0, 6.0], [21.0, 25.0, 6.0]),
        ([-25.0, 0.0, 6.0], [-25.0, 21.0, 6.0]),
    ] {
        let edge = edges_at(&b, &[mid])?;
        let from = vertex_at(&b, end)?;
        let law = EdgeLaw::bspline(Measure::Radius, LawRound::CrossSection, 1, &[0.0, 0.0, 0.5, 1.0, 1.0], &[mm(4.0), mm(6.0), mm(4.0)], from)?;
        asks.push(BlendAsk { edges: edge, size: Size::Law(std::sync::Arc::new(law)), section: Section::Circle });
    }
    // the corners' quarter circles, at 45 degrees round each
    let k = 4.0 * std::f64::consts::FRAC_1_SQRT_2;
    let corners = edges_at(&b, &[[21.0 + k, 21.0 + k, 6.0], [-21.0 - k, 21.0 + k, 6.0], [-21.0 - k, -21.0 - k, 6.0], [21.0 + k, -21.0 - k, 6.0]])?;
    asks.push(round(corners, 4.0));
    blend(&b, &asks)
}
