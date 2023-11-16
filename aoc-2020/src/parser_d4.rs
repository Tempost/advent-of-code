use std::collections::HashMap;

use nom::{
    branch::alt,
    bytes::complete::{is_a, tag, take_till, take_till1, take_until},
    character::complete::newline,
    combinator::{map, rest},
    multi::separated_list1,
    sequence::{pair, preceded},
    IResult,
};

pub type Passport<'a> = HashMap<&'a str, &'a str>;

fn whitespace(input: &str) -> IResult<&str, &str> {
    is_a(" \n")(input)
}

fn parse_field(input: &str) -> IResult<&str, &str> {
    take_till1(|c| c == ':')(input)
}

fn parse_value(input: &str) -> IResult<&str, &str> {
    preceded(tag(":"), rest)(input)
}

fn passport_record(input: &str) -> IResult<&str, (&str, &str)> {
    let (input, entry) = take_till(|c| c == ' ' || c == '\n')(input)?;
    let (leftover, field) = parse_field(entry)?;
    let (_, value) = parse_value(leftover)?;

    Ok((input, (field, value)))
}

fn passport(input: &str) -> IResult<&str, Passport> {
    let (input, passport) = alt((take_until("\n\n"), rest))(input)?;
    let (_, entries) = map(separated_list1(whitespace, passport_record), |f| {
        f.into_iter().map(|e| (e.0, e.1)).collect::<Passport>()
    })(passport)?;

    Ok((input, entries))
}

pub fn parse_passports(input: &str) -> IResult<&str, Vec<Passport>> {
    let (input, temp) = separated_list1(pair(newline, newline), passport)(input).unwrap();

    Ok((input, temp))
}
