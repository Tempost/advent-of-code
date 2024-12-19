use anyhow::Result;
use puzzle_input::get_puzzle;

fn main() -> Result<()> {
    let puzzle = get_puzzle(2024, 2)?;

    println!("{}", puzzle);
    Ok(())
}
