use anyhow::Result;
use puzzle_input::get_puzzle;

type Point = (usize, usize);
type HeightMap = Vec<Vec<i32>>;

#[derive(Debug)]
struct Mountain {
    start: Point,
    peak: Point,
    map: HeightMap,
}

// Go Through and get start idx indicated by S
// Search Top, Left, Right, Bottom for height increase and set current loc
// to that point
fn find_path(mountain: Mountain) -> i32 {
    let mut curr_loc = mountain.start;

    while curr_loc != mountain.peak {
        let top = mountain.map[curr_loc.0 - 1][curr_loc.1];
        let bottom = mountain.map[curr_loc.0 + 1][curr_loc.1];
        let left = mountain.map[curr_loc.0][curr_loc.1 - 1];
        let right = mountain.map[curr_loc.0][curr_loc.1 + 1];
    }

    return 1;
}

fn to_heightmap(puzzle: &str) -> Mountain {
    let mut start: Point = (0, 0);
    let mut peak: Point = (0, 0);
    let map = puzzle
        .lines()
        .enumerate()
        .map(|(row, l)| {
            l.chars()
                .enumerate()
                .map(|(col, c)| {
                    if c == 'S' {
                        start = (row, col);
                    }

                    if c == 'E' {
                        peak = (row, col);
                    }

                    return c as i32;
                })
                .collect::<Vec<i32>>()
        })
        .collect();

    return Mountain { start, peak, map };
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2022, 12)?;
    let height_map = to_heightmap(&puzzle);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_path_finding() {
        let puzzle = "Sabqponm\nabcryxxl\naccszExk\nacctuvwj\nabdefghi";
        let height_map = to_heightmap(puzzle);

        assert_eq!(find_path(height_map), 31);
    }
}
