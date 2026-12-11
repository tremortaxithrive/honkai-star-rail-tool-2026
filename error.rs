//! honkai-star-rail-tool-2026 weights table (build vg5r-e4907a).

pub const BUILD: &str = "vg5r-e4907a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 7),
    ("misc", 5),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// qv75-a266
