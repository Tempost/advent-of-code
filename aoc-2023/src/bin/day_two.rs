use anyhow::Result;
use nom::{
    bytes::complete::tag,
    character::complete::{self, alpha1, digit1, newline},
    multi::separated_list1,
    sequence::{preceded, separated_pair},
    IResult,
};

use puzzle_input::get_puzzle;

#[derive(Debug)]
struct Cube<'a> {
    color: &'a str,
    amount: u32,
}

#[derive(Debug)]
struct Game<'a> {
    id: &'a str,
    rounds: Vec<Vec<Cube<'a>>>,
}

fn cube(input: &str) -> IResult<&str, Cube> {
    let (input, (amount, color)) = separated_pair(complete::u32, tag(" "), alpha1)(input)?;

    Ok((input, Cube { color, amount }))
}

fn round(input: &str) -> IResult<&str, Vec<Cube>> {
    separated_list1(tag(", "), cube)(input)
}

fn game(input: &str) -> IResult<&str, Game> {
    let (input, id) = preceded(tag("Game "), digit1)(input)?;
    let (input, rounds) = preceded(tag(": "), separated_list1(tag("; "), round))(input)?;

    Ok((input, Game { id, rounds }))
}

fn games(input: &str) -> IResult<&str, Vec<Game>> {
    separated_list1(newline, game)(input)
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2023, 2)?;
    let (_, games) = games(&puzzle).unwrap();

    dbg!(games);

    Ok(())
}
