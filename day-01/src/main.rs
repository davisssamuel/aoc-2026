use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("input/p1.txt").unwrap();
    let reader = BufReader::new(file);

    let mut ids: HashMap<String, u32> = HashMap::new();

    for line in reader.lines() {
        let line = line.unwrap();
        *ids.entry(line).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = ids.iter().collect();
    sorted.sort_by_key(|&(_k, v)| v);

    let mut result = 1;
    for (k, v) in sorted.iter().rev().take(3) {
        println!("{k}: {v}");
        result *= k.trim().parse::<u32>().unwrap();
    }

    println!("Answer: {result}");
}
