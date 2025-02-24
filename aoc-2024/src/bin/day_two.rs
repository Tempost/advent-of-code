use std::fmt::Display;

use anyhow::Result;
use puzzle_input::get_puzzle;

#[derive(Debug)]
pub enum Status {
    Increase(i8),
    Decrease(i8),
    Neither,
}

impl Status {
    fn check(level_one: &i8, level_two: &i8) -> Self {
        println!("Checking values {}, {}", level_one, level_two);
        if level_one == level_two {
            return Self::Neither;
        }

        match level_one < level_two {
            true => Self::Increase(level_two - level_one),
            false => Self::Decrease(level_one - level_two),
        }
    }
}

impl Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Status::Increase(n) => write!(f, "Increased by {}", n),
            Status::Decrease(n) => write!(f, "Decreased by {}", n),
            Status::Neither => write!(f, "No change"),
        }
    }
}

fn part_one_solve(puzzle: &String) -> usize {
    puzzle
        .lines()
        .map(|line| {
            let report = line
                .split(' ')
                .map(|n| n.parse::<i8>().unwrap())
                .collect::<Vec<_>>();

            let mut report_slice = report
                .as_slice()
                .windows(2)
                .map(|w| Status::check(&w[0], &w[1]));

            let safe_increase = report_slice.all(|s| match s {
                Status::Increase(..4) => true,
                _ => false,
            });

            let safe_decrease = report_slice.all(|s| match s {
                Status::Decrease(..4) => true,
                _ => false,
            });

            return safe_increase | safe_decrease;
        })
        .inspect(|r| println!("{}", r))
        .filter(|r| r == &true)
        .count()
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2024, 2)?;

    let num_safe = part_one_solve(&puzzle);
    println!("Number of safe reports: {num_safe}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_example() {
        let puzzle =
            String::from("7 6 4 2 1\n1 2 7 8 9\n9 7 6 2 1\n1 3 2 4 5\n8 6 4 4 1\n1 3 6 7 9");
        let num_safe = part_one_solve(&puzzle);

        assert_eq!(num_safe, 2);
    }
}
