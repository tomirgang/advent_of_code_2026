use std::collections::HashMap;
use std::env;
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

fn line_to_lamps(line: &str) -> Lamp {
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

fn connect_lamps(lamps: &mut HashMap<usize, Lamp>) {
    let edges: Vec<(usize, usize)> = lamps
        .values()
        .flat_map(|lamp| lamp.connections.iter().map(move |&c| (lamp.value, c)))
        .collect();

    for (from, to) in edges {
        let target = lamps.entry(to).or_insert_with(|| Lamp {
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

fn proc_lamp(lamps: &mut HashMap<usize, Lamp>, lamp_id: usize) -> Option<usize> {
    let (top_id, bottom_id, left_id, right_id) = {
        let lamp = lamps.get_mut(&lamp_id).unwrap();

        let mut lamp_connections = lamp.connections.clone();

        if let Some(top_id) = lamp.top {
            lamp_connections.retain(|&c| c != top_id);
        }

        if let Some(bottom_id) = lamp.bottom {
            lamp_connections.retain(|&c| c != bottom_id);
        }

        if let Some(left_id) = lamp.left {
            lamp_connections.retain(|&c| c != left_id);
        }

        match lamp_connections.len() {
            2 => {
                lamp.right = Some(lamp_connections[0]);
                lamp.bottom = Some(lamp_connections[1]);
            }
            1 => {
                lamp.right = Some(lamp_connections[0]);
            }
            _ => {
                eprintln!("Invalid lamp: {:?}", lamp);
                exit(1);
            }
        };

        (
            lamp.top.clone(),
            lamp.bottom.clone(),
            lamp.left.clone(),
            lamp.right.clone(),
        )
    };

    if let Some(top_id) = top_id {
        let mut top_lamp = lamps.get_mut(&top_id).unwrap();
        top_lamp.bottom = Some(top_id);
    }

    if lamp.right.is_some() {
        return lamp.right;
    }
    lamp.bottom
}

fn sort_lamps(lamps: &mut HashMap<usize, Lamp>) {
    let first_corner_id = lamps
        .values()
        .find(|lamp| lamp.connections.len() == 2)
        .unwrap()
        .value;

    let mut current = first_corner_id;

    loop {
        let next = proc_lamp(lamps, current);
        if let Some(next_id) = next {
            current = next_id;
        } else {
            break;
        }
    }

    print_map(lamps, first_corner_id);
}

fn print_map(lamps: &HashMap<usize, Lamp>, top_left: usize) {
    let mut current = Some(top_left);
    let mut start_of_next_row = lamps.get(&top_left).and_then(|lamp| lamp.bottom);

    while let Some(id) = current {
        print!("{}", id);
        current = lamps.get(&id).and_then(|lamp| lamp.right);
        if current.is_none() {
            println!();
            current = start_of_next_row;
            start_of_next_row = current
                .and_then(|c| lamps.get(&c))
                .and_then(|lamp| lamp.bottom);
        } else {
            print!(" - ");
        }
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

    let mut lamps = HashMap::new();

    for line in lines {
        let lamp = line_to_lamps(line);
        println!(
            "Added lamp with value: {}: connections: {:?}",
            lamp.value, lamp.connections
        );
        lamps.insert(lamp.value, lamp);
    }

    connect_lamps(&mut lamps);

    sort_lamps(&mut lamps);
}
