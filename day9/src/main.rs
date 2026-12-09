use std::{env, fmt::Display};

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    CornerF,
    Corner7,
    CornerL,
    CornerJ,
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    fn opposite(&self) -> Side {
        match self {
            Side::Top => Side::Bottom,
            Side::Bottom => Side::Top,
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

const CANDIDATE_TILES: [Tile; 7] = [
    Tile::Obstruction,
    Tile::Vertical,
    Tile::Horizontal,
    Tile::CornerF,
    Tile::Corner7,
    Tile::CornerL,
    Tile::CornerJ,
];

impl Tile {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '|' => Tile::Vertical,
            '-' => Tile::Horizontal,
            'F' => Tile::CornerF,
            '7' => Tile::Corner7,
            'L' => Tile::CornerL,
            'J' => Tile::CornerJ,
            _ => {
                panic!("Unknown tile character: {}", c);
            }
        }
    }

    fn connections(&self) -> Vec<Side> {
        match self {
            Tile::Obstruction => vec![],
            Tile::Vertical => vec![Side::Top, Side::Bottom],
            Tile::Horizontal => vec![Side::Left, Side::Right],
            Tile::CornerF => vec![Side::Bottom, Side::Right],
            Tile::Corner7 => vec![Side::Bottom, Side::Left],
            Tile::CornerL => vec![Side::Top, Side::Right],
            Tile::CornerJ => vec![Side::Top, Side::Left],
            Tile::Damaged => panic!("Damaged tile has no specific connections"),
        }
    }

    fn is_compatible_with(&self, other: Option<&Tile>, side: &Side) -> bool {
        if other.is_none() {
            return true;
        }
        let other = other.unwrap();

        if self == &Tile::Damaged {
            return true;
        }

        if self.connections().contains(&side) {
            other.connections().contains(&side.opposite())
        } else {
            !other.connections().contains(&side.opposite())
        }
    }

    fn to_time(&self) -> usize {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::CornerF => 5,
            Tile::Corner7 => 7,
            Tile::CornerL => 11,
            Tile::CornerJ => 13,
            Tile::Obstruction => 0,
            Tile::Damaged => 0,
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Tile::Obstruction => '#',
            Tile::Damaged => '.',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::CornerF => 'F',
            Tile::Corner7 => '7',
            Tile::CornerL => 'L',
            Tile::CornerJ => 'J',
        };
        write!(f, "{}", c)
    }
}

fn print_grid(grid: &Vec<Vec<Tile>>) {
    for row in grid {
        for tile in row {
            print!("{}", tile);
        }
        println!();
    }
    println!();
}

fn get_tile(grid: &Vec<Vec<Tile>>, x: usize, y: usize) -> Option<Tile> {
    if y < grid.len() && x < grid[0].len() {
        let tile = grid[y][x].clone();
        if tile == Tile::Damaged {
            return None;
        }
        Some(tile)
    } else {
        Some(Tile::Obstruction)
    }
}

fn does_tile_fit(grid: &Vec<Vec<Tile>>, x: usize, y: usize, tile: &Tile) -> bool {
    for side in &[Side::Top, Side::Bottom, Side::Left, Side::Right] {
        let (nx, ny) = match side {
            Side::Top => (x, y.wrapping_sub(1)),
            Side::Bottom => (x, y + 1),
            Side::Left => (x.wrapping_sub(1), y),
            Side::Right => (x + 1, y),
        };
        let neighbor = get_tile(grid, nx, ny);
        if !tile.is_compatible_with(neighbor.as_ref(), &side) {
            return false;
        }
    }
    true
}

fn find_next_damaged_tile(
    grid: &Vec<Vec<Tile>>,
    mut x: usize,
    mut y: usize,
) -> Option<(usize, usize)> {
    while y < grid.len() {
        while x < grid[y].len() {
            if grid[y][x] == Tile::Damaged {
                return Some((x, y));
            }
            x += 1;
        }
        y += 1;
        x = 0;
    }
    None
}

/// Brute-force recursive solver for filling damaged tiles in the grid.
///
/// # Arguments
/// * `grid` - A reference to the current grid state.
/// * `x` - The x-coordinate to start searching for damaged tiles.
/// * `y` - The y-coordinate to start searching for damaged tiles.
///
/// # Returns
/// An `Option` containing the solved grid if a solution is found, or `None` if no solution exists.
fn grid_recursion(grid: &Vec<Vec<Tile>>, mut x: usize, mut y: usize) -> Option<Vec<Vec<Tile>>> {
    if let Some((next_x, next_y)) = find_next_damaged_tile(grid, x, y) {
        x = next_x;
        y = next_y;
    } else {
        // end of recursion, all pipe tiles must form one single loop
        let pipe_count = pipe_tile_count(grid);
        let start = grid.iter().enumerate().find_map(|(y, row)| {
            row.iter()
                .position(|t| *t != Tile::Obstruction)
                .map(|x| Position { x, y })
        });
        return match start {
            Some(start) if calc_loop_length(grid, start.clone()) == Some(pipe_count) => Some(grid.clone()),
            Some(_) => None,
            None => Some(grid.clone()),
        };
    }

    let mut grid = grid.clone();
    // a damaged tile is always a trace, never an obstruction
    for tile in CANDIDATE_TILES.iter().filter(|t| **t != Tile::Obstruction) {
        if !does_tile_fit(&grid, x, y, tile) {
            continue;
        }

        grid[y][x] = tile.clone();

        // a closed loop through the new tile must contain every pipe tile
        let len = calc_loop_length(&grid, Position { x, y });
        if let Some(len) = len {
            if len != pipe_tile_count(&grid) {
                continue;
            }
        }

        if let Some(result) = grid_recursion(&grid, x, y) {
            return Some(result);
        }
    }
    None
}

