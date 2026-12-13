use std::collections::HashMap;
use std::io::{self};

use util::read_lines;

fn main() -> io::Result<()> {
    let lines = read_lines("input/day_01.txt")?;
    let mut ids = HashMap::new();

    for line in lines {
        *ids.entry(line).or_insert(1) += 1;
    }

    let mut sorted: Vec<(u32, u32)> = ids
        .iter()
        .filter_map(|(k, &v)| {
            let id = k.trim().parse::<u32>().ok()?;
            Some((id, v))
        })
        .collect();

    // Sort on value instead of key to order by most frequent
    sorted.sort_by_key(|&(_k, v)| v);

    let part_one: u32 = sorted.iter().rev().take(3).map(|(k, _v)| k).product();
    println!("Part 1: {part_one}");

    let part_two: u32 = sorted.iter().take(3).map(|(k, _v)| k).product();
    println!("Part 2: {part_two}");

    Ok(())
}
