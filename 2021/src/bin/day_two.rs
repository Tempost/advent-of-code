use anyhow::Result;
use aoc_2021::get_puzzle;

#[derive(Debug)]
struct SubCommands<'a> {
    direction: &'a str,
    position: i32,
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2021, 2)?;
    let sub_commands: Vec<SubCommands> = puzzle
        .split_inclusive('\n')
        .map(|direction| {
            let mut split = direction.split_ascii_whitespace();
            SubCommands {
                direction: split.next().unwrap(),
                position: split.next().unwrap().parse().unwrap(),
            }
        })
        .collect();

    println!("{:?}", sub_commands);

    Ok(())
}
