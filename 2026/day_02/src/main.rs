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

use std::{collections::VecDeque, fs, path::Path};

fn main() {
    let program = get_program("input");
    let mut robot = Robot::new(program);
    robot.run();

    println!("Robot distance traveled: {}", robot.distance_traveled());
}

#[derive(Debug, Default)]
struct Robot {
    program: VecDeque<Color>,
    current_waypoint: Color,
    distance_traveled: usize,
}

impl Robot {
    pub fn new(program: VecDeque<Color>) -> Self {
        Self {
            program,
            current_waypoint: Color::default(),
            distance_traveled: 0,
        }
    }

    pub fn run(&mut self) {
        while !self.program.is_empty() {
            let instruction = self.program.pop_front().expect("Must be `Some`");
            loop {
                self.next_waypoint();

                if self.current_waypoint == instruction {
                    break;
                }
            }
        }
    }

    pub fn distance_traveled(&self) -> usize {
        self.distance_traveled
    }

    fn next_waypoint(&mut self) {
        self.current_waypoint = self.current_waypoint.next();
        self.distance_traveled += 1;
    }
}

fn get_program<P>(path: P) -> VecDeque<Color>
where
    P: AsRef<Path>,
{
    let s = fs::read_to_string(path).unwrap();
    Color::from_string(&s)
}

#[derive(Debug, Default, PartialEq, Eq)]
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
    pub fn from_string(s: &str) -> VecDeque<Self> {
        s.trim()
            .chars()
            .map(|c| Self::try_from(c).expect(&format!("Invalid char: {}", c)))
            .collect()
    }

    pub fn next(&self) -> Self {
        match self {
            &Color::Red => Color::Orange,
            &Color::Orange => Color::Yellow,
            &Color::Yellow => Color::Green,
            &Color::Green => Color::Blue,
            &Color::Blue => Color::Violet,
            &Color::Violet => Color::Red,
        }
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
    use crate::{Color, Robot};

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
