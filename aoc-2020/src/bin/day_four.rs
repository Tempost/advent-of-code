use anyhow::Result;
use puzzle_input::get_puzzle;

fn main() -> Result<()> {
    let puzzle = get_puzzle(2020, 4)?;
    println!("{}", puzzle);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {}
    fn test_part_two() {}
}
