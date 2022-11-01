use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {}

#[allow(dead_code)]
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path> + std::fmt::Display,
{
    let file = match File::open(&filename) {
        Err(why) => panic!("Failed to open {}: {}", filename, why),
        Ok(file) => file,
    };

    Ok(io::BufReader::new(file).lines())
}

#[allow(dead_code)]
fn sonar_sweep_p1(filename: &str) {
    if let Ok(readings) = read_lines(filename) {
        let peekable = readings.peekable();
    }
}

// fn sonar_sweep_p2(mut readings: &io::Lines<io::BufReader<File>>) {}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day_one() {
        sonar_sweep_p1("day_1.txt")
    }
}
