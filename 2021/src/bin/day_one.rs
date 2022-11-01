use anyhow::Result;
use aoc_2021::get_puzzle;

fn main() -> Result<()> {
    let sonar_readings: Vec<i32> = get_puzzle(2021, 1)?
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let results = sonar_readings[..]
        .iter()
        .zip(sonar_readings[1..].iter())
        .filter(|(prev, next)| prev < next)
        .count();
    println!("{} times measurements increased.", results);

    Ok(())
}
