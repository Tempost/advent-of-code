use anyhow::Result;
use puzzle_input::get_puzzle;

fn calc_priority(item: char) -> usize {
    match item.is_uppercase() {
        true => (item as usize) - 38,
        false => (item as usize) - 96,
    }
}

fn find_matching_item(line: &str) -> char {
    let (p_one, p_two) = line.split_at(line.len() / 2);
    return p_one.chars().find(|c| p_two.contains(*c)).unwrap();
}

fn find_matching_from_window(x: &[&str]) -> char {
    x[0].chars()
        .find(|c| x[1].contains(*c) && x[2].contains(*c))
        .unwrap()
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 3)?;
    let result_p1: usize = puzzle
        .lines()
        .map(find_matching_item)
        .map(calc_priority)
        .sum();

    // Windows takes the next N values from current index
    // the next index is the next value in the list
    // NOT the value from end of window
    // So we use chunks :)
    let result_p2: usize = puzzle
        .split_whitespace()
        .collect::<Vec<&str>>()
        .chunks(3)
        .map(find_matching_from_window)
        .map(calc_priority)
        .sum();

    println!("Part one: {}", result_p1);
    println!("Part two: {}", result_p2);

    Ok(())
}
