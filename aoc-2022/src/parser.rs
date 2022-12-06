// fn parse_crate_ident(input: &str) -> IResult<&str, &str> {
//     delimited(tag("["), bytes::complete::take(1_usize), tag("]"))(input)
// }

// fn create_stack(input: &str) -> IResult<&str, Vec<&str>> {
//     separated_list0(tag(" "), parse_crate_ident)(input).map(|c| (c.0, c.1.into()))
// }

// pub fn create_queues(input: &str) -> IResult<&str, Vec<Vec<&str>>> {
//     separated_list0(tag("\n"), create_stack)(input)
// }

// /// A combinator that takes a parser `inner` and produces a parser that also consumes both leading and
// /// trailing whitespace, returning the output of `inner`.
// fn ws<'a, F: 'a, O, E: ParseError<&'a str>>(inner: F) -> impl FnMut(&'a str) -> IResult<&'a str, O, E>
//   where
//   F: Fn(&'a str) -> IResult<&'a str, O, E>,
// {
//   delimited(
//     multispace0,
//     inner,
//     multispace0
//   )
// }

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, alpha1, digit1, multispace1, newline, space1},
    multi::{many1, separated_list1},
    sequence::{delimited, preceded},
    IResult,
};

fn parse_crate(input: &str) -> IResult<&str, Option<&str>> {
    let (input, c) = alt((
        tag("   "),
        delimited(complete::char('['), alpha1, complete::char(']')),
    ))(input)?;

    let result = match c {
        "   " => None,
        value => Some(value),
    };

    Ok((input, result))
}

fn line(input: &str) -> IResult<&str, Vec<Option<&str>>> {
    let (input, result) = separated_list1(tag(" "), parse_crate)(input)?;

    Ok((input, result))
}

#[derive(Debug)]
pub struct Move {
    pub number: u32,
    pub from: u32,
    pub to: u32,
}

fn move_crate(input: &str) -> IResult<&str, Move> {
    let (input, _) = tag("move ")(input)?;
    let (input, number) = complete::u32(input)?;
    let (input, _) = tag(" from ")(input)?;
    let (input, from) = complete::u32(input)?;
    let (input, _) = tag(" to ")(input)?;
    let (input, to) = complete::u32(input)?;
    Ok((
        input,
        Move {
            number,
            from: from - 1,
            to: to - 1,
        },
    ))
}

pub fn crates(input: &str) -> IResult<&str, (Vec<Vec<&str>>, Vec<Move>)> {
    let (input, crates_horizontal) = separated_list1(newline, line)(input)?;
    let (input, _) = newline(input)?;
    let (input, _numbers) = many1(preceded(space1, digit1))(input)?;
    let (input, _) = multispace1(input)?;
    let (input, moves) = separated_list1(newline, move_crate)(input)?;

    let mut crates_vertical: Vec<Vec<Option<&str>>> = vec![];
    for _ in 0..=crates_horizontal.len() {
        crates_vertical.push(vec![]);
    }
    for vec in crates_horizontal.iter().rev() {
        for (i, c) in vec.iter().enumerate() {
            crates_vertical[i].push(c.clone())
        }
    }
    let final_crates: Vec<Vec<&str>> = crates_vertical
        .iter()
        .map(|vec| vec.iter().filter_map(|v| *v).collect())
        .collect();

    Ok((input, (final_crates, moves)))
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_create_ident() {
    //     let input = "[A] [B]";
    //     let crate_1 = parse_crate_ident(input);
    //     let input = "[B]";
    //     let crate_2 = parse_crate_ident(input);
    //     assert_eq!(crate_1, Ok((" [B]", "A")));
    //     assert_eq!(crate_2, Ok(("", "B")));
    // }

    // #[test]
    // fn test_stack() {
    //     let input = "[A] [B] [C]\n[D] [E] [F]";
    //     assert_eq!(
    //         create_stack(input),
    //         Ok(("\n[D] [E] [F]", Vec::from(["A", "B", "C"])))
    //     );
    // }

    // #[test]
    // fn test_queues() {
    //     let input = "[A] [B] [C]\n[D] [E] [F]";
    //     let vec = Vec::from([
    //         Vec::from(["A", "B", "C"]),
    //         Vec::from(["D", "E", "F"]),
    //     ]);

    //     assert_eq!(create_queues(input), Ok(("", vec)));
    // }
}
