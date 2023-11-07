use anyhow::Result;
use puzzle_input::get_puzzle;

fn solve(map: &Vec<Vec<char>>, slope: (usize, usize)) -> Result<i32> {
    let mut x_pos = 0;
    let mut y_pos = 0;
    let mut num_of_trees = 0;
    while y_pos < map.len() {
        if map[y_pos][x_pos] == '#' {
            num_of_trees += 1;
        }

        x_pos = (x_pos + slope.0) % map[0].len();
        y_pos += slope.1;
    }

    Ok(num_of_trees)
}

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

    let trees = solve(&map, (3, 1));
    println!("Hit this many trees in part one: {}", trees.unwrap());

    let slopes = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)];

    let trees_on_slopes: i32 = slopes
        .iter()
        .map(|slope| solve(&map, *slope).unwrap())
        .product();

    println!("Hit this many trees on all slopes: {}", trees_on_slopes);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let puzzle = String::from(
            "..##.......\n#...#...#..\n.#....#..#.\n..#.#...#.#\n.#...##..#.\n..#.##.....\n.#.#.#....#\n.#........#\n#.##...#...\n#...##....#\n.#..#...#.#",
        );

        let map = puzzle
            .lines()
            .map(|line| line.chars().collect())
            .collect::<Vec<Vec<char>>>();

        let trees = solve(&map, (3, 1));
        assert_eq!(trees.unwrap(), 7);
    }

    #[test]
    fn test_part_two() {
        let puzzle = String::from(
            "..##.......\n#...#...#..\n.#....#..#.\n..#.#...#.#\n.#...##..#.\n..#.##.....\n.#.#.#....#\n.#........#\n#.##...#...\n#...##....#\n.#..#...#.#",
        );

        let map = puzzle
            .lines()
            .map(|line| line.chars().collect())
            .collect::<Vec<Vec<char>>>();

        let slopes = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)];

        let trees_on_slopes: i32 = slopes
            .iter()
            .map(|slope| solve(&map, *slope).unwrap())
            .product();

        assert_eq!(trees_on_slopes, 336);
    }
}
