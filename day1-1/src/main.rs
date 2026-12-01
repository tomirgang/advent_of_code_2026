use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <FILE>", args[0]);
        return Ok(());
    }

    let file = &args[1];
    let contents = std::fs::read_to_string(file)?;

    let numbers = contents
        .split_ascii_whitespace()
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;

    let counts = numbers
        .iter()
        .fold(std::collections::HashMap::new(), |mut acc, &num| {
            *acc.entry(num).or_insert(0) += 1;
            acc
        });
    let mut sorted: Vec<_> = counts.iter().collect();

    sorted.sort_by_key(|a| a.1);

    let least_common = &sorted[0..3];
    println!("Least common: {:?}", least_common);

    let mult = least_common.iter().fold(1, |m, &v| m * v.0);
    println!("Least: {}", mult);

    sorted.reverse();

    let most_common = &sorted[0..3];
    println!("Most common: {:?}", most_common);

    let mult = most_common.iter().fold(1, |m, &v| m * v.0);
    println!("Most: {}", mult);

    Ok(())
}
