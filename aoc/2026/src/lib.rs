//! Shared runner for the daily solutions.
//!
//! To start a day, copy `src/template.rs` to `src/bin/dNN.rs` and set `DAY`.
//! Save the puzzle input as `inputs/NN.txt` and the example as
//! `inputs/NN.example.txt`. Both are gitignored.

use std::error::Error;
use std::path::PathBuf;
use std::time::Instant;

/// Parses the day's input, then prints both answers with their timings.
pub fn run<I>(
    day: u8,
    parse: fn(&str) -> I,
    part1: fn(&I) -> String,
    part2: fn(&I) -> String,
) -> Result<(), Box<dyn Error>> {
    let contents = read(&format!("{day:02}.txt"))?;

    let start = Instant::now();
    let input = parse(&contents);
    println!("Parse:  {:?}", start.elapsed());

    for (name, part) in [("Part 1", part1), ("Part 2", part2)] {
        let start = Instant::now();
        let answer = part(&input);
        println!("{name}: {answer} ({:?})", start.elapsed());
    }
    Ok(())
}

/// Returns the day's example input, for use in tests.
pub fn example(day: u8) -> String {
    read(&format!("{day:02}.example.txt")).unwrap()
}

fn read(file_name: &str) -> Result<String, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(file_name);
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}
