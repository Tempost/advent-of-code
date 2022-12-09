use std::collections::HashSet;

use anyhow::Result;
use aoc_2022::parser_d9::{commands, Direction};
use itertools::Itertools;
use puzzle_input::get_puzzle;

fn part_one(input: &str) -> i32 {
    let (_, commands) = commands(input).unwrap();
    let mut head = (0, 0);
    let mut tail = (0, 0);
    let mut tail_hits = HashSet::from([tail]);

    for command in commands.iter() {
        match command.dir {
            Direction::U => {
                head.1 += command.dist;
            },
            Direction::D => {
                head.1 -= command.dist;
            },
            Direction::L => {
                head.0 -= command.dist;
            },
            Direction::R => {
                head.0 += command.dist;
            },
        }
        let x_range = (head.0 - 1)..=(head.0 + 1);
        let y_range = (head.1 - 1)..=(head.1 + 1);

        // List of Grid points for our string to follow
        let tail_connected = x_range.cartesian_product(y_range).any(|tuple| tuple == tail);

        if !tail_connected {
            // Move Tail

        }

    }

    dbg!(head, tail);

    1
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 9)?;
    let result_p1 = part_one(&puzzle);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = "R 4\nU 4\nL 3\nD 1\nR 4\nD 1\nL 5\nR 2\r\n";

        assert_eq!(part_one(input), 13);

    }

}
