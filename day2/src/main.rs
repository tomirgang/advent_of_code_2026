use std::collections::HashMap;
use std::env;

static SEQ: &str = "oygbvr";

fn distance(program: &str) -> usize {
    let mut seq = SEQ.chars().into_iter().cycle();
    let mut steps = 0;

    for p in program.chars() {
        for s in seq.by_ref() {
            if s == p {
                steps += 1;
                break;
            }
            steps += 1;
        }
    }

    steps
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <input>", args[0]);
        return;
    }

    let mut seq = SEQ.chars().into_iter().cycle();

    let file = &args[1];
    let program = std::fs::read_to_string(file).unwrap();
    let program = program.trim();

    let steps = distance(program);
    println!("Total steps: {}", steps);

    let counts = program
        .chars()
        .into_iter()
        .fold(HashMap::new(), |mut m, c| {
            *m.entry(c).or_insert(0) += 1;
            m
        });

    let mut optimized_prog = String::new();

    for p in SEQ.chars().rev() {
        let count = counts.get(&p).unwrap_or(&0);
        for _ in 0..*count {
            optimized_prog.push(p);
        }
    }

    println!("Optimized program: {}", optimized_prog);

    let optimized_steps = distance(&optimized_prog);
    println!("Optimized steps: {}", optimized_steps);
}
