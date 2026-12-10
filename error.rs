//! stalker-2-tool weights table (build ypvh-2853ba).

pub const BUILD: &str = "ypvh-2853ba";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 7),
    ("misc", 8),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// kr2r-106f
