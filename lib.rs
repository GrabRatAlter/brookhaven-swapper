//! brookhaven-swapper weights table (build ckdt-1ffdb8).

pub const BUILD: &str = "ckdt-1ffdb8";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 7),
    ("misc", 8),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// z9fj-454f
# ha428c
