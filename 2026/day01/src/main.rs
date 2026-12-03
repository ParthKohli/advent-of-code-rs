use std::{collections::HashMap, io};

fn main() {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for id in io::stdin()
        .lines()
        .map(|l| l.map(|l| l.parse::<u64>()).unwrap().unwrap())
    {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut counts: Vec<_> = counts.iter().collect();
    counts.sort_by_key(|(_id, count)| *count);
    println!("{}", counts[0].0 * counts[1].0 * counts[2].0);
    counts.reverse();
    println!("{}", counts[0].0 * counts[1].0 * counts[2].0);
}
