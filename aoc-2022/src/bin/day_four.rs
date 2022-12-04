use std::ops::Range;

use anyhow::Result;
use puzzle_input::get_puzzle;

// Parse
// Construct cleaning range for elf (2-4, 3-4 -> P-1: 2, 3, 4 P-2: 3, 4) and save
// Find overlaps for each partner

// dbg!(Range { start: 2, end: 4 + 1 }.collect::<Vec<i32>>());
fn parse_nums(str_range: &str) -> Vec<i32> {
    let (str_1, str_2) = str_range.split_once('-').unwrap();

    Range {
        start: str_1.parse::<i32>().unwrap(),
        end: str_2.parse::<i32>().unwrap() + 1,
    }
    .collect()
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 4)?;
    let result_p1: usize = puzzle
        .lines()
        .map(|l| l.split_once(',').unwrap())
        .filter(|(elf_one, elf_two)| {
            let elf_one_range = parse_nums(elf_one);
            let elf_two_range = parse_nums(elf_two);

            if elf_one_range.len() > elf_two_range.len() {
                elf_two_range.iter().all(|num| elf_one_range.contains(num))
            } else {
                elf_one_range.iter().all(|num| elf_two_range.contains(num))
            }
        })
        .count();

    println!("{:?}", result_p1);

    let result_p2: usize = puzzle
        .lines()
        .map(|l| l.split_once(',').unwrap())
        .filter(|(elf_one, elf_two)| {
            let elf_one_range = parse_nums(elf_one);
            let elf_two_range = parse_nums(elf_two);

            if elf_one_range.len() > elf_two_range.len() {
                elf_two_range.iter().any(|num| elf_one_range.contains(num))
            } else {
                elf_one_range.iter().any(|num| elf_two_range.contains(num))
            }
        })
        .count();

    println!("{:?}", result_p2);

    Ok(())
}
