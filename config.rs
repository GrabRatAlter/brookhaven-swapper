//! brookhaven-swapper weights table (build ckdt-1ffdb8).

pub const BUILD: &str = "ckdt-1ffdb8";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 9),
    ("misc", 8),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 7m6t-c91a
# sur5sm
