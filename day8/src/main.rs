use std::{collections::HashMap, env};

#[derive(Debug, Clone)]
struct PasswordParameters {
    seed: String,
    start: usize,
    length: usize,
}

impl PasswordParameters {
    fn from_lines(lines: &[&str]) -> Self {
        let values = lines
            .iter()
            .map(|l| {
                let parts = l.split(":").collect::<Vec<&str>>();
                let key: String = if parts.len() > 2 {
                    parts[..parts.len() - 1].join(" ").trim().to_string()
                } else {
                    parts[0].trim().to_string()
                };

                (key, parts.last().unwrap().trim().to_string())
            })
            .fold(HashMap::new(), |mut acc, (k, v)| {
                acc.insert(k, v);
                acc
            });

        Self {
            seed: values.get("Seed").unwrap().to_string(),
            start: values
                .get("Password start")
                .unwrap()
                .parse::<usize>()
                .unwrap(),
            length: values
                .get("Password length")
                .unwrap()
                .parse::<usize>()
                .unwrap(),
        }
    }
}

fn generate_password(params: &PasswordParameters) -> String {
    let mut generated = params.seed.clone();

    let mut pos = 0;
    while generated.len() < params.start + params.length {
        let extension = generated[pos..(pos + 1 + pos)]
            .chars()
            .rev()
            .collect::<String>();
        generated.push_str(&extension);
        pos += 1;
    }

    generated[params.start - 1..params.start - 1 + params.length].to_string()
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

    let parameters = PasswordParameters::from_lines(&lines);
    println!("{:?}", parameters);

    let password = generate_password(&parameters);
    println!("Generated password: {}", password);
}
