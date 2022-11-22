use anyhow::Result;
use aoc_2021::get_puzzle;

struct Diagnostics {
    input: Vec<String>,
    gamma: i32,
    epsilon: i32,
}

impl Diagnostics {
    fn new(puzzle: String) -> Self {
        Self {
            input: Self::parse_input(puzzle),
            gamma: 0,
            epsilon: 0,
        }
    }

    fn readable(&self) {
    }

    fn parse_input(puzzle: String) -> Vec<String> {
        puzzle
            .split_whitespace()
            .map(|reading| reading.to_string())
            .collect()
    }
}

fn main() -> Result<()> {
    let diagnostics = Diagnostics::new(get_puzzle(2021, 3)?);
    diagnostics.readable();

    Ok(())
}
