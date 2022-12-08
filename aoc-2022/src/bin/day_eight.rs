use anyhow::Result;
use puzzle_input::get_puzzle;

// Top Tree forest[row - 1][col]
// Bottom Tree forest[row + 1][col]
// Left Tree forest[row][col - 1]
// Right Tree forest[row][col + 1]

type Forest = Vec<TreeLine>;
type TreeLine = Vec<u32>;

fn is_visible(tree: u32, forest: &Forest, x: usize, y: usize) -> bool {
    return false;
}

fn part_one(input: &str) -> usize {
    let forest: Forest = input
        .lines()
        .map(|l| {
            l.chars()
                .filter(|c| c.is_whitespace())
                .map(|c| c.to_digit(10).unwrap())
                .collect::<TreeLine>()
        })
        .collect();

    let mut visible_trees = 0;
    for row in 0..forest.len() {
        if row == 0 || forest.len() - 1 == row {
            visible_trees += forest.len();
            continue;
        }

        for col in 0..forest[row].len() {
            if col == 0 || forest[row].len() - 1 == col {
                visible_trees += 1;
                continue;
            }
            println!("{}", forest[row][col]);

            if is_visible(forest[row][col], &forest, row, col) {
                visible_trees += 1;
            }
        }
    }

    println!("{}", visible_trees);

    return visible_trees;
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 8)?;
    part_one(&puzzle);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_visible() {
        let input = "30373
                     25512
                     65332
                     33549
                     35390";

        assert_eq!(part_one(input), 21);
    }
}
