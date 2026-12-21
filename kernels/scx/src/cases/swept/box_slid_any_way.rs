use crate::kit::*;
use crate::kit_swept::*;
use crate::params::param;

pub fn build() -> R<Brep> {
    let (l, w, h) = (param("length", 10.0), param("width", 6.0), param("height", 4.0));
    let d = param("distance", 98.0_f64.sqrt());
    let lean = param("lean", (3.0 / 98.0_f64.sqrt()).acos().to_degrees());
    let turn = param("turn", 5.0_f64.atan2(8.0).to_degrees());
    let v = [d * sind(lean) * cosd(turn), d * sind(lean) * sind(turn), d * cosd(lean)];
    swept(&boxed([0.0; 3], [l, w, h])?, slide(v))
}
