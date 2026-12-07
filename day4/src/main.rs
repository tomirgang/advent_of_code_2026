use std::{env, f32::consts::E};

const CANDIDATES: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn fill_gaps(code: &str, len: usize) -> Vec<String> {
    let mut results = Vec::new();

    let mut prefix = code[..len].to_owned();
    if !prefix.contains('?') {
        results.push(prefix);
    } else {
        let mut parts: Vec<String> = vec![prefix.clone()];
        for i in 1..code.len() / len {
            let part = code[i * len..(i + 1) * len].to_owned();
            parts.push(part);
        }

        println!("Parts: {:?}", parts);
    }

    results
}

fn code_to_program(code: &str) -> String {
    // rgbrgbrgbr

    // Search prefix which gives the full string if repeated
    for i in 1..=code.len() {
        let code_list: Vec<String> = fill_gaps(code, i);

        for code in code_list {
            let prefix = &code[..i];
            let repeated = &prefix.repeat(code.len())[..code.len()];

            println!("Checking prefix: {}", prefix);

            if repeated == code {
                return prefix.to_string();
            }
        }
    }
    code.to_string()
}

fn codes_to_programs(codes: &[&str]) -> Vec<String> {
    codes.iter().map(|&code| code_to_program(code)).collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        return;
    }

    let file = &args[1];
    let codes = std::fs::read_to_string(file).unwrap();
    let codes = codes.trim().lines().collect::<Vec<&str>>();

    let programs = codes_to_programs(&codes);

    for (program, code) in programs.iter().zip(codes.iter()) {
        println!("{} -> {}", code, program);
    }
}
