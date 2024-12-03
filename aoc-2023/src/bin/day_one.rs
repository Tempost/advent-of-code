use anyhow::{Ok, Result};
use puzzle_input::get_puzzle;

fn part_one_solver(input: &str) -> u32 {
    input
        .lines()
        .map(|line| {
            let nums = line
                .chars()
                .filter(|c| matches!(*c, '1'..='9'))
                .collect::<Vec<char>>();

            return format!("{}{}", nums.first().unwrap(), nums.last().unwrap())
                .parse::<u32>()
                .unwrap();
        })
        .sum::<u32>()
}

const STRING_NUMS: [(&str, &str); 9] = [
    ("one", "1"),
    ("two", "2"),
    ("three", "3"),
    ("four", "4"),
    ("five", "5"),
    ("six", "6"),
    ("seven", "7"),
    ("eight", "8"),
    ("nine", "9"),
];

fn part_two_solver(input: &str) -> u32 {
    let _ = input.lines().map(|line| for (word, num) in STRING_NUMS.iter() {
    });

    todo!()
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2023, 1)?;
    let p1_result = part_one_solver(&puzzle);
    let p2_result = part_two_solver(&puzzle);

    println!("P1 Calibration value: {}", p1_result);
    println!("P2 Calibration value: {}", p2_result);

    Ok(())
}
