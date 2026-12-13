use std::collections::HashMap;
use std::io::{self};

use util::read_lines;

fn main() -> io::Result<()> {
    let lines = read_lines("input/day_01.txt")?;

    let result = part_one(&lines);
    println!("Part 1: {result}");
    // let result = _part_two(&lines);
    // println!("Part 2: {result}");

    Ok(())
}

fn part_one(lines: &[String]) -> u32 {
    let mut ids = HashMap::new();

    for line in lines {
        *ids.entry(line.as_str()).or_insert(1) += 1;
    }

    let mut sorted: Vec<_> = ids.iter().collect();
    sorted.sort_by_key(|&(_k, v)| v);

    let mut result = 1;
    for (k, v) in sorted.iter().rev().take(3) {
        println!("{k}: {v}");
        result *= k.trim().parse::<u32>().unwrap();
    }

    result
}

fn _part_two(_lines: &[String]) -> u32 {
    todo!()
}
