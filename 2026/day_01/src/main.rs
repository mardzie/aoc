//! Day 1
//!
//! All crates, tanks, boxes and bins are labeled with the ID number of the type of thing they contain.
//! No one knows what each ID actually means.
//!
//! Given:
//! A list of all ID numbers to find.
//!
//! Find the three most common IDs and multiply them.
//!
//! --- Part 2 ---
//!
//! Now multiply the three least common ID's.

use std::{collections::HashMap, fmt::Debug, fs, path::Path, str::FromStr};

fn main() {
    let input = get_input("input");
    let counted_ids = count_ids(&input);

    assert!(counted_ids.len() >= 3);

    let most_common = counted_ids[..3]
        .iter()
        .fold(1u128, |product, (id, _)| product * *id as u128);
    let least_common = counted_ids[counted_ids.len() - 3..]
        .iter()
        .fold(1u128, |product, (id, _)| product * *id as u128);

    println!("Three most common ID's multiplied: {}", most_common);
    println!("Three least common ID's multiplied: {}", least_common);
}

fn count_ids(ids: &[u32]) -> Vec<(u32, usize)> {
    let mut map: HashMap<u32, usize> = HashMap::new();
    for id in ids {
        *map.entry(*id).or_insert(0) += 1;
    }

    let mut vec: Vec<(u32, usize)> = map.into_iter().collect();
    vec.sort_by(|(_, c1), (_, c2)| c2.cmp(c1)); // Descending order
    vec
}

fn get_input<P, T>(path: P) -> Vec<T>
where
    P: AsRef<Path>,
    T: FromStr,
    <T as FromStr>::Err: Debug,
{
    fs::read_to_string(path)
        .unwrap()
        .trim()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.parse::<T>().unwrap())
        .collect()
}
