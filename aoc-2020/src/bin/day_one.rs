use anyhow::Result;
use puzzle_input::get_puzzle;

fn two_number_solve(report: &[i32]) -> Result<i32, anyhow::Error> {
    for i in report.iter() {
        for j in report.iter() {
            let sum = i + j;
            if sum == 2020 {
                return Ok(i * j);
            }
        }
    }

    Ok(0)
}

fn three_number_solve(report: &[i32]) -> Result<i32, anyhow::Error> {
    for i in report.iter() {
        for j in report.iter() {
            for k in report.iter() {
                let sum = i + j + k;
                if sum == 2020 {
                    return Ok(i * j * k);
                }
            }
        }
    }

    Ok(0)
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2020, 1)?;
    let report = puzzle
        .split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Vec<i32>>();

    let awnser = two_number_solve(&report);

    println!("Part one: {}", awnser.unwrap());

    let awnser = three_number_solve(&report);
    println!("Part two: {}", awnser.unwrap());

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let report = vec![1721, 979, 366, 299, 675, 1456];

        let awnser = two_number_solve(&report);

        assert_eq!(awnser.unwrap(), 514579);
    }

    #[test]
    fn test_part_two() {
        let report = vec![1721, 979, 366, 299, 675, 1456];

        let awnser = three_number_solve(&report);
        assert_eq!(awnser.unwrap(), 241861950);
    }
}
