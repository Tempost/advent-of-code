use anyhow::Result;
use aoc_2020::parser_d2::{parse_entries, PasswordRecord};
use puzzle_input::get_puzzle;

fn valid_password(entry: &PasswordRecord) -> Result<bool> {
    if !entry.password.contains(entry.policy.requirement) {
        return Ok(false);
    }

    let num = entry
        .password
        .chars()
        .filter(|c| c == &entry.policy.requirement)
        .collect::<Vec<char>>()
        .len();

    if (entry.policy.max >= num) && (num >= entry.policy.min) {
        return Ok(true);
    }

    Ok(false)
}

fn part_one_solve(input: &str) -> Result<i32> {
    let (_leftover, entries) = parse_entries(input).unwrap();

    let mut valid_passwords = 0;
    for entry in entries.iter() {
        if valid_password(entry).unwrap() {
            valid_passwords += 1;
        }
    }

    Ok(valid_passwords)
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2020, 2)?;
    let awnser = part_one_solve(&puzzle);
    println!("Part one: {}", awnser.unwrap());

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = String::from("1-3 a: abcde\n1-3 b: cdefg\n2-9 c: ccccccccc\n");
        let awnser = part_one_solve(&input);

        assert_eq!(awnser.unwrap(), 2);
    }

    #[test]
    fn test_part_two() {
        let input = String::from("1-3 a: abcde\n1-3 b: cdefg\n2-9 c: ccccccccc\n");
        let awnser = part_one_solve(&input);

        assert_eq!(awnser.unwrap(), 2);
    }
}
