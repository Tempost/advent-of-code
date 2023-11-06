use anyhow::Result;
use aoc_2020::parser_d2::{parse_entries, PasswordRecord};
use puzzle_input::get_puzzle;

fn part_one_solve(entries: &[PasswordRecord]) -> Result<i32> {
    let mut valid_passwords = 0;
    for entry in entries.iter() {
        if !entry.password.contains(entry.policy.req_three) {
            continue;
        }

        let num = entry
            .password
            .chars()
            .filter(|c| c == &entry.policy.req_three)
            .collect::<Vec<char>>()
            .len();

        if (entry.policy.req_two >= num) && (num >= entry.policy.req_one) {
            valid_passwords += 1;
        }
    }

    Ok(valid_passwords)
}

fn part_two_solve(entries: &[PasswordRecord]) -> Result<i32> {
    let mut valid_passwords = 0;
    for entry in entries.iter() {
        if !entry.password.contains(entry.policy.req_three) {
            continue;
        }

        let matches = entry.password.match_indices(entry.policy.req_three);
        let count = matches
            .filter(|(idx, _letter)| {
                idx + 1 == entry.policy.req_one || idx + 1 == entry.policy.req_two
            })
            .collect::<Vec<(usize, &str)>>();

        if count.len() == 1 {
            valid_passwords += 1;
        }
    }

    Ok(valid_passwords)
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2020, 2)?;
    let (_leftover, entries) = parse_entries(&puzzle).unwrap();
    let awnser = part_one_solve(&entries);
    println!("Part one: {}", awnser.unwrap());

    let awnser = part_two_solve(&entries);
    println!("Part two: {}", awnser.unwrap());

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let puzzle = String::from("1-3 a: abcde\n1-3 b: cdefg\n2-9 c: ccccccccc\n");
        let (_leftover, entries) = parse_entries(&puzzle).unwrap();
        let awnser = part_one_solve(&entries);

        assert_eq!(awnser.unwrap(), 2);
    }

    #[test]
    fn test_part_two() {
        let puzzle = String::from("1-3 a: abcde\n1-3 b: cdefg\n2-9 c: ccccccccc\n");
        let (_leftover, entries) = parse_entries(&puzzle).unwrap();
        let awnser = part_two_solve(&entries);

        assert_eq!(awnser.unwrap(), 1);
    }
}
