use nom::{
    bytes::complete::{tag, take_till},
    character::complete::{self, newline},
    multi::separated_list1,
    IResult,
};

#[derive(Debug)]
pub struct Policy {
    pub req_one: usize,
    pub req_two: usize,
    pub req_three: char,
}

#[derive(Debug)]
pub struct PasswordRecord<'a> {
    pub policy: Policy,
    pub password: &'a str,
}

// Parse up to the whitespace before our character requirment
// After, parse up to the character requirment and end at :
// Should return a full password policy
pub fn parse_line(input: &str) -> IResult<&str, PasswordRecord> {
    let (input, req_one) = complete::u32(input)?;

    // consume '-' from input
    let (input, _) = tag("-")(input)?;

    let (input, req_two) = complete::u32(input)?;

    let (input, _) = tag(" ")(input)?;

    let (input, req_three) = take_till(|c| c == ':')(input)?;

    //consume ': and space'
    let (input, _) = tag(": ")(input)?;

    let (input, password) = take_till(|c| c == '\n')(input)?;

    Ok((
        input,
        PasswordRecord {
            password,
            policy: Policy {
                req_one: usize::try_from(req_one).unwrap(),
                req_two: usize::try_from(req_two).unwrap(),
                req_three: req_three.chars().next().unwrap(),
            },
        },
    ))
}

// Parse everything after the ':' excluding whitespace
// pub fn parse_password(input: &str) -> IResult<&str, Option<&str>> {
//     Ok((input, Some("")))
// }

pub fn parse_entries(input: &str) -> IResult<&str, Vec<PasswordRecord>> {
    let (input, res) = separated_list1(newline, parse_line)(input)?;

    Ok((input, res))
}
