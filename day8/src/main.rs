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
    if params.length == 0 {
        return String::new();
    }

    let mut generated: Vec<char> = params.seed.chars().collect();

    let mut pos = 0;

    while generated.len() < params.start + params.length - 1 {
        let window_end = pos * 2 + 1;
        assert!(
            window_end <= generated.len(),
            "Seed is too short to generate the next window"
        );
        for index in (pos..window_end).rev() {
            generated.push(generated[index]);
        }
        pos += 1;
    }

    generated[params.start - 1..params.start - 1 + params.length]
        .iter()
        .collect()
}

fn generate_password_fast(params: &PasswordParameters) -> String {
    if params.length == 0 {
        return String::new();
    }

    let pass_start = params.start - 1;
    let pass_end = pass_start + params.length;

    let seed: Vec<char> = params.seed.chars().collect();

    /*
     * For a zero-based position i outside the seed:
     * - Set k = i - seed_length.
     * - Find the block number n such that n(n−1)/2 ≤ k < n(n+1)/2.
     * - Calculate the offset within that block: offset = k - n(n−1)/2.
     * - Trace back to i = 2n - 2 - offset.
     * - Repeat until i is inside the seed.
     */

    (pass_start..pass_end)
        .map(|mut index| {
            while index >= seed.len() {
                let offset_from_seed = (index - seed.len()) as u128;
                // Block n starts at triangular number n * (n - 1) / 2.
                let discriminant = offset_from_seed
                    .checked_mul(8)
                    .and_then(|value| value.checked_add(1))
                    .expect("Password position is too large");
                let block = discriminant.isqrt().div_ceil(2);
                let offset_in_block = offset_from_seed - block * (block - 1) / 2;
                index = usize::try_from(2 * block - 2 - offset_in_block)
                    .expect("Password position is too large");
            }
            seed[index]
        })
        .collect()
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

    let mut parameters = PasswordParameters::from_lines(&lines);
    println!("{:?}", parameters);

    let password = generate_password(&parameters);
    println!("Generated password: {}", password);

    parameters.start = parameters
        .start
        .checked_add(100000000000000)
        .expect("Password start is too large");
    println!("{:?}", parameters);

    let password = generate_password_fast(&parameters);
    println!("Generated password: {}", password);
}
