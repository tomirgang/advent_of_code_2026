use std::collections::HashMap;
use std::env;
use std::fmt;
use std::process::exit;

#[derive(Debug, Clone)]
struct Lamp {
    value: usize,
    top: Option<usize>,
    bottom: Option<usize>,
    left: Option<usize>,
    right: Option<usize>,
    connections: Vec<usize>,
}

impl Lamp {
    fn from_string(line: &str) -> Lamp {
        let line = line.trim();

        let parts = line.split("-").collect::<Vec<&str>>();
        let id = parts[0].parse::<usize>().unwrap();

        let connections = if parts.len() > 1 {
            parts[1]
                .split(",")
                .map(|s| s.trim().parse::<usize>().unwrap())
                .collect::<Vec<usize>>()
        } else {
            Vec::new()
        };

        Lamp {
            value: id,
            top: None,
            bottom: None,
            left: None,
            right: None,
            connections,
        }
    }
}

#[derive(Debug, Clone)]
struct Grid {
    lamps: HashMap<usize, Lamp>,
    top_left_corner: Option<usize>,
    width: Option<usize>,
    height: Option<usize>,
}

impl Grid {
    fn from_lines(lines: Vec<&str>) -> Self {
        let mut lamps = HashMap::new();

        for line in lines {
            let lamp = Lamp::from_string(line);
            lamps.insert(lamp.value, lamp);
        }

        let mut map = Self {
            lamps,
            top_left_corner: None,
            width: None,
            height: None,
        };

        map.complete_by_edges();

        for lamp in map.lamps.values() {
            println!(
                "Lamp value: {}: connections: {:?}",
                lamp.value, lamp.connections
            );
        }

        map.connect_lamps();

        map
    }

    fn complete_by_edges(&mut self) {
        let edges: Vec<(usize, usize)> = self
            .lamps
            .values()
            .flat_map(|lamp| lamp.connections.iter().map(move |&c| (lamp.value, c)))
            .collect();

        for (from, to) in edges {
            let target = self.lamps.entry(to).or_insert_with(|| Lamp {
                value: to,
                top: None,
                bottom: None,
                left: None,
                right: None,
                connections: Vec::new(),
            });
            if !target.connections.contains(&from) {
                target.connections.push(from);
            }
        }
    }

    fn connect_lamps(&mut self) {
        let first_corner_id = self
            .lamps
            .values()
            .find(|lamp| lamp.connections.len() == 2)
            .unwrap()
            .value;

        self.top_left_corner = Some(first_corner_id);

        let (mut current, mut start_of_row) = {
            // set initial edges
            let first_corner = self.lamps.get_mut(&first_corner_id).unwrap();
            first_corner.right = Some(first_corner.connections[0]);
            first_corner.bottom = Some(first_corner.connections[1]);

            (first_corner.right.unwrap(), first_corner.bottom)
        };

        self.update_link_partners(first_corner_id);

        println!(
            "Starting with first corner lamp: {:?}",
            self.lamps.get(&first_corner_id)
        );

        loop {
            self.proc_lamp(current);
            let lamp = self.lamps.get(&current).unwrap();

            if let Some(right_id) = lamp.right {
                current = right_id;
            } else {
                if let Some(start_of_row_id) = start_of_row {
                    let lamp = self.lamps.get(&start_of_row_id).unwrap();
                    println!("{}", self);
                    println!("Moving to the next row starting with lamp: {:?}", lamp);
                    start_of_row = lamp.bottom;
                    current = start_of_row_id;
                } else {
                    break;
                }
            }
        }
    }

    fn get_free_links(&self, lamp_id: usize) -> Vec<usize> {
        // get links
        let mut links = self.lamps.get(&lamp_id).unwrap().connections.clone();

        // remove used links
        if let Some(top) = self.lamps.get(&lamp_id).unwrap().top {
            links.retain(|&x| x != top);
        }
        if let Some(bottom) = self.lamps.get(&lamp_id).unwrap().bottom {
            links.retain(|&x| x != bottom);
        }
        if let Some(left) = self.lamps.get(&lamp_id).unwrap().left {
            links.retain(|&x| x != left);
        }
        if let Some(right) = self.lamps.get(&lamp_id).unwrap().right {
            links.retain(|&x| x != right);
        }
        links
    }

    fn update_link_partners(&mut self, lamp_id: usize) {
        if let Some(top_id) = self.lamps.get(&lamp_id).unwrap().top {
            self.lamps.get_mut(&top_id).unwrap().bottom = Some(lamp_id);
        }
        if let Some(bottom_id) = self.lamps.get(&lamp_id).unwrap().bottom {
            self.lamps.get_mut(&bottom_id).unwrap().top = Some(lamp_id);
        }
        if let Some(left_id) = self.lamps.get(&lamp_id).unwrap().left {
            self.lamps.get_mut(&left_id).unwrap().right = Some(lamp_id);
        }
        if let Some(right_id) = self.lamps.get(&lamp_id).unwrap().right {
            self.lamps.get_mut(&right_id).unwrap().left = Some(lamp_id);
        }
    }

