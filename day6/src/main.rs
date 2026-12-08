use std::collections::{HashMap, VecDeque};
use std::env;
use std::fmt;

/// Undirected lamp graph: lamp id -> ids of connected lamps.
type Graph = HashMap<usize, Vec<usize>>;

fn parse_graph(input: &str) -> Graph {
    let mut graph = Graph::new();

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (id, connections) = line.split_once('-').unwrap_or((line, ""));
        let id: usize = id.trim().parse().unwrap();
        graph.entry(id).or_default();

        for other in connections
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let other: usize = other.parse().unwrap();
            for (a, b) in [(id, other), (other, id)] {
                let neighbors = graph.entry(a).or_default();
                if !neighbors.contains(&b) {
                    neighbors.push(b);
                }
            }
        }
    }

    graph
}

fn bfs(graph: &Graph, start: usize) -> HashMap<usize, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(u) = queue.pop_front() {
        let d = dist[&u];
        for &n in &graph[&u] {
            if !dist.contains_key(&n) {
                dist.insert(n, d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

type Coord = (i64, i64);

/// Lamps stored row by row; the neighbors of a cell follow from its index.
/// `origin` is the coordinate of the top-left cell.
struct Grid {
    cells: Vec<usize>,
    width: usize,
    height: usize,
    origin: Coord,
}

impl Grid {
    /// Places every lamp at (row, col) using BFS distances from two corners:
    /// dist(top_left, v) = r + c and dist(top_right, v) = r + (width - 1 - c).
    fn from_graph(graph: &Graph) -> Self {
        let n = graph.len();
        if n <= 1 {
            return Self {
                cells: graph.keys().copied().collect(),
                width: n,
                height: n,
                origin: (0, 0),
            };
        }

        // Corners have the minimal degree: 2 in a 2D grid, 1 in a single line.
        let min_degree = graph.values().map(Vec::len).min().unwrap();
        let mut corners: Vec<usize> = graph
            .iter()
            .filter(|(_, neighbors)| neighbors.len() == min_degree)
            .map(|(&id, _)| id)
            .collect();
        corners.sort_unstable();

        let top_left = corners[0];
        let dist_tl = bfs(graph, top_left);
        assert_eq!(dist_tl.len(), n, "lamp graph is not connected");

        let top_right = if min_degree == 1 {
            corners[1]
        } else {
            let opposite = corners.iter().map(|k| dist_tl[k]).max().unwrap();
            *corners
                .iter()
                .find(|&&k| k != top_left && dist_tl[&k] != opposite)
                .unwrap()
        };
        let dist_tr = bfs(graph, top_right);

        let width = dist_tl[&top_right] + 1;
        assert_eq!(n % width, 0, "lamps do not form a rectangular grid");
        let height = n / width;

        let mut cells = vec![None; n];
        for &v in graph.keys() {
            let col = (dist_tl[&v] + width - 1 - dist_tr[&v]) / 2;
            let row = dist_tl[&v] - col;
            let cell = &mut cells[row * width + col];
            assert!(cell.is_none(), "two lamps mapped to ({row}, {col})");
            *cell = Some(v);
        }

        Self {
            cells: cells.into_iter().map(Option::unwrap).collect(),
            width,
            height,
            origin: (0, 0),
        }
    }

    fn rows(&self) -> impl Iterator<Item = &[usize]> {
        self.cells.chunks(self.width.max(1))
    }

    fn center_value(&self) -> usize {
        let center_row = self.height / 2;
        let center_col = self.width / 2;
        self.cells[center_row * self.width + center_col]
    }

    fn rotate_grid(&self) -> Self {
        let mut new_cells = vec![0; self.cells.len()];
        for row in 0..self.height {
            for col in 0..self.width {
                new_cells[col * self.height + (self.height - 1 - row)] =
                    self.cells[row * self.width + col];
            }
        }
        Self {
            cells: new_cells,
            width: self.height,
            height: self.width,
            origin: self.origin,
        }
    }

    fn flip_grid(&self) -> Self {
        let mut new_cells = vec![0; self.cells.len()];
        for row in 0..self.height {
            for col in 0..self.width {
                new_cells[(self.height - 1 - row) * self.width + col] =
                    self.cells[row * self.width + col];
            }
        }
        Self {
            cells: new_cells,
            width: self.width,
            height: self.height,
            origin: self.origin,
        }
    }

    fn get_light_coordinates(&self, light_id: usize) -> Option<Coord> {
        self.cells.iter().position(|&v| v == light_id).map(|idx| {
            (
                self.origin.0 + (idx / self.width) as i64,
                self.origin.1 + (idx % self.width) as i64,
            )
        })
    }

    /// All 8 orientations: 4 rotations, each with and without a flip.
    fn orientations(self) -> Vec<Grid> {
        let mut result = Vec::with_capacity(8);
        let mut grid = self;
        for _ in 0..4 {
            result.push(grid.flip_grid());
            let next = grid.rotate_grid();
            result.push(grid);
            grid = next;
        }
        result
    }

    /// Rotates, flips and translates the grid so that every `(lamp, coord)` in
    /// `targets` matches. Returns `None` if no orientation satisfies all targets.
    fn orient_to(self, targets: &[(usize, Coord)]) -> Option<Grid> {
        let &(anchor, anchor_target) = targets.first()?;

        self.orientations().into_iter().find_map(|mut grid| {
            grid.origin = (0, 0);
            let (r, c) = grid.get_light_coordinates(anchor)?;
            grid.origin = (anchor_target.0 - r, anchor_target.1 - c);

            targets
                .iter()
                .all(|&(lamp, pos)| grid.get_light_coordinates(lamp) == Some(pos))
                .then_some(grid)
        })
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.rows() {
            let line: Vec<String> = row.iter().map(usize::to_string).collect();
            writeln!(f, "{}", line.join(" - "))?;
        }
        Ok(())
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        return;
    }

    let input = std::fs::read_to_string(&args[1]).unwrap();
    let graph = parse_graph(&input);
    let grid = Grid::from_graph(&graph);

    println!("Grid ({}x{})", grid.width, grid.height);
    println!("Center value: {}", grid.center_value());

    let grid = grid
        .orient_to(&[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))])
        .expect("no rotation/flip matches the target coordinates");

    println!(
        "Position of lamp 2026: {:?}",
        grid.get_light_coordinates(2026)
    );
}
