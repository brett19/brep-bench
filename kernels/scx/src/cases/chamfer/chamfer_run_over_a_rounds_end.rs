use crate::kit::*;

pub fn build() -> R<Brep> {
    let (b, rim) = crate::cases::fillet::round_run_over_a_rounds_end::rounded_box()?;
    chamfer(&b, rim, 1.5)
}
