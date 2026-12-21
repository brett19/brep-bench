//! A parameterized case's numbers (SPEC.md, "A parameterized case"). The harness gives them in
//! `BREP_BENCH_PARAMS`, one flat JSON object of numbers by name. A number it does not give is the
//! value the case passes, its public one, so run by hand the case builds its public instance.
#![allow(dead_code)]

/// The number `name` of this run, or `public` where the run gives none.
pub fn param(name: &str, public: f64) -> f64 {
    let Ok(text) = std::env::var("BREP_BENCH_PARAMS") else { return public };
    let all: serde_json::Value = serde_json::from_str(&text).expect("BREP_BENCH_PARAMS: a JSON object");
    match all.get(name) {
        Some(v) => v.as_f64().expect("BREP_BENCH_PARAMS: a number"),
        None => public,
    }
}

/// A whole number of the run (a count), or `public`.
pub fn count(name: &str, public: usize) -> usize {
    let v = param(name, public as f64);
    assert!(v >= 0.0 && v.fract() == 0.0, "BREP_BENCH_PARAMS: {name} is a count");
    v as usize
}
