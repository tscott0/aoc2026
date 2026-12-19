use std::fs;
use std::path::PathBuf;

pub mod day01;

/// Reads the plaintext puzzle input for the given day from `input/<day>`.
pub fn read_input(day: u8) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("input")
        .join(day.to_string());

    fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!("failed to read input file {}: {err}", path.display());
    })
}
