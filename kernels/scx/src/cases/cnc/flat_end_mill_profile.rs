use crate::kit::*;
use crate::kit_misc::*;

/// The flat end mill (a cylinder of radius 3, 20 up from its tip) run through the program, each
/// move swept and cut from the plate in turn (`machined`).
pub fn build() -> R<Brep> {
    let plate = boxed([0.0, 0.0, -15.0], [120.0, 90.0, 0.0])?;
    let mill = |t: [f64; 3]| zcyl(t[0], t[1], 3.0, t[2], t[2] + 20.0);
    let corners = [[45.0, 10.0], [75.0, 10.0], [75.0, 30.0], [100.0, 30.0], [100.0, 60.0], [75.0, 60.0], [75.0, 80.0], [45.0, 80.0], [45.0, 60.0], [20.0, 60.0], [20.0, 30.0], [45.0, 30.0]];
    let mut moves = vec![Move::To([60.0, 10.0, -3.0])];
    for z in [-3.0, -6.0, -9.0] {
        if z < -3.0 {
            moves.push(Move::To([60.0, 10.0, z]));
        }
        // from (60, 10): each side to 6 short of its corner, then the corner's arc of radius 6
        for k in 1..=12 {
            let (v, prev, next) = (corners[k % 12], corners[k - 1], corners[(k + 1) % 12]);
            let unit = |a: [f64; 2], b: [f64; 2]| { let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt(); [(b[0] - a[0]) / l, (b[1] - a[1]) / l] };
            let (d1, d2) = (unit(prev, v), unit(v, next));
            let left = d1[0] * d2[1] - d1[1] * d2[0] > 0.0;
            let start = [v[0] - 6.0 * d1[0], v[1] - 6.0 * d1[1]];
            let normal = if left { [-d1[1], d1[0]] } else { [d1[1], -d1[0]] };
            moves.push(Move::To([start[0], start[1], z]));
            moves.push(Move::Arc { centre: [start[0] + 6.0 * normal[0], start[1] + 6.0 * normal[1]], deg: if left { 90.0 } else { -90.0 } });
        }
        moves.push(Move::To([60.0, 10.0, z]));
    }
    moves.push(Move::To([60.0, 10.0, 5.0]));
    machined(&plate, &mill, [60.0, 10.0, 5.0], &moves)
}
