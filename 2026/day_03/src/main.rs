#![warn(clippy::pedantic)]
//! Day 03
//!
//! There is a forest. That has artificial and natural parts.
//!
//! The forest is represented as a grid of trees (`#`) and ground (`.`).
//!
//! All square tree arrangements should get detected.

use std::path::Path;

type X = usize;
type Y = usize;

fn main() {
    let s = get_input("input");
    let map = Map::from_str(&s).unwrap();
    let inator = PetrichorForrestInator::new(map);

    let square_count = inator.count_squares();
    println!("Square count: {square_count}");
}

#[derive(Debug)]
struct PetrichorForrestInator {
    map: Map,
}

impl PetrichorForrestInator {
    pub fn new(map: Map) -> Self {
        Self { map }
    }

    pub fn count_squares(&self) -> usize {
        let mut count: usize = 0;
        for (cell, l_x, u_y) in self.map.iter() {
            // Find a left upper tree.
            if cell != Cell::Tree {
                continue;
            }

            let mut r_x = l_x;
            while r_x != self.map.width - 1 {
                // Find a right upper tree.
                r_x += 1;
                if self.map.get(r_x, u_y) != Some(Cell::Tree) {
                    continue;
                }

                // Square side length from right and left upper trees.
                let side = r_x - l_x;

                // Left lower tree check.
                if self.map.get(l_x, u_y + side) != Some(Cell::Tree) {
                    continue;
                }
                // Right lower tree check.
                if self.map.get(r_x, u_y + side) != Some(Cell::Tree) {
                    continue;
                }

                // TREE!!1!
                count += 1;
            }
        }

        count
    }
}

#[derive(Debug)]
struct Map {
    map: Vec<Cell>,
    width: usize,
    height: usize,
}

impl Map {
    pub fn from_str(s: &str) -> Option<Self> {
        let width = s.lines().next()?.len();
        let height = s.lines().count();
        let map: Vec<Cell> = s
            .lines()
            .flat_map(str::chars)
            .map(|c| Cell::from_str(c).ok())
            .collect::<Option<Vec<Cell>>>()?;

        Some(Self { map, width, height })
    }

    pub fn iter<'a>(&'a self) -> MapIter<'a> {
        MapIter {
            map: self,
            index: 0,
        }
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

    /// Get a `Cell`.
    ///
    /// Prefer `x` scans to `y` scans.
    /// `x + 5` is probably already in the cache while `y + 5` may be outside of the cache.
    pub fn get(&self, x: X, y: Y) -> Option<Cell> {
        let index = self.index(x, y);
        self.map.get(index).copied()
    }

    fn index(&self, x: X, y: Y) -> usize {
        y * self.width + x
    }

    fn coordinates(&self, index: usize) -> Option<(X, Y)> {
        if index >= self.map.len() {
            return None;
        }

        Some((index % self.width, index / self.width))
    }
}

#[derive(Debug)]
struct MapIter<'a> {
    map: &'a Map,
    index: usize,
}

impl Iterator for MapIter<'_> {
    type Item = (Cell, X, Y);

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.map.get_index(self.index)?;
        self.index += 1;
        Some(item)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.len();
        (n, Some(n))
    }
}

impl ExactSizeIterator for MapIter<'_> {
    fn len(&self) -> usize {
        self.map.map.len().saturating_sub(self.index)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Cell {
    Ground,
    Tree,
}

impl Cell {
    pub fn from_str(c: char) -> Result<Self, char> {
        match c {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            _ => Err(c),
        }
    }
}

fn get_input<P>(path: P) -> String
where
    P: AsRef<Path>,
{
    std::fs::read_to_string(path)
        .unwrap()
        .trim()
        .chars()
        .collect()
}
