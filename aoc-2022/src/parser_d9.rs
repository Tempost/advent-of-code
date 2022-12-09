use std::str::FromStr;

use nom::{
    character::{
        self,
        complete::{alpha0, line_ending, multispace0},
    },
    error::ParseError,
    multi::many1,
    sequence::{terminated, tuple},
    IResult,
};

#[derive(Debug, PartialEq)]
pub enum Direction {
    U,
    D,
    L,
    R,
}

impl FromStr for Direction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "U" => Ok(Direction::U),
            "D" => Ok(Direction::D),
            "L" => Ok(Direction::L),
            "R" => Ok(Direction::R),
            _ => Err(()),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Command {
    pub dir: Direction,
    pub dist: i32,
}

fn trailing_ws<'a, F: 'a, O, E: ParseError<&'a str>>(
    inner: F,
) -> impl FnMut(&'a str) -> IResult<&'a str, O, E>
where
    F: Fn(&'a str) -> IResult<&'a str, O, E>,
{
    terminated(inner, multispace0)
}

fn direction(input: &str) -> IResult<&str, Result<Direction, ()>> {
    let (input, dir) = trailing_ws(alpha0)(input)?;

    Ok((input, Direction::from_str(dir)))
}

fn distance(input: &str) -> IResult<&str, i32> {
    character::complete::i32(input)
}

fn command(input: &str) -> IResult<&str, Command> {
    let (input, command) = terminated(tuple((direction, distance)), line_ending)(input)?;

    Ok((
        input,
        Command {
            dir: command.0.unwrap(),
            dist: command.1,
        },
    ))
}

pub fn commands(input: &str) -> IResult<&str, Vec<Command>> {
    many1(command)(input)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_commands() {
        let input = "R 4\nU 4\nL 3\nD 1\nR 4\nD 1\nL 5\nR 2\r\n";

        assert_eq!(
            commands(input),
            Ok((
                "",
                vec![
                    Command { dir: Direction::R, dist: 4},
                    Command { dir: Direction::U, dist: 4},
                    Command { dir: Direction::L, dist: 3},
                    Command { dir: Direction::D, dist: 1},
                    Command { dir: Direction::R, dist: 4},
                    Command { dir: Direction::D, dist: 1},
                    Command { dir: Direction::L, dist: 5},
                    Command { dir: Direction::R, dist: 2},
                ]
            ))
        );
    }

    #[test]
    fn test_dir() {
        let input = "R 2";
        assert_eq!(direction(input), Ok(("2", Ok(Direction::R))))
    }

    #[test]
    fn test_dist() {
        let input = "R 2";
        let (input, dir) = direction(input).unwrap();
        assert_eq!((input, dir), ("2", Ok(Direction::R)));
        assert_eq!(distance(input), Ok(("", 2)));
    }
}
