use crate::kit::*;
use crate::kit_chamfer::*;

/// The plate and the post joined, bored through the post's axis; both rims chamfered 1.5.
pub fn build() -> R<Brep> {
    let plate = boxed([-50.0, -50.0, 0.0], [50.0, 50.0, 20.0])?;
    let body = union(&plate, &zcyl(45.0, 0.0, 15.0, 0.0, 40.0)?)?;
    let body = cut(&body, &zcyl(45.0, 0.0, 6.0, -1.0, 41.0)?)?;
    let mut rims = on_circle(&body, [45.0, 0.0, 0.0], 6.0);
    rims.extend(on_circle(&body, [45.0, 0.0, 40.0], 6.0));
    chamfer(&body, rims, 1.5)
}
