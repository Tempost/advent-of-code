use anyhow::Result;
use puzzle_input::get_puzzle;

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 1)?;

    let mut result_p1: Vec<i32> = puzzle
        .split("\n\n")
        .map(|l| -> i32 {
            return l
                .split_whitespace()
                .map(|num| num.parse::<i32>().unwrap())
                .collect::<Vec<i32>>()
                .iter()
                .sum();
        })
        .collect();

    println!("Part 1: {}", result_p1.iter().max().unwrap());
    result_p1.sort();

    let result_p2: i32 = result_p1.iter().rev().take(3).sum();
    println!("Part 2: {}", result_p2);

    Ok(())
}
