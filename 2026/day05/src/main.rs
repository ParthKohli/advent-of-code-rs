use std::{
    collections::{HashSet, VecDeque},
    io,
};

#[derive(Debug)]
enum Button {
    Append(u32),
    Mul(u32),
    Replace(u32, u32),
    Divide(u32),
    Octal,
    Backspace,
}

impl Button {
    fn run(button: &Self, val: u32) -> u32 {
        match button {
            Button::Append(a) => val * 10 + a,
            Button::Mul(a) => val * a,
            Button::Replace(a, b) => val
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Divide(a) => val / a,
            Button::Octal => format!("{:o}", val).parse().unwrap(),
            Button::Backspace => val / 10,
        }
    }

    fn run_part_2(button: &Self, val: u32) -> u32 {
        let new_val = Button::run(button, val);
        if new_val >= 10_000 {
            return val;
        } else {
            return new_val;
        }
    }

    fn parse(s: &str) -> Self {
        let s = s
            .strip_prefix("[")
            .and_then(|s| s.strip_suffix("]"))
            .unwrap();
        let s = s.as_bytes();
        match s[0] {
            b'/' => Button::Divide((s[1] - b'0').into()),
            b'*' => Button::Mul((s[1] - b'0').into()),
            b'o' => Button::Octal,
            b'b' => Button::Backspace,
            b'0'..=b'9' => match s.len() {
                1 => Button::Append((s[0] - b'0').into()),
                _ => Button::Replace((s[0] - b'0').into(), (s.last().unwrap() - b'0').into()),
            },
            _ => panic!("{}", s[0]),
        }
    }
}

fn main() {
    let buttons: Vec<Button> = io::stdin()
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .split_whitespace()
        .map(Button::parse)
        .collect();

    let mut reachable = HashSet::new();
    reachable.insert(0);
    for _step in 0..3 {
        let mut new_reachable: Vec<u32> = Vec::new();
        for v in &reachable {
            for button in &buttons {
                new_reachable.push(Button::run(&button, *v));
            }
        }
        for e in new_reachable {
            reachable.insert(e);
        }
    }
    println!("{}", reachable.iter().sum::<u32>());
    let mut vis = vec![false; 10_000];
    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back(0);
    vis[0] = true;
    let mut sum = 0;
    while let Some(v) = queue.pop_front() {
        sum += v;
        for button in &buttons {
            let new_v = Button::run_part_2(button, v);
            if !vis[new_v as usize] {
                queue.push_back(new_v);
                vis[new_v as usize] = true;
            }
        }
    }
    println!("{sum}");
}