/// Calculates the total print time for the given grid.
///
/// # Arguments
/// * `grid` - A reference to the grid state.
///
/// # Returns
/// The total print time considering the position factor for each tile.
fn calculate_print_time(grid: &Vec<Vec<Tile>>) -> usize {
    let mut total_time = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let position_factor = 1 + y + 1000 * x;
            total_time += tile.to_time() * position_factor;
        }
    }
    total_time
}

fn logical_solver(grid: &mut Vec<Vec<Tile>>) {
    let mut unsolved_count = grid
        .iter()
        .flatten()
        .filter(|&tile| tile == &Tile::Damaged)
        .count();

    println!("Initial unsolved count: {}", unsolved_count);

    let mut last_unsolved_count = 0;

    while unsolved_count > 0 && unsolved_count != last_unsolved_count {
        last_unsolved_count = unsolved_count;

        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] == Tile::Damaged {
                    let candidates = CANDIDATE_TILES
                        .iter()
                        .filter(|t| t != &&Tile::Obstruction)
                        .filter(|t| does_tile_fit(&grid, x, y, t))
                        .collect::<Vec<_>>();
                    if candidates.len() == 1 {
                        grid[y][x] = candidates[0].clone();
                        unsolved_count -= 1;
                    }
                }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
struct Position {
    x: usize,
    y: usize,
}

fn next_tile(grid: &Vec<Vec<Tile>>, start: &Position, last: Option<&Position>) -> Option<Position> {
    if let Some(tile) = get_tile(grid, start.x, start.y) {
        if tile == Tile::Obstruction {
            return None;
        }
        let last_side = if last.is_some() {
            let last_pos = last.unwrap();
            if last_pos.x < start.x {
                Some(Side::Left)
            } else if last_pos.x > start.x {
                Some(Side::Right)
            } else if last_pos.y < start.y {
                Some(Side::Top)
            } else if last_pos.y > start.y {
                Some(Side::Bottom)
            } else {
                None
            }
        } else {
            None
        };

        let mut connection = tile.connections();
        if let Some(side) = last_side {
            connection.retain(|s| s != &side);
        }

        let next_side = connection.first().cloned();
        if let Some(side) = next_side {
            return match side {
                Side::Top => Some(Position {
                    x: start.x,
                    y: start.y - 1,
                }),
                Side::Bottom => Some(Position {
                    x: start.x,
                    y: start.y + 1,
                }),
                Side::Left => Some(Position {
                    x: start.x - 1,
                    y: start.y,
                }),
                Side::Right => Some(Position {
                    x: start.x + 1,
                    y: start.y,
                }),
            };
        }
    }
    None
}

fn calc_loop_length(grid: &Vec<Vec<Tile>>, start: Position) -> Option<usize> {
    let mut len = 0;

    let mut current = start.clone();
    let mut last = None;
    // a path longer than the number of tiles must be cycling without reaching start
    let max_steps = grid.len() * grid[0].len();

    while let Some(next) = next_tile(grid, &current, last.as_ref()) {
        last = Some(current.clone());
        current = next;
        len += 1;

        if current == start {
            return Some(len);
        }
        if len > max_steps {
            return None;
        }
    }
    None
}

fn pipe_tile_count(grid: &Vec<Vec<Tile>>) -> usize {
    grid.iter()
        .flatten()
        .filter(|&tile| tile != &Tile::Obstruction && tile != &Tile::Damaged)
        .count()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        return;
    }

    let file = &args[1];
    let input = std::fs::read_to_string(file).unwrap();

    let lines = input
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<&str>>();

    let grid = lines
        .iter()
        .map(|l| l.chars().map(Tile::from_char).collect::<Vec<Tile>>())
        .collect::<Vec<Vec<Tile>>>();

    let mut grid = grid;
    logical_solver(&mut grid);
    let total_time = calculate_print_time(&grid);
    println!("Partial print time: {}", total_time);

    if let Some(result) = grid_recursion(&grid, 0, 0) {
        println!("Solution found:");
        print_grid(&result);
        let total_time = calculate_print_time(&result);
        println!("Total print time: {}", total_time);
    } else {
        println!("No solution found.");
    }
}
