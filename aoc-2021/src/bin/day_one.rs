use anyhow::Result;
use puzzle_input::get_puzzle;

fn main() -> Result<()> {
    let sonar_readings: Vec<i32> = get_puzzle(2021, 1)?
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let results_p1 = sonar_readings[..]
        .iter()
        .zip(sonar_readings[1..].iter())
        .filter(|(prev, next)| prev < next)
        .count();
    println!("Times measurements increased: {}", results_p1);

    let window_sum: Vec<i32> = sonar_readings[..]
        .iter()
        .zip(sonar_readings[1..].iter())
        .zip(sonar_readings[2..].iter())
        .map(|((x, y), z)| (x + y + z))
        .collect();

    let results_p2 = window_sum[..]
        .iter()
        .zip(window_sum[1..].iter())
        .filter(|(prev, next)| prev < next)
        .count();
    println!("Times measurements increased: {}", results_p2);

    Ok(())
}
