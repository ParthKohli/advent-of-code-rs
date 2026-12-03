use std::{cmp::max, io};

fn main() {
    let grid: Vec<Vec<u8>> = io::stdin()
        .lines()
        .map(|l| l.unwrap().into_bytes())
        .collect();
    // (dx, dy) (-dy, dx)
    let (rows, cols) = (grid.len(), grid[0].len());
    let mut part1 = 0;
    for i in 0..rows {
        for j in 0..cols {
            for side in 1..max(rows, cols) + 1 {
                if i + side < rows
                    && j + side < cols
                    && grid[i][j] == b'#'
                    && grid[i + side][j] == b'#'
                    && grid[i][j + side] == b'#'
                    && grid[i + side][j + side] == b'#'
                {
                    part1 += 1;
                }
            }
        }
    }
    let rows: i32 = rows.try_into().unwrap();
    let cols: i32 = cols.try_into().unwrap();
    let mut part2 = 0;
    for i in 0_i32..rows {
        for j in 0_i32..cols {
            if grid[i as usize][j as usize] != b'#' {
                continue;
            }
            for dx in -max(rows, cols)..max(rows, cols) + 1 {
                for dy in -max(rows, cols)..max(rows, cols) + 1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let pts = [
                        (i, j),
                        (i + dx, j + dy),
                        (i - dy, j + dx),
                        (i - dy + dx, j + dx + dy),
                    ];
                    if pts.iter().all(|&(x, y)| {
                        x < rows
                            && x >= 0
                            && y < cols
                            && y >= 0
                            && grid[x as usize][y as usize] == b'#'
                    }) {
                        part2 += 1;
                    }
                }
            }
        }
    }
    part2 /= 4;
    println!("{part1}\n{part2}");
}
