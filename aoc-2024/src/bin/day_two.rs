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
        if level_one == level_two {
            println!("{}, {}", level_one, level_two);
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
            line.split(' ')
                .map(|n| n.parse::<i8>().unwrap())
                .collect::<Vec<_>>()
                .as_slice()
                .windows(2)
                .map(|w| Status::check(&w[0], &w[1]))
                .inspect(|s| println!("{}", s))
                .all(|s| match s {
                    Status::Increase(1..3) => true,
                    Status::Decrease(1..3) => true,
                    _ => false,
                })
        })
        .filter(|r| r.eq(&true))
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

        let puzzle =
            String::from("7 6 4 2 1\n1 2 7 8 9\n9 7 6 2 1\n1 3 2 4 5\n8 6 4 4 1\n1 3 6 7 9");
        let num_safe = part_one_solve(&puzzle);

        assert_eq!(num_safe, 2);
    }
}
