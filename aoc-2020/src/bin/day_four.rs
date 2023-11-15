use anyhow::Result;
use aoc_2020::parser_d4::parse_passports;
use puzzle_input::get_puzzle;

fn part_one_solve(input: &str) -> Result<i32> {
    let (_, passports) = parse_passports(input).unwrap();

    let mut counter = 0;
    let valid_field = ["ecl", "pid", "eyr", "hcl", "byr", "iyr", "hgt"];
    for passport in passports.iter() {
        let num_fields = passport
            .keys()
            .filter(|field| valid_field.contains(field))
            .count();
        if num_fields == valid_field.len() {
            counter += 1;
        }
    }

    Ok(counter)
}

fn part_two_solve(input: &str) -> Result<i32> {
    let (_, passports) = parse_passports(input).unwrap();
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2020, 4)?;
    let part_one = part_one_solve(&puzzle)?;
    println!("Part One: {part_one}");
    let part_two = part_two_solve(&puzzle)?;
    println!("Part Two: {part_two}");

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let puzzle = String::from("ecl:gry pid:860033327 eyr:2020 hcl:#fffffd\nbyr:1937 iyr:2017 cid:147 hgt:183cm\n\niyr:2013 ecl:amb cid:350 eyr:2023 pid:028048884\nhcl:#cfa07d byr:1929\n\nhcl:#ae17e1 iyr:2013\neyr:2024\necl:brn pid:760753108 byr:1931\nhgt:179cm\n\nhcl:#cfa07d eyr:2025 pid:166559648\niyr:2011 ecl:brn hgt:59in");

        assert_eq!(part_one_solve(&puzzle).unwrap(), 2);
    }

    fn test_part_two() {
        let invalid = String::from("eyr:1972 cid:100\nhcl:#18171d ecl:amb hgt:170 pid:186cm iyr:2018 byr:1926\n\niyr:2019\nhcl:#602927 eyr:1967 hgt:170cm\necl:grn pid:012533040 byr:1946\n\nhcl:dab227 iyr:2012\necl:brn hgt:182cm pid:021572410 eyr:2020 byr:1992 cid:277\n\nhgt:59cm ecl:zzz\neyr:2038 hcl:74454a iyr:2023\npid:3556412378 byr:2007");

        assert_eq!(part_two_solve(&invalid).unwrap(), 0);

        let valid = String::from("pid:087499704 hgt:74in ecl:grn iyr:2012 eyr:2030 byr:1980\nhcl:#623a2f\n\neyr:2029 ecl:blu cid:129 byr:1989\niyr:2014 pid:896056539 hcl:#a97842 hgt:165cm\n\nhcl:#888785\nhgt:164cm byr:2001 iyr:2015 cid:88\npid:545766238 ecl:hzl\neyr:2022\n\niyr:2010 hgt:158cm hcl:#b6652a ecl:blu byr:1944 eyr:2021 pid:093154719");

        assert_eq!(part_two_solve(&valid).unwrap(), 4);
    }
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
