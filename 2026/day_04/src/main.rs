#![warn(clippy::pedantic)]
//! Day 4
//!
//! There are barcodes most of which are damaged.
//! There is a printer that prints the barcodes new to repair the damaged ones.
//!
//! The printer charges per instruction.
//! Minimize the instructions needed.
//! The printer repeats instructions until all bars have been printed.
//!
//! `rgbrgbrgb` has `rgb` as its instructions.
//! The damaged (`?`) parts can have any color.
//!
//! Return the fewest instructions needed to reprint all the codes.

use std::{path::Path, str::FromStr};

type Instruction = Color;

fn main() {
    let raw_barcodes = get_barcodes("input");
    let barcodes = raw_barcodes
        .into_iter()
        .map(|s| BarcodeStatus::from_str(&s))
        .collect::<Result<Vec<BarcodeStatus>, char>>()
        .unwrap();
}

#[derive(Debug)]
enum BarcodeStatus {
    Intact(Barcode),
    Damaged(DamagedBarcode),
}

impl FromStr for BarcodeStatus {
    type Err = char;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(code) = Barcode::from_str(s) {
            return Ok(Self::Intact(code));
        }
        match DamagedBarcode::from_str(s) {
            Ok(code) => Ok(Self::Damaged(code)),
            Err(c) => Err(c),
        }
    }
}

#[derive(Debug)]
struct Barcode {
    bars: Vec<Color>,
}

impl Barcode {
    pub fn min_instructions(&self) -> Vec<Instruction> {
        let mut i = 1;
        while i < self.bars.len() {
            let slice = &self.bars[..i];
            self.bars. // Check if slice repeats.

            i += 1;
        }

        todo!()
    }
}

impl FromStr for Barcode {
    type Err = char;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bars = s
            .chars()
            .map(Color::try_from)
            .collect::<Result<Vec<Color>, char>>()?;
        Ok(Self { bars })
    }
}

#[derive(Debug)]
struct DamagedBarcode {
    bars: Vec<Bar>,
}

impl DamagedBarcode {}

impl FromStr for DamagedBarcode {
    type Err = char;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bars = s
            .chars()
            .map(Bar::try_from)
            .collect::<Result<Vec<Bar>, char>>()?;
        Ok(Self { bars })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Bar {
    Color(Color),
    Unknown,
}

impl TryFrom<char> for Bar {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match Color::try_from(c) {
            Ok(color) => Ok(Self::Color(color)),
            Err(_) if c == '?' => Ok(Self::Unknown),
            Err(_) => Err(c),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c.to_ascii_lowercase() {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(c),
        }
    }
}

impl From<Color> for char {
    fn from(color: Color) -> Self {
        match color {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }
}

fn get_barcodes<P>(path: P) -> Vec<String>
where
    P: AsRef<Path>,
{
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect()
}
