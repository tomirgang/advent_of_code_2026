use std::collections::HashMap;
use std::env;
use std::fmt;
use std::process::exit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LampType {
    Corner,
    Edge,
    Inner,
}

#[derive(Debug, Clone)]
struct Lamp {
    value: usize,
    top: Option<usize>,
    bottom: Option<usize>,
    left: Option<usize>,
    right: Option<usize>,
    connections: Vec<usize>,
    lamp_type: Option<LampType>,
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
            lamp_type: None,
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
                lamp_type: None,
                connections: Vec::new(),
            });
            if !target.connections.contains(&from) {
                target.connections.push(from);
            }
        }

        for lamp in self.lamps.values_mut() {
            let lamp_type = match lamp.connections.len() {
                2 => Some(LampType::Corner),
                3 => Some(LampType::Edge),
                4 => Some(LampType::Inner),
                _ => None,
            };
        }
    }

    fn connect_lamps(&mut self) {
        let first_corner_id = self
            .lamps
            .values()
            .find(|lamp| lamp.lamp_type == Some(LampType::Corner))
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

        match self.lamps.get(&lamp_id).unwrap().lamp_type.unwrap() {
            LampType::Corner => {
                if links.len() == 1 {
                    let link = links[0];
                    let lamp = self.lamps.get_mut(&lamp_id).unwrap();
                    if lamp.left.is_some() {
                        lamp.bottom = Some(link);
                    } else if lamp.top.is_some() {
                        lamp.right = Some(link);
                    } else {
                        panic!("Unexpected corner lamp configuration: {:?}", lamp);
                    }
                } else {
                    panic!("Corner lamp has more than one free link");
                }
            }
            LampType::Edge => {
                let lamp = self.lamps.get(&lamp_id).unwrap();

                if lamp.top.is_some() && lamp.left.is_some() {
                    // right edge lamp
                    assert!(
                        links.len() == 1,
                        "Right edge lamp should have exactly one free link"
                    );
                    let right_id = links[0];
                    self.lamps.get_mut(&lamp_id).unwrap().right = Some(right_id);
                } else {
                    assert!(
                        links.len() == 2,
                        "Upper and left edge lamp should have exactly two free links"
                    );

                    let bottom_id = if lamp.left.is_some() && lamp.top.is_none() {
                        // upper edge lamp
                        // calculate bottom link
                        let left_bottom_id =
                            self.lamps.get(&lamp.left.unwrap()).unwrap().bottom.unwrap();
                        let left_bottom_free_links = self.get_free_links(left_bottom_id);
                        // get intersection of free links and links
                        links
                            .iter()
                            .cloned()
                            .filter(|x| left_bottom_free_links.contains(x))
                            .next()
                    } else if lamp.top.is_some() && lamp.left.is_none() {
                        // left edge lamp
                        // calculate right link
                        let top_right_id =
                            self.lamps.get(&lamp.top.unwrap()).unwrap().right.unwrap();
                        let top_right_free_links = self.get_free_links(top_right_id);
                        links
                            .iter()
                            .cloned()
                            .filter(|x| top_right_free_links.contains(x))
                            .next()
                    } else {
                        None
                    };

                    assert!(
                        bottom_id.is_some(),
                        "Failed to determine bottom link for edge lamp"
                    );
                }
            }
            LampType::Inner => {
                // Process Inner lamp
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
