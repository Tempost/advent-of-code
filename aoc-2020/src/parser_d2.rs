use nom::{
    bytes::complete::{tag, take_till},
    character::complete::{self, newline},
    multi::separated_list1,
    IResult,
};

#[derive(Debug)]
pub struct Policy {
    pub min: usize,
    pub max: usize,
    pub requirement: char,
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
    let (input, min) = complete::u32(input)?;

    // consume '-' from input
    let (input, _) = tag("-")(input)?;

    let (input, max) = complete::u32(input)?;

    let (input, _) = tag(" ")(input)?;

    let (input, requirement) = take_till(|c| c == ':')(input)?;

    //consume ': and space'
    let (input, _) = tag(": ")(input)?;

    let (input, password) = take_till(|c| c == '\n')(input)?;

    Ok((
        input,
        PasswordRecord {
            password,
            policy: Policy {
                min: usize::try_from(min).unwrap(),
                max: usize::try_from(max).unwrap(),
                requirement: requirement.chars().next().unwrap(),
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
