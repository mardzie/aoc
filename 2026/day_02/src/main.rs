//! Day 2
//!
//! A robot follows a series of colorful waypoints.
//!
//! **red** (r), **orange** (o), **yellow** (y), **green** (g), **blue** (b), **violet** (v)
//!
//! The waypoints repeat in the following order: `roygbvroygbvroygbv...`
//! The robot starts at **red**.
//!
//! The robot has a program (puzzle input) which tells the robot the color of the waypoint it should go next.
//! The robot can only move forward on the waypoint array.
//! The robot counts how many waypoints it moved over (distance).
//!
//! --- Part 2 ---
//!
//! The robot now should reorder the programs instructions to travel the furthest distance.

use std::{collections::HashMap, fs, path::Path};

type Waypoint = Color;
type Instruction = Color;

fn main() {
    let program = get_program("input");
    let mut robot = Robot::new(program.clone());
    robot.run();
    println!("Robot distance traveled: {}", robot.distance_traveled());

    let mut reorder_robot = ReorderRobot::new(program);
    reorder_robot.run();
    println!(
        "Reorder robot distance traveled: {}",
        reorder_robot.distance_traveled()
    );
}

// Part 1
#[derive(Debug)]
struct Robot {
    program: Vec<Instruction>,
    inner: RobotInner,
}

impl Robot {
    pub fn new(program: Vec<Instruction>) -> Self {
        Self {
            program,
            inner: RobotInner::default(),
        }
    }

    pub const fn distance_traveled(&self) -> usize {
        self.inner.distance_traveled()
    }

    pub fn run(&mut self) {
        for instruction in self.program.iter() {
            self.inner.execute(*instruction);
        }
    }
}

// Part 2
#[derive(Debug)]
struct ReorderRobot {
    program: HashMap<Instruction, usize>,
    inner: RobotInner,
}

impl ReorderRobot {
    pub fn new(program: Vec<Instruction>) -> Self {
        let mut hash_map = HashMap::with_capacity(Instruction::COUNT);
        for instruction in program.into_iter() {
            *hash_map.entry(instruction).or_insert(0) += 1;
        }

        Self {
            program: hash_map,
            inner: RobotInner::default(),
        }
    }

    pub fn distance_traveled(&self) -> usize {
        self.inner.distance_traveled()
    }

    pub fn run(&mut self) {
        while let Some(instruction) = self.take_next() {
            self.inner.execute(instruction);
        }
    }

    fn take_next(&mut self) -> Option<Instruction> {
        let mut instruction = self.inner.current_waypoint();
        let beginning = self.inner.current_waypoint();
        loop {
            if let Some(count) = self.program.get_mut(&instruction) {
                *count -= 1;
                if *count == 0 {
                    self.program.remove(&instruction);
                }
                return Some(instruction);
            }

            instruction = instruction.previous();

            if instruction == beginning {
                return None;
            }
        }
    }
}

#[derive(Debug, Default)]
struct RobotInner {
    current_waypoint: Waypoint,
    distance_traveled: usize,
}

impl RobotInner {
    pub fn execute(&mut self, instruction: Instruction) {
        loop {
            self.current_waypoint = self.current_waypoint.next();
            self.distance_traveled += 1;

            if self.current_waypoint == instruction {
                break;
            }
        }
    }

    pub const fn current_waypoint(&self) -> Waypoint {
        self.current_waypoint
    }

    pub const fn distance_traveled(&self) -> usize {
        self.distance_traveled
    }
}

fn get_program<P>(path: P) -> Vec<Instruction>
where
    P: AsRef<Path>,
{
    let s = fs::read_to_string(path).unwrap();
    parse_program(&s)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Color {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    pub const ALL: [Color; 6] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];
    pub const COUNT: usize = Self::ALL.len();

    pub const fn next(self) -> Self {
        self.step(1)
    }

    pub const fn previous(self) -> Self {
        self.step(-1)
    }

    pub const fn step(self, delta: isize) -> Self {
        let n = Self::COUNT as isize;
        Self::ALL[(self as isize + delta).rem_euclid(n) as usize]
    }
}

impl From<Color> for char {
    fn from(instruction: Color) -> Self {
        match instruction {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }
}

impl TryFrom<char> for Color {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c.to_ascii_lowercase() {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(c),
        }
    }
}

fn parse_program(s: &str) -> Vec<Instruction> {
    s.trim()
        .chars()
        .map(|c| Instruction::try_from(c).unwrap_or_else(|e| panic!("Invalid char: {e}")))
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn instruction() {
        let string = "roygbv";
        let instructions = parse_program(string);
        for (c, instr) in string.chars().zip(instructions) {
            assert_eq!(c, instr.into())
        }
    }

    #[test]
    fn robot() {
        let program = parse_program("obbvb"); // Example program from AoC
        let mut robot = Robot::new(program);
        robot.run();

        assert_eq!(robot.distance_traveled(), 16); // Solution from AoC
    }
}
