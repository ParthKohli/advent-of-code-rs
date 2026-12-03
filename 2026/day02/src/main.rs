use std::io::{self, Read};

fn calc(prog: &Vec<u8>, cols: &Vec<u8>) -> usize {
    let mut idx = 0;
    for c in prog {
        while cols[(idx + 1) % cols.len()] != *c {
            idx += 1
        }
        idx += 1
    }
    idx
}

fn main() {
    let cols: Vec<u8> = "roygbv".into();
    let mut prog: Vec<u8> = Vec::new();
    io::stdin().read_to_end(&mut prog).unwrap();
    prog.pop();
    let mut optimized_prog = prog.clone();
    optimized_prog.sort_by_cached_key(|c| {
        let p = cols.iter().position(|k| k == c).unwrap();
        if p == 0 { 0 } else { cols.len() - p }
    });
    println!("{} {}", calc(&prog, &cols), calc(&optimized_prog, &cols));
}
