use anyhow::Result;
use puzzle_input::get_puzzle;

const X_MOV: usize = 3;
const Y_MOV: usize = 1;

/*
* Compute size of matrix, rows * cols
*
* To do this in single for loop we consider the range [0, rows*cols]
* row = i / cols
* col = i % cols
* After
*/
fn main() -> Result<()> {
    let puzzle = get_puzzle(2020, 3)?;
    let map = puzzle
        .lines()
        .map(|line| line.chars().collect())
        .collect::<Vec<Vec<char>>>();

    let x = map[0].len();
    let y = map.len();

    println!("{},{}", x, y);

    let map_size = y * x;
    let mut x_pos;
    let mut y_pos;
    for mut idx in 0..map_size {
        if idx != 0 {
            idx += (idx + 3) * (x)
        }

        x_pos = idx / x;
        y_pos = idx % x;

        let character = map[x_pos][y_pos];
        if (character == '#') {
            println!("Current 2d array index ({},{})", x_pos, y_pos);
        }
    }
    println!("rows: {}, cols: {}\nWorld map size: {}", x, y, x * y);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {}

    #[test]
    fn test_part_two() {}
}
