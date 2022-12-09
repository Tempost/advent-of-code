use anyhow::Result;
use aoc_2022::parser_d5::{crates, Move};
use puzzle_input::get_puzzle;

fn part_one(input: &str) -> String {
    let (_, (mut crate_stacks, moves)) =
        crates(input).unwrap();

    for Move { number, from, to } in moves.iter() {
        let len = crate_stacks[*from as usize].len();

        let drained = crate_stacks[*from as usize]
            .drain((len - *number as usize)..)
            .rev()
            .collect::<Vec<&str>>();
        for c in drained.iter() {
            crate_stacks[*to as usize].push(c);
        }
    }

    let result: String = crate_stacks
        .iter()
        .map(|v| match v.iter().last() {
            Some(c) => c,
            None => "",
        })
        .collect();

    result
}

fn part_two(input: &str) -> String {
    let (_, (mut crate_stacks, moves)) =
        crates(input).unwrap();

    for Move { number, from, to } in moves.iter() {
        let len = crate_stacks[*from as usize].len();
        let drained = crate_stacks[*from as usize]
            .drain((len - *number as usize)..)
            .collect::<Vec<&str>>();
        for c in drained.iter() {
            crate_stacks[*to as usize].push(c);
        }
    }

    let result: String = crate_stacks
        .iter()
        .map(|v| match v.iter().last() {
            Some(c) => c,
            None => "",
        })
        .collect();

    result
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 5)?;
    let result_p1 = part_one(&puzzle);
    println!("Part One: {}", result_p1);

    let result_p2 = part_two(&puzzle);
    println!("Part Two: {}", result_p2);

    Ok(())
}
