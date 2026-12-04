use std::{collections::HashSet, io};

fn get(s: &str) -> usize {
    let s = s.as_bytes();
    for p in 1..s.len() {
        let mut chars_at: Vec<HashSet<u8>> = vec![Default::default(); p];
        for (i, c) in s.iter().enumerate() {
            if *c != b'?' {
                chars_at[i % p].insert(*c);
            }
        }
        if chars_at.iter().all(|h| h.len() <= 1) {
            return p;
        }
    }
    return s.len();
}
fn main() {
    let mut sum = 0;
    let lines: Vec<String> = io::stdin().lines().map(|l| l.unwrap()).collect();
    for line in &lines {
        sum += get(&line);
    }
    let concat = get(&lines.concat());
    println!("{sum}\n{concat}");
}
