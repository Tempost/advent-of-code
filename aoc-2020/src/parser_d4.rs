/*
*
* Parse up to white space(" " or '\n') -> field
* If double whitespace then previous list of fields is a password
*
*/

use nom::{
    bytes::complete::{is_a, take_till, take_till1},
    character::complete::newline,
    multi::separated_list1,
    sequence::pair,
    IResult,
};

fn whitespace(input: &str) -> IResult<&str, &str> {
    is_a(" \n\t")(input)
}

fn passport_field(input: &str) -> IResult<&str, &str> {
}

fn passport(input: &str) -> IResult<&str, Vec<&str>> {
    let (input, temp) = separated_list1(whitespace, passport_field)(input).unwrap();
    Ok((input, temp))
}

pub fn parse_passports(input: &str) -> IResult<&str, Vec<Vec<&str>>> {
    let (input, temp) = separated_list1(pair(newline, newline), passport)(input).unwrap();

    Ok((input, temp))
}
