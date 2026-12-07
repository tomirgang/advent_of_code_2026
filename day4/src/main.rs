use std::env;

const CANDIDATES: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn code_to_program(code: &str) -> String {
    let code_chars: Vec<char> = code.chars().collect();

    for i in 1..=code.len() {
        let prefix = &code[..i];

        let prefix: String = if prefix.contains("?") {
            let mut ch: Vec<char> = prefix.chars().collect();
            for i in 0..ch.len() {
                if ch[i] == '?' {
                    let mut j = i + prefix.len();
                    while j < code.len() {
                        if code_chars[j] != '?' {
                            ch[i] = code_chars[j];
                            break;
                        }
                        j += prefix.len();
                    }
                    if ch[i] == '?' {
                        ch[i] = 'r';
                    }
                }
            }
            let prefix: String = ch.iter().collect();
            prefix
        } else {
            prefix.to_string()
        };

        let repeated = &prefix.repeat((code.len() / prefix.len()) + 1)[..code.len()];

        if is_equal(code, repeated) {
            println!("{} == {}", code, repeated);
            return prefix;
        }
    }

    code.to_owned()
}

fn is_equal(code: &str, solution: &str) -> bool {
    let pairs: Vec<(char, char)> = code
        .chars()
        .into_iter()
        .zip(solution.chars().into_iter())
        .collect();

    for (cc, sc) in pairs {
        if cc == '?' {
            continue;
        }
        if cc != sc {
            return false;
        }
    }

    true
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

    let programs_len: usize = programs.iter().map(|p| p.len()).sum();
    println!("Solution: {}", programs_len);

    let big_code = codes.join("");
    let program = code_to_program(&big_code);
    println!("Big program: {}", program);
    println!("Solution 2: {}", program.len());
}
