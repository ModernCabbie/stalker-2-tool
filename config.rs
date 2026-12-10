//! stalker-2-tool weights table (build ypvh-2853ba).

pub const BUILD: &str = "ypvh-2853ba";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 3),
    ("misc", 8),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// qzry-18ce
