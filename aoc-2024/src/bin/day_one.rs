use anyhow::Result;
use puzzle_input::get_puzzle;

fn main() -> Result<()> {
    let puzzle = get_puzzle(2024, 1)?;
    let mut vec_one: Vec<i32> = Vec::new();
    let mut vec_two: Vec<i32> = Vec::new();

    puzzle.lines().for_each(|line| {
        let mut seq = line.split_whitespace();

        vec_one.push(seq.next().unwrap().parse::<i32>().unwrap());
        vec_two.push(seq.next().unwrap().parse::<i32>().unwrap());
    });

    vec_one.sort();
    vec_two.sort();

    let output: i32 = vec_one
        .iter()
        .zip(vec_two.iter())
        .map(|(left, right)| {
            if right > left {
                right - left
            } else {
                left - right
            }
        })
        .sum();

    println!("Part 1: {:?}", output);

    let output: i32 = vec_one
        .iter()
        .zip(vec_two.iter())
        .map(|(left, _)| {
            let mut sim_score = 0;
            if vec_two.contains(left) {
                for num in &vec_two {
                    if num.eq(left) {
                        sim_score += 1;
                    }
                }
            }

            return left * sim_score;
        })
        .sum();

    println!("Part 2: {:?}", output);

    Ok(())
}
