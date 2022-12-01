use anyhow::Result;
use puzzle_input::get_puzzle;

const READING_WIDTH: usize = 12;

struct Diagnostics {
    input: String,
    gamma: u32,
    epsilon: u32,
}

impl Diagnostics {
    fn new(puzzle: String) -> Self {
        Self {
            input: puzzle,
            gamma: 0,
            epsilon: 0,
        }
    }

    fn compute_diagnostics(&mut self) {
        self.gamma = self.compute_p1();
        self.epsilon = !self.gamma & ((1 << READING_WIDTH) - 1);
    }

    fn compute_p1(&self) -> u32 {
        self.input
            .split_whitespace()
            .map(|reading| usize::from_str_radix(reading, 2).unwrap())
            .fold(vec![0; READING_WIDTH], |count, bits| {
                // Iterate through the accumulator
                // enumerate to get index, current value
                // add to current value (n) + the most significant bit
                // Reading from the right hand side of binary number
                count
                    .into_iter()
                    .enumerate()
                    .map(|(i, n)| n + ((bits & 1 << i) >> i))
                    .collect()
            })
            .into_iter()
            .enumerate()
            .map(|(i, b)| ((b >= 1000 / 2) as u32) << i)
            .sum::<u32>()
    }
}

fn main() -> Result<()> {
    let mut diagnostics = Diagnostics::new(get_puzzle(2021, 3)?);
    diagnostics.compute_diagnostics();

    println!("{}", diagnostics.gamma * diagnostics.epsilon);

    Ok(())
}