    fn proc_lamp(&mut self, lamp_id: usize) {
        let links = self.get_free_links(lamp_id);

        if links.is_empty() {
            return;
        }

        let link_count = self.lamps.get(&lamp_id).unwrap().connections.len();

        println!(
            "Processing lamp {:?} with {} links and {} free links: {:?}",
            self.lamps.get(&lamp_id),
            link_count,
            links.len(),
            links
        );

        match link_count {
            4 => {
                // inner lamp, should have all sides connected
                // left and top needs to be set, we process from top-left to bottom-right corner
                assert!(self.lamps.get(&lamp_id).unwrap().left.is_some());
                assert!(self.lamps.get(&lamp_id).unwrap().top.is_some());

                // get candidates for bottom lamp
                let left_id = self.lamps.get(&lamp_id).unwrap().left.unwrap();
                let left_bottom_id = self.lamps.get(&left_id).unwrap().bottom.unwrap();
                let left_bottom_links = self.get_free_links(left_bottom_id);

                // intersect left_bottom_links with links to find the common free link
                let common_link = *links
                    .iter()
                    .find(|&&link| left_bottom_links.contains(&link))
                    .unwrap();
                // assign the common link to the bottom of the current lamp
                self.lamps.get_mut(&lamp_id).unwrap().bottom = Some(common_link);

                // assign the remaining link to the right of the current lamp
                let right_link = *links.iter().find(|&&link| link != common_link).unwrap();
                self.lamps.get_mut(&lamp_id).unwrap().right = Some(right_link);
            }
            3 => {
                // edge lamp

                if links.len() == 1 {
                    // right side edge
                    assert!(self.lamps.get(&lamp_id).unwrap().bottom.is_none());
                    self.lamps.get_mut(&lamp_id).unwrap().bottom = Some(links[0]);
                }

                if links.len() == 2 {
                    if self.lamps.get(&lamp_id).unwrap().left.is_some() {
                        // top edge
                        // get candidates for bottom lamp
                        let left_id = self.lamps.get(&lamp_id).unwrap().left.unwrap();
                        let left_bottom_id = self.lamps.get(&left_id).unwrap().bottom.unwrap();
                        let left_bottom_links = self.get_free_links(left_bottom_id);

                        // intersect left_bottom_links with links to find the common free link
                        let common_link = *links
                            .iter()
                            .find(|&&link| left_bottom_links.contains(&link))
                            .unwrap();
                        // assign the common link to the bottom of the current lamp
                        self.lamps.get_mut(&lamp_id).unwrap().bottom = Some(common_link);

                        // assign the remaining link to the right of the current lamp
                        let right_link = *links.iter().find(|&&link| link != common_link).unwrap();
                        self.lamps.get_mut(&lamp_id).unwrap().right = Some(right_link);
                    } else {
                        // left edge
                        assert!(self.lamps.get(&lamp_id).unwrap().top.is_some());

                        let top_id = self.lamps.get(&lamp_id).unwrap().top.unwrap();
                        let top_right_id = self.lamps.get(&top_id).unwrap().right.unwrap();
                        let right_id = self.lamps.get(&top_right_id).unwrap().bottom.unwrap();

                        // assign the right of the current lamp
                        self.lamps.get_mut(&lamp_id).unwrap().right = Some(right_id);

                        // assign the remaining link to the bottom of the current lamp
                        let bottom_link = *links.iter().find(|&&link| link != right_id).unwrap();
                        self.lamps.get_mut(&lamp_id).unwrap().bottom = Some(bottom_link);
                    }
                } else {
                    eprint!(
                        "Unexpected number of free links for edge lamp {:?}: {}",
                        self.lamps.get(&lamp_id),
                        links.len()
                    );
                    exit(1);
                }
            }
            2 => {
                // corner lamp
                assert!(self.lamps.get(&lamp_id).unwrap().left.is_some());
                if links.len() == 1 {
                    // set free link as bottom link
                    self.lamps.get_mut(&lamp_id).unwrap().bottom = Some(links[0]);
                }
            }
            _ => {
                eprint!(
                    "Unexpected free link count for lamp {:?}",
                    self.lamps.get(&lamp_id)
                );
                exit(1);
            }
        }

        self.update_link_partners(lamp_id);

        println!("Processed lamp: {:?}", self.lamps.get(&lamp_id));
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let top_left = self.top_left_corner.unwrap();
        let lamps = &self.lamps;

        let mut current = Some(top_left);
        let mut start_of_next_row = lamps.get(&top_left).and_then(|lamp| lamp.bottom);

        while let Some(id) = current {
            write!(f, "{}", id)?;
            current = lamps.get(&id).and_then(|lamp| lamp.right);
            if current.is_none() {
                write!(f, "\n")?;
                current = start_of_next_row;
                start_of_next_row = current
                    .and_then(|c| lamps.get(&c))
                    .and_then(|lamp| lamp.bottom);
            } else {
                write!(f, " - ")?;
            }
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

    let file = &args[1];
    let input = std::fs::read_to_string(file).unwrap();

    let lines = input.lines().collect::<Vec<&str>>();

    let grid = Grid::from_lines(lines);

    println!("Grid:\n{}", grid);
}
