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

use std::{
    collections::{HashMap, VecDeque},
    fs,
    path::Path,
};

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
    )
}

#[derive(Debug)]
struct Robot {
    program: VecDeque<Instruction>,
    inner: RobotInner,
}

impl Robot {
    pub fn new(program: VecDeque<Instruction>) -> Self {
        Self {
            program,
            inner: RobotInner::default(),
        }
    }

    pub const fn distance_traveled(&self) -> usize {
        self.inner.distance_traveled()
    }
}

impl Run for Robot {
    fn run(&mut self) {
        while !self.program.is_empty() {
            let instruction = self.program.pop_front().expect("Must be `Some`");
            self.inner.execute(instruction);
        }
    }
}

#[derive(Debug)]
struct ReorderRobot {
    program: HashMap<Instruction, usize>,
    inner: RobotInner,
}

impl ReorderRobot {
    pub fn new(program: VecDeque<Instruction>) -> Self {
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

    fn max_distance(&mut self) -> Option<Instruction> {
        let mut instruction = self.inner.current_waypoint();
        let beginning = self.inner.current_waypoint();
        loop {
            if let Some(count) = self.program.get_mut(&instruction)
                && *count > 0
            {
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

impl Run for ReorderRobot {
    fn run(&mut self) {
        while let Some(instruction) = self.max_distance() {
            self.inner.execute(instruction);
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

trait Run {
    fn run(&mut self);
}

fn get_program<P>(path: P) -> VecDeque<Instruction>
where
    P: AsRef<Path>,
{
    let s = fs::read_to_string(path).unwrap();
    Instruction::from_string(&s)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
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

    pub fn from_string(s: &str) -> VecDeque<Instruction> {
        s.trim()
            .chars()
            .map(|c| Self::try_from(c).expect(&format!("Invalid char: {}", c)))
            .collect()
    }

    pub const fn next(self) -> Self {
        self.step(1)
    }

    pub const fn previous(self) -> Self {
        self.step(-1)
    }

    const fn step(self, delta: isize) -> Self {
        let n = Self::ALL.len() as isize;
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

#[cfg(test)]
mod test {
    use crate::{Color, Robot, Run};

    #[test]
    fn instruction() {
        let string = "roygbv";
        let instructions = Color::from_string(string);
        for (c, instr) in string.chars().zip(instructions) {
            assert_eq!(c, instr.into())
        }
    }

    #[test]
    fn robot() {
        let program = Color::from_string("obbvb"); // Example program from AoC
        let mut robot = Robot::new(program);
        robot.run();

        assert_eq!(robot.distance_traveled(), 16); // Solution from AoC
    }
}
