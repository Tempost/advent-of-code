use std::{collections::HashSet, iter::Enumerate, slice::Windows, str::Chars};

use anyhow::Result;
use puzzle_input::get_puzzle;

// Start of packet marker -> Sequence of four different chars
// Find the first start-of-packet marker
// Count characters processed until marker hit
//
// Take window of four chars

fn find_marker(chars: Chars) -> Option<usize> {
    let vec_of_chars = chars.collect::<Vec<char>>();
    let windows = vec_of_chars.windows(4).enumerate();
    for (idx, c_win) in windows {
        let unique = c_win.iter().collect::<HashSet<_>>();
        if unique.len() == 4 {
            dbg!(c_win);
            return Some(idx + (c_win.len()));
        }
    }

    None
}

fn find_message(chars: Chars) -> Option<usize> {
    let vec_of_chars = chars.collect::<Vec<char>>();
    let windows = vec_of_chars.windows(14).enumerate();
    for (idx, c_win) in windows {
        dbg!(c_win);
        let unique = c_win.iter().collect::<HashSet<_>>();
        if unique.len() == 14 {
            dbg!(c_win);
            return Some(idx + (c_win.len()));
        }
    }

    None
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 6)?;

    let result_p1 = find_marker(puzzle.chars()).unwrap();
    println!("Part one: {}", result_p1);

    let result_p2 = find_message(puzzle.chars()).unwrap();
    println!("Part two: {}", result_p2);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = "bvwbjplbgvbhsrlpgdmjqwftvncz".chars();

        assert_eq!(find_marker(input).unwrap(), 5);

        let input = "nppdvjthqldpwncqszvftbrmjlhg".chars();

        assert_eq!(find_marker(input).unwrap(), 6);

        let input = "nznrnfrfntjfmvfwmzdfjlvtqnbhcprsg".chars();

        assert_eq!(find_marker(input).unwrap(), 10);

        let input = "zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw".chars();

        assert_eq!(find_marker(input).unwrap(), 11);
    }

    #[test]
    fn test_part_two() {
        let input = "mjqjpqmgbljsphdztnvjfqwrcgsmlb".chars();

        assert_eq!(find_message(input).unwrap(), 19);

        let input = "bvwbjplbgvbhsrlpgdmjqwftvncz".chars();

        assert_eq!(find_message(input).unwrap(), 23);

        let input = "nppdvjthqldpwncqszvftbrmjlhg".chars();

        assert_eq!(find_message(input).unwrap(), 23);

        let input = "nznrnfrfntjfmvfwmzdfjlvtqnbhcprsg".chars();

        assert_eq!(find_message(input).unwrap(), 29);

        let input = "zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw".chars();

        assert_eq!(find_message(input).unwrap(), 26);
    }
}
