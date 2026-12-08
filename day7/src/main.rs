use regex::Regex;
use std::collections::HashMap;
use std::env;
use std::fmt::{self, Display, Formatter};
use std::hash::Hash;

#[derive(Clone, Debug)]
struct Vector {
    x: i32,
    y: i32,
}

impl Display for Vector {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Clone, Debug)]
enum Type {
    ABSOLUTE,
    RELATIVE(String),
    MIDDLE(String, String),
}

#[derive(Clone, Debug)]
struct Instruction {
    name: String,
    point: Option<Vector>,
    vector: Option<Vector>,
    instruction_type: Type,
}

impl Display for Instruction {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match &self.instruction_type {
            Type::ABSOLUTE => write!(
                f,
                "{} is absolute at {}",
                self.name,
                self.point.clone().unwrap()
            ),
            Type::RELATIVE(reference) => {
                write!(f, "{} is relative to {}", self.name, reference)
            }
            Type::MIDDLE(ref1, ref2) => write!(f, "{} is between {} and {}", self.name, ref1, ref2),
        }
    }
}

fn parse_instructions(lines: Vec<&str>) -> Vec<Instruction> {
    let line_cnt = lines.len();

    let re_absolute = Regex::new(r"(?P<name>\w+)\s*is at\s*(?P<x>\d+),(?P<y>\d+)").unwrap();
    let re_relative =
        Regex::new(r"(?P<name>\w+)\s*is\s*(?P<x>[+-]?\d+),(?P<y>[+-]?\d+)\s*from\s*(?P<ref>\w+)")
            .unwrap();
    let re_between =
        Regex::new(r"(?P<name>\w+)\s*is between\s*(?P<ref1>\w+)\s*and\s*(?P<ref2>\w+)").unwrap();

    let instructions = lines
        .into_iter()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let instruction = if let Some(caps) = re_absolute.captures(l) {
                let name = &caps["name"];
                let x: i32 = caps["x"].parse().unwrap();
                let y: i32 = caps["y"].parse().unwrap();
                Instruction {
                    name: name.to_string(),
                    point: Some(Vector { x, y }),
                    vector: None,
                    instruction_type: Type::ABSOLUTE,
                }
            } else if let Some(caps) = re_relative.captures(l) {
                let name = &caps["name"];
                let x: i32 = caps["x"].parse().unwrap();
                let y: i32 = caps["y"].parse().unwrap();
                let reference = &caps["ref"];
                Instruction {
                    name: name.to_string(),
                    point: None,
                    vector: Some(Vector { x, y }),
                    instruction_type: Type::RELATIVE(reference.to_string()),
                }
            } else if let Some(caps) = re_between.captures(l) {
                let name = &caps["name"];
                let ref1 = &caps["ref1"];
                let ref2 = &caps["ref2"];
                Instruction {
                    name: name.to_string(),
                    point: None,
                    vector: None,
                    instruction_type: Type::MIDDLE(ref1.to_string(), ref2.to_string()),
                }
            } else {
                panic!("Unrecognized instruction format: {}", l);
            };

            instruction
        })
        .collect::<Vec<Instruction>>();

    assert!(instructions.len() == line_cnt);

    instructions
}

fn filter_incomplete_instructions(instructions: &Vec<Instruction>) -> Vec<Instruction> {
    instructions
        .into_iter()
        .filter(|instr| instr.point.is_none())
        .map(|instr| instr.clone())
        .collect::<Vec<_>>()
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

    // parse instructions from lines
    let mut instructions = parse_instructions(lines);

    // find instructions without absolute point
    let mut incomplete_instructions = filter_incomplete_instructions(&instructions);
    println!("Incomplete instructions: {}", incomplete_instructions.len());

    // fill coordinate map with instructions that have absolute points
    let mut coordinate_map: HashMap<String, Vector> = HashMap::new();
    for instr in &instructions {
        if let Some(point) = &instr.point {
            coordinate_map.insert(instr.name.clone(), point.clone());
        }
    }

    // resolve non-absolute instructions
    let mut last_incomplete_count = incomplete_instructions.len();
    loop {
        if incomplete_instructions.is_empty() {
            break;
        }

        for instr in &incomplete_instructions {
            match &instr.instruction_type {
                Type::RELATIVE(reference) => {
                    if let Some(point) = coordinate_map.get(reference) {
                        let relative = instr.vector.clone().unwrap();
                        let resolved_point = Vector {
                            x: point.x + relative.x,
                            y: point.y + relative.y,
                        };
                        coordinate_map.insert(instr.name.clone(), resolved_point);
                    }
                }
                Type::MIDDLE(ref1, ref2) => {
                    if let (Some(point1), Some(point2)) =
                        (coordinate_map.get(ref1), coordinate_map.get(ref2))
                    {
                        let resolved_point = Vector {
                            x: (point1.x + point2.x) / 2,
                            y: (point1.y + point2.y) / 2,
                        };
                        coordinate_map.insert(instr.name.clone(), resolved_point);
                    }
                }
                _ => {
                    panic!("Unsupported instruction: {:?}", &instr);
                }
            }
        }

        // update instructions with resolved points from coordinate_map
        for instruction in &mut instructions {
            if let Some(point) = coordinate_map.get(&instruction.name) {
                instruction.point = Some(point.clone());
            }
        }

        incomplete_instructions = filter_incomplete_instructions(&instructions);

        if incomplete_instructions.len() == last_incomplete_count {
            println!(
                "Cannot resolve all instructions, remaining: {}\n",
                last_incomplete_count
            );
            break;
        } else {
            println!(
                "Incomplete instructions remaining: {}",
                incomplete_instructions.len()
            );
        }

        last_incomplete_count = incomplete_instructions.len();

        if coordinate_map.get("SHOVEL").is_some() && coordinate_map.get("X").is_some() {
            break;
        }
    }

    if let Some(shovel_point) = coordinate_map.get("SHOVEL") {
        println!("The SHOVEL is at {},{}", shovel_point.x, shovel_point.y);
    }

    if let Some(x_point) = coordinate_map.get("X") {
        println!("The barrel is at {},{}", x_point.x, x_point.y);
    } else {
        println!("The location X is not known.")
    }
}
