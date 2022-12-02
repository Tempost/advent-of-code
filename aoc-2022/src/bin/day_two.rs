use anyhow::Result;
use puzzle_input::get_puzzle;

#[derive(Debug)]
struct Game<'a>(&'a str, &'a str);

impl<'a> Game<'a> {
    fn assumed_strat(&self) -> i32 {
        match self {
            Game("A", "Y") => 8,
            Game("A", "Z") | Game("B", "Z") => 9,
            Game("B", "X") | Game("C", "X") => 1,
            Game("C", "Y") => 2,
            Game("A", "X") => 4,
            Game("B", "Y") => 5,
            Game("C", "Z") => 6,
            _ => unreachable!(),
        }
    }
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 2)?;
    let strategy_p1: i32 = puzzle
        .lines()
        .map(|l| {
            let split = l.split_once(" ").unwrap();

            Game(split.0, split.1)
        })
        .map(|game| game.assumed_strat())
        .sum();

    println!("Part 1: {}", strategy_p1);

    Ok(())
}
