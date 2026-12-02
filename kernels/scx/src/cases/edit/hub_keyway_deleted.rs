use crate::kit::*;
use crate::kit_edit::*;

pub fn build() -> R<Brep> {
    let hub = turned_poly(&[[4.0, 0.0], [10.0, 0.0], [10.0, 20.0], [4.0, 20.0]])?;
    let hub = cut(&hub, &boxed([-1.0, -5.0, -1.0], [1.0, 0.0, 21.0])?)?;
    delete_at(&hub, &[[0.0, -5.0, 10.0], [1.0, -4.5, 10.0], [-1.0, -4.5, 10.0]])
}
