use regex::Regex;
use std::collections::HashMap;
use std::env;
use std::fmt::{self, Display, Formatter};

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

fn parse_instructions(lines: Vec<&str>) -> HashMap<String, Instruction> {
    let re_absolute = Regex::new(r"(?P<name>\w+)\s*is at\s*(?P<x>\d+),(?P<y>\d+)").unwrap();
    let re_relative =
        Regex::new(r"(?P<name>\w+)\s*is\s*(?P<x>[+-]?\d+),(?P<y>[+-]?\d+)\s*from\s*(?P<ref>\w+)")
            .unwrap();
    let re_between =
        Regex::new(r"(?P<name>\w+)\s*is between\s*(?P<ref1>\w+)\s*and\s*(?P<ref2>\w+)").unwrap();

    lines
        .into_iter()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let instruction = if let Some(caps) = re_absolute.captures(l) {
                let name = &caps["name"];
                let x: i32 = caps["x"].parse().unwrap();
                let y: i32 = caps["y"].parse().unwrap();
                println!("Name: {name}, X: {x}, Y: {y}");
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
                println!("Name: {name}, X: {x}, Y: {y}, Ref: {reference}");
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
                println!("Name: {name}, Ref1: {ref1}, Ref2: {ref2}");
                Instruction {
                    name: name.to_string(),
                    point: None,
                    vector: None,
                    instruction_type: Type::MIDDLE(ref1.to_string(), ref2.to_string()),
                }
            } else {
                panic!("Unrecognized instruction format: {}", l);
            };

            (instruction.name.clone(), instruction)
        })
        .collect::<HashMap<_, _>>()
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

    let line_cnt = lines.len();

    let mut instructions = parse_instructions(lines);

    println!("{} == {}", line_cnt, instructions.len());
    assert!(line_cnt == instructions.len());

    let mut incomplete_instructions = instructions
        .iter()
        .filter(|(_, instr)| {
            matches!(
                instr.instruction_type,
                Type::RELATIVE(_) | Type::MIDDLE(_, _)
            )
        })
        .map(|(_name, instr)| instr.clone())
        .collect::<Vec<_>>();

    let mut last_incomplete_count = incomplete_instructions.len();
    loop {
        if incomplete_instructions.is_empty() {
            break;
        }

        for instr in &incomplete_instructions {
            match &instr.instruction_type {
                Type::RELATIVE(reference) => {
                    if let Some(ref_instr) = instructions.get(reference) {
                        if let Some(point) = ref_instr.point.clone() {
                            let relative = instr.vector.clone().unwrap();
                            let resolved_point = Vector {
                                x: point.x + relative.x,
                                y: point.y + relative.y,
                            };
                            println!(
                                "Resolved {} to ({}, {})",
                                &instr.name, &resolved_point.x, &resolved_point.y
                            );
                            instructions.get_mut(&instr.name).unwrap().point = Some(resolved_point);
                        }
                    }
                }
                Type::MIDDLE(ref1, ref2) => {
                    if let (Some(ref_instr1), Some(ref_instr2)) =
                        (instructions.get(ref1), instructions.get(ref2))
                    {
                        if let (Some(point1), Some(point2)) =
                            (ref_instr1.point.clone(), ref_instr2.point.clone())
                        {
                            let resolved_point = Vector {
                                x: (point1.x + point2.x) / 2,
                                y: (point1.y + point2.y) / 2,
                            };
                            println!(
                                "Resolved {} to ({}, {})",
                                &instr.name, &resolved_point.x, &resolved_point.y
                            );
                            instructions.get_mut(&instr.name).unwrap().point = Some(resolved_point);
                        }
                    }
                }
                _ => {}
            }
        }

        incomplete_instructions = instructions
            .iter()
            .filter(|(_, instr)| instr.point.is_none())
            .map(|(_name, instr)| instr.clone())
            .collect::<Vec<_>>();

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

        if instructions.get("SHOVEL").is_some()
            && instructions.get("SHOVEL").unwrap().point.is_some()
            && instructions.get("X").is_some()
            && instructions.get("X").unwrap().point.is_some()
        {
            break;
        }
    }

    if let Some(shovel) = instructions
        .get("SHOVEL")
        .and_then(|instr| instr.point.clone())
    {
        println!("The SHOVEL is at {},{}", shovel.x, shovel.y);
    }

    if let Some(x) = instructions.get("X") {
        if let Some(point) = x.point.clone() {
            println!("The barrel is at {},{}", point.x, point.y);
        } else {
            println!("The barrel is not located. {:?}", &x);
            let mut current = x.clone();
            while current.point.is_none() {
                println!("{:?}", &current);
                match current.instruction_type {
                    Type::ABSOLUTE => {
                        break;
                    }
                    Type::RELATIVE(ref1) => {
                        if let Some(next) = instructions.get(&ref1) {
                            current = next.clone();
                        } else {
                            println!("Cannot resolve RELATIVE instruction for {}", ref1);
                            break;
                        }
                    }
                    Type::MIDDLE(ref1, _ref2) => {
                        if let Some(next) = instructions.get(&ref1) {
                            current = next.clone();
                        } else {
                            println!("Cannot resolve MIDDLE instruction for {}", ref1);
                            break;
                        }
                    }
                }
            }
        }
    } else {
        println!("The location X is not known.")
    }
}
