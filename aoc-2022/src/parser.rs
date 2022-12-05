use nom::{
    bytes::complete::tag,
    multi::separated_list0,
    sequence::delimited,
    *,
};

use std::collections::VecDeque;

fn parse_crate_ident(input: &str) -> IResult<&str, &str> {
    delimited(tag("["), bytes::complete::take(1_usize), tag("]"))(input)
}

fn create_stack(input: &str) -> IResult<&str, VecDeque<&str>> {
    separated_list0(tag(" "), parse_crate_ident)(input).map(|c| (c.0, c.1.into()))
}

pub fn create_queues(input: &str) -> IResult<&str, Vec<VecDeque<&str>>> {
    separated_list0(tag("\n"), create_stack)(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_ident() {
        let input = "[A] [B]";
        let crate_1 = parse_crate_ident(input);
        let input = "[B]";
        let crate_2 = parse_crate_ident(input);
        assert_eq!(crate_1, Ok((" [B]", "A")));
        assert_eq!(crate_2, Ok(("", "B")));
    }

    #[test]
    fn test_stack() {
        let input = "[A] [B] [C]\n[D] [E] [F]";
        assert_eq!(
            create_stack(input),
            Ok(("\n[D] [E] [F]", VecDeque::from(["A", "B", "C"])))
        );
    }

    #[test]
    fn test_queues() {
        let input = "[A] [B] [C]\n[D] [E] [F]";
        let vec = Vec::from([
            VecDeque::from(["A", "B", "C"]),
            VecDeque::from(["D", "E", "F"]),
        ]);

        assert_eq!(create_queues(input), Ok(("", vec)));
    }
}
