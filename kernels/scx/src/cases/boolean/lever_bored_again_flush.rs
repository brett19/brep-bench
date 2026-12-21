use crate::kit::*;

pub fn build() -> R<Brep> {
    let hub = cut(&zcyl(0.0, 0.0, 12.0, 0.0, 20.0)?, &zcyl(0.0, 0.0, 8.0, -1.0, 21.0)?)?;
    let lever = union(&hub, &boxed([0.0, -5.0, 5.0], [40.0, 5.0, 15.0])?)?;
    cut(&lever, &zcyl(0.0, 0.0, 8.0, -1.0, 21.0)?)
}
