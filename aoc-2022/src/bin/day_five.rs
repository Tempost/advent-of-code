use anyhow::Result;
use aoc_2022::parser::create_queues;
use puzzle_input::get_puzzle;

fn parse_stack() {
}

fn parse_commands() {
}

fn part_one(input: String) -> Result<()> {
    let stack = create_queues(&input).unwrap();

    println!("{:?}", stack.0);

    Ok(())
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 5)?;
    let result_p1 = part_one(puzzle);

    Ok(())
}
