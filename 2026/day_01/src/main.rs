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

use std::{collections::HashMap, fs, path::Path};

fn main() {
    let input = get_input("input");
    let counted_ids = count_ids(&input);

    assert!(counted_ids.len() >= 3);

    let most_common = counted_ids[..3]
        .iter()
        .fold(1u32, |product, (id, _)| product.strict_mul(*id));
    let least_common = counted_ids[counted_ids.len().strict_sub(3)..]
        .iter()
        .fold(1u32, |product, (id, _)| product.strict_mul(*id));

    println!("Three most common ID's multiplied: {}", most_common);
    println!("Three least common ID's multiplied: {}", least_common);
}

fn count_ids(ids: &[u32]) -> Vec<(u32, usize)> {
    let mut map: HashMap<u32, usize> = HashMap::new();
    for id in ids {
        if let Some(count) = map.get_mut(id) {
            *count += 1;
        } else {
            map.insert(*id, 1);
        }
    }

    let mut vec: Vec<(u32, usize)> = map.into_iter().collect();
    vec.sort_by(|(_, c1), (_, c2)| c2.cmp(c1)); // Descending order
    vec
}

fn get_input<P>(path: P) -> Vec<u32>
where
    P: AsRef<Path>,
{
    let mut input = Vec::new();
    for line in fs::read_to_string(path).unwrap().lines() {
        input.push(line.parse::<u32>().unwrap())
    }
    input
}
