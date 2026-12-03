#![warn(clippy::pedantic)]
//! Day 03
//!
//! There is a forest. That has artificial and natural parts.
//!
//! The forest is represented as a grid of trees (`#`) and ground (`.`).
//!
//! All square tree arrangements should get detected.

use std::{path::Path, str::FromStr};

use anyhow::Context;

type X = usize;
type Y = usize;

fn main() {
    let s = get_input("input");
    let map = Map::from_str(&s).unwrap();

    let square_count = map.count_squares();
    println!("Square count: {square_count}");
}

#[derive(Debug)]
struct Map {
    map: Vec<Cell>,
    width: usize,
    height: usize,
}

impl Map {
    pub fn iter(&self) -> impl Iterator<Item = (Cell, X, Y)> {
        self.map
            .iter()
            .enumerate()
            .map(|(i, &c)| (c, i % self.width, i / self.width))
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get_index(&self, index: usize) -> Option<(Cell, X, Y)> {
        let cell = *self.map.get(index)?;
        let (x, y) = self.coordinates(index)?;

        Some((cell, x, y))
    }

    pub fn get(&self, x: X, y: Y) -> Option<Cell> {
        let index = self.index(x, y)?;
        self.map.get(index).cloned()
    }

    pub fn count_squares(&self) -> usize {
        let mut count: usize = 0;
        for (cell, l_x, u_y) in self.iter() {
            // Find a left upper tree.
            if cell != Cell::Tree {
                continue;
            }

            let mut r_x = l_x;
            while r_x != self.width - 1 {
                // Find a right upper tree.
                r_x += 1;
                if self.get(r_x, u_y) != Some(Cell::Tree) {
                    continue;
                }

                // Square side length from right and left upper trees.
                let side = r_x - l_x;

                // Left lower tree check.
                if self.get(l_x, u_y + side) != Some(Cell::Tree) {
                    continue;
                }
                // Right lower tree check.
                if self.get(r_x, u_y + side) != Some(Cell::Tree) {
                    continue;
                }

                // TREE!!1!
                count += 1;
            }
        }

        count
    }

    fn index(&self, x: X, y: Y) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }

        Some(y * self.width + x)
    }

    fn coordinates(&self, index: usize) -> Option<(X, Y)> {
        if index >= self.map.len() {
            return None;
        }

        Some((index % self.width, index / self.width))
    }
}

impl FromStr for Map {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s.lines().next().context("Empty")?.len();
        let height = s.lines().count();
        if s.lines().find(|s| s.len() != width).is_some() {
            return Err(anyhow::anyhow!("Non square input"));
        }

        let map: Vec<Cell> = s
            .lines()
            .flat_map(str::chars)
            .map(|c| Cell::try_from(c))
            .collect::<Result<Vec<Cell>, anyhow::Error>>()?;

        Ok(Self { map, width, height })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Cell {
    Ground,
    Tree,
}

impl TryFrom<char> for Cell {
    type Error = anyhow::Error;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            _ => Err(anyhow::anyhow!("Invalid char: {c}")),
        }
    }
}

fn get_input<P>(path: P) -> String
where
    P: AsRef<Path>,
{
    std::fs::read_to_string(path).unwrap().trim().to_owned()
}
