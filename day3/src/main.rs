use std::env;

fn to_grid(program: &str) -> Vec<Vec<char>> {
    program.lines().map(|line| line.chars().collect()).collect()
}

fn is_square(grid: &Vec<Vec<char>>, x: usize, y: usize, d: usize) -> bool {
    if y + d > grid.len() || x + d > grid[0].len() {
        return false;
    }

    grid[y][x] == '#'
        && grid[y][x + d - 1] == '#'
        && grid[y + d - 1][x] == '#'
        && grid[y + d - 1][x + d - 1] == '#'
}

fn count_squares(grid: &Vec<Vec<char>>) -> usize {
    let mut count = 0;

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            for d in 2..=grid.len() - y {
                if is_square(grid, x, y, d) {
                    println!("Found square at ({}, {}) with border length {}", x, y, d);
                    count += 1;
                }
            }
        }
    }
    count
}

fn is_hash(grid: &Vec<Vec<char>>, x: isize, y: isize) -> bool {
    x >= 0
        && y >= 0
        && (y as usize) < grid.len()
        && (x as usize) < grid[y as usize].len()
        && grid[y as usize][x as usize] == '#'
}

fn count_rotated_squares(grid: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    let h = grid.len() as isize;
    let w = grid.iter().map(|r| r.len()).max().unwrap_or(0) as isize;

    for y in 0..h {
        for x in 0..w {
            if !is_hash(grid, x, y) {
                continue;
            }
            // Edge vector (a, b) with a >= 1, b >= 0 yields each square exactly once.
            for a in 1..w.max(h) {
                for b in 0..w.max(h) {
                    let corners = [(x + a, y + b), (x + a - b, y + b + a), (x - b, y + a)];
                    if corners.iter().all(|&(cx, cy)| is_hash(grid, cx, cy)) {
                        if b == 0 {
                            println!("Found square at ({}, {}) with side {}", x, y, a);
                        } else {
                            println!(
                                "Found rotated square at ({}, {}) with edge ({}, {})",
                                x, y, a, b
                            );
                        }
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        return;
    }

    let file = &args[1];
    let input = std::fs::read_to_string(file).unwrap();
    let grid = to_grid(input.trim());

    let count = count_squares(&grid);
    println!("Squares: {}", count);

    let count = count_rotated_squares(&grid);
    println!("Rotated squares: {}", count);
}
