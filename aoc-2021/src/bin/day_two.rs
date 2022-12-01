use anyhow::Result;
use puzzle_input::get_puzzle;

#[derive(Debug)]
struct Submarine {
    sub_commands: Vec<SubCommands>,
    h_pos: i32,
    depth: i32,
    aim: i32,
}

#[derive(Debug, Clone, Copy)]
struct SubCommands(Directions, i32);

#[derive(Debug, Clone, Copy)]
enum Directions {
    Forward,
    Down,
    Up,
}

impl Submarine {
    fn new(puzzle_input: String) -> Self {
        Self {
            sub_commands: Self::parse_commands(puzzle_input),
            h_pos: 0,
            depth: 0,
            aim: 0,
        }
    }

    fn reset(&mut self) {
        self.h_pos = 0;
        self.depth = 0;
        self.aim = 0;
    }

    fn parse_commands(puzzle_input: String) -> Vec<SubCommands> {
        puzzle_input
            .split_inclusive('\n')
            .map(|direction| {
                let mut split = direction.split_ascii_whitespace();
                SubCommands(
                    match split.next().unwrap() {
                        "forward" => Directions::Forward,
                        "down" => Directions::Down,
                        "up" => Directions::Up,
                        _ => panic!("Incorrect direction"),
                    },
                    split.next().unwrap().parse().unwrap(),
                )
            })
            .collect()
    }

    fn consume_basic_commands(&mut self) {
        for command in self.sub_commands.iter() {
            match command.0 {
                Directions::Forward => self.h_pos += command.1,
                Directions::Down => self.depth += command.1,
                Directions::Up => self.depth -= command.1,
            }
        }
    }

    fn consume_adv_commands(&mut self) {
        for command in self.sub_commands.iter() {
            match command.0 {
                Directions::Forward => {
                    self.h_pos += command.1;
                    self.depth += self.aim * command.1
                },
                Directions::Down => self.aim += command.1,
                Directions::Up => self.aim -= command.1,
            }
        }
    }

    fn calc_total_depth(&self) -> i32 {
        self.h_pos * self.depth
    }
}

fn main() -> Result<()> {
    let puzzle = get_puzzle(2021, 2)?;
    let mut submarine = Submarine::new(puzzle);
    submarine.consume_basic_commands();

    println!("h_pos: {}, depth: {}", submarine.h_pos, submarine.depth);
    println!("Part one result {}", submarine.calc_total_depth());

    submarine.reset();

    submarine.consume_adv_commands();
    println!("h_pos: {}, depth: {}", submarine.h_pos, submarine.depth);
    println!("Part two result {}", submarine.calc_total_depth());

    submarine.reset();
    Ok(())
}
