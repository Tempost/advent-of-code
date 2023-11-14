use anyhow::Result;
use aoc_2020::parser_d4::parse_passports;
use puzzle_input::get_puzzle;

fn part_one_solve(input: &str) -> Result<()> {
    let (input, test) = parse_passports(input).unwrap();
    for item in test {
        println!("{:#?}", item)
    }
    Ok(())
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2020, 4)?;
    part_one_solve(&puzzle);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {}
    fn test_part_two() {}
}

/*
*
* Passport data is validated in batch files (your puzzle input).
* Each passport is represented as a sequence of key:value pairs separated by spaces or newlines.
* Passports are separated by blank lines.
*
* Here is an example batch file containing four passports:
*
* **************************************************
* * ecl:gry pid:860033327 eyr:2020 hcl:#fffffd
* * byr:1937 iyr:2017 cid:147 hgt:183cm
* *
* * iyr:2013 ecl:amb cid:350 eyr:2023 pid:028048884
* * hcl:#cfa07d byr:1929
* *
* * hcl:#ae17e1 iyr:2013
* * eyr:2024
* * ecl:brn pid:760753108 byr:1931
* * hgt:179cm
* *
* * hcl:#cfa07d eyr:2025 pid:166559648
* * iyr:2011 ecl:brn hgt:59in
* ***************************************************
*
* The first passport is valid - all eight fields are present.
* The second passport is invalid - it is missing hgt (the Height field).
*
* The third passport is interesting; the only missing field is cid,
* so it looks like data from North Pole Credentials, not a passport at all!
* Surely, nobody would mind if you made the system temporarily ignore missing cid fields.
* Treat this "passport" as valid.
*
* The fourth passport is missing two fields, cid and byr.
* Missing cid is fine, but missing any other field is not, so this passport is invalid.
*
* According to the above rules, your improved system would report 2 valid passports.
*
* Count the number of valid passports - those that have all required fields.
* Treat cid as optional. In your batch file, how many passports are valid?
*
*/
