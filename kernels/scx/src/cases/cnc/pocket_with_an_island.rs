use crate::kit::*;
use crate::kit_misc::*;

/// The three cutters run through the program, each move swept and cut from the plate in turn
/// (`machined`): the flat end mill of radius 5 through the pocket's raster passes, wall lap and
/// island lap at each depth, the one of radius 3 through the bore, and the drill (a 90 degree
/// cone point under its cylinder, both turned from their section) through the four pecked holes.
/// Each tool starts above its first cut; the moves between them at z = 5 cut nothing.
pub fn build() -> R<Brep> {
    let plate = boxed([0.0, 0.0, -20.0], [160.0, 110.0, 0.0])?;
    let mut moves = Vec::new();
    for z in [-4.0, -8.0, -12.0] {
        for k in 0..=14 {
            let y = 26.0 + 4.0 * k as f64;
            // where the line crosses the wall path (corners of radius 7 about (32|128, 32|78))
            let dy = if y < 32.0 { 32.0 - y } else if y > 78.0 { y - 78.0 } else { 0.0 };
            let s = (49.0 - dy * dy).sqrt();
            let (xl, xr) = (32.0 - s, 128.0 + s);
            let mut spans = vec![(xl, xr)];
            if (y - 55.0).abs() < 20.0 {
                let h = (400.0 - (y - 55.0) * (y - 55.0)).sqrt();
                spans = vec![(xl, 60.0 - h), (60.0 + h, xr)];
            }
            for (a, b) in spans {
                moves.extend([Move::To([a, y, 5.0]), Move::To([a, y, z]), Move::To([b, y, z]), Move::To([b, y, 5.0])]);
            }
        }
        moves.extend([Move::To([80.0, 25.0, 5.0]), Move::To([80.0, 25.0, z]), Move::To([128.0, 25.0, z])]);
        moves.push(Move::Arc { centre: [128.0, 32.0], deg: 90.0 });
        moves.push(Move::To([135.0, 78.0, z]));
        moves.push(Move::Arc { centre: [128.0, 78.0], deg: 90.0 });
        moves.push(Move::To([32.0, 85.0, z]));
        moves.push(Move::Arc { centre: [32.0, 78.0], deg: 90.0 });
        moves.push(Move::To([25.0, 32.0, z]));
        moves.push(Move::Arc { centre: [32.0, 32.0], deg: 90.0 });
        moves.extend([Move::To([80.0, 25.0, z]), Move::To([80.0, 25.0, 5.0])]);
        moves.extend([Move::To([80.0, 55.0, 5.0]), Move::To([80.0, 55.0, z]), Move::Arc { centre: [60.0, 55.0], deg: -360.0 }, Move::To([80.0, 55.0, 5.0])]);
    }
    let first = match moves[0] { Move::To(p) => p, _ => [0.0; 3] };
    let mill5 = |t: [f64; 3]| zcyl(t[0], t[1], 5.0, t[2], t[2] + 30.0);
    let plate = machined(&plate, &mill5, first, &moves[1..])?;

    let mut bore = Vec::new();
    for z in [-3.0, -6.0] {
        bore.extend([Move::To([60.0, 55.0, z]), Move::To([66.0, 55.0, z]), Move::Arc { centre: [60.0, 55.0], deg: 360.0 }, Move::To([60.0, 55.0, z])]);
    }
    bore.push(Move::To([60.0, 55.0, 5.0]));
    let mill3 = |t: [f64; 3]| zcyl(t[0], t[1], 3.0, t[2], t[2] + 30.0);
    let mut plate = machined(&plate, &mill3, [60.0, 55.0, 5.0], &bore)?;

    let section = solid_region(polygon(&[[0.0, 0.0], [4.0, 4.0], [4.0, 30.0], [0.0, 30.0]]))?;
    let drill = |t: [f64; 3]| turned_tool(&section, t);
    for (x, y) in [(8.0, 8.0), (152.0, 8.0), (152.0, 102.0), (8.0, 102.0)] {
        let peck: Vec<Move> = [-5.0, 2.0, -10.0, 2.0, -14.0, 5.0].iter().map(|&z| Move::To([x, y, z])).collect();
        plate = machined(&plate, &drill, [x, y, 5.0], &peck)?;
    }
    Ok(plate)
}
