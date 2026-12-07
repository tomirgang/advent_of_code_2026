use itertools::Itertools;
use std::{collections::HashMap, env, fmt::Display};

#[derive(Debug, Clone, Copy)]
enum Operation {
    NUMBER(usize),
    MULTIPLY(usize),
    DIVIDE(usize),
    REPLACE(usize, usize),
    OCTAL,
    BACKSPACE,
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operation::NUMBER(n) => write!(f, "{}", n),
            Operation::MULTIPLY(n) => write!(f, "*{}", n),
            Operation::DIVIDE(n) => write!(f, "/{}", n),
            Operation::REPLACE(from, to) => write!(f, "{}->{}", from, to),
            Operation::OCTAL => write!(f, "o"),
            Operation::BACKSPACE => write!(f, "b"),
        }
    }
}

fn calculate(operations: &Vec<Operation>) -> usize {
    let mut result = 0;

    for op in operations {
        match op {
            Operation::NUMBER(n) => {
                if result == 0 {
                    result = *n;
                } else {
                    let mut digits: Vec<char> = result.to_string().chars().collect();
                    digits.push(std::char::from_digit(*n as u32, 10).unwrap());
                    result = digits.iter().collect::<String>().parse::<usize>().unwrap();
                }
            }
            Operation::MULTIPLY(n) => result *= *n,
            Operation::DIVIDE(n) => result /= *n,
            Operation::REPLACE(from, to) => {
                let mut digits: Vec<char> = result.to_string().chars().collect();
                for d in &mut digits {
                    if d.to_digit(10).unwrap() as usize == *from {
                        *d = std::char::from_digit(*to as u32, 10).unwrap();
                    }
                }
                result = digits.iter().collect::<String>().parse::<usize>().unwrap();
            }
            Operation::OCTAL => {
                let octal_str = format!("{:o}", result);
                result = octal_str.parse::<usize>().unwrap();
            }
            Operation::BACKSPACE => {
                let mut digits: Vec<char> = result.to_string().chars().collect();
                digits.pop();
                result = if digits.is_empty() {
                    0
                } else {
                    digits.iter().collect::<String>().parse::<usize>().unwrap()
                };
            }
        }
    }
    result
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        return;
    }

    let file = &args[1];
    let content = std::fs::read_to_string(file).unwrap();
    let buttons = content
        .trim()
        .split(" ")
        .map(|b| b.trim())
        .filter(|b| !b.is_empty())
        .map(|b| &b[1..b.len() - 1])
        .map(|b| {
            if let Ok(num) = b.parse::<usize>() {
                Operation::NUMBER(num)
            } else {
                match &b[..1] {
                    "*" => {
                        let factor = b[1..].parse::<usize>().unwrap();
                        Operation::MULTIPLY(factor)
                    }
                    "/" => {
                        let divisor = b[1..].parse::<usize>().unwrap();
                        Operation::DIVIDE(divisor)
                    }
                    "o" => Operation::OCTAL,
                    "b" => Operation::BACKSPACE,
                    _ => {
                        if b.contains("->") {
                            let parts: Vec<&str> = b.split("->").collect();
                            let from = parts[0].parse::<usize>().unwrap();
                            let to = parts[1].parse::<usize>().unwrap();
                            Operation::REPLACE(from, to)
                        } else {
                            panic!("Unknown operation: {}", b)
                        }
                    }
                }
            }
        })
        .collect::<Vec<Operation>>();

    println!("{:?}", buttons);

    let mut words: Vec<Vec<Operation>> = buttons.iter().map(|&b| vec![b]).collect();

    for i in 2..=3 {
        let additional_words: Vec<Vec<Operation>> = (0..i)
            .map(|_| buttons.iter())
            .multi_cartesian_product()
            .map(|ops| ops.into_iter().cloned().collect())
            .collect();
        words.extend(additional_words);
    }

    println!("Found {} words", words.len());

    let mut numbers: HashMap<usize, Vec<Vec<Operation>>> = HashMap::new();

    for word in &words {
        let result = calculate(word);
        println!("{:?}: {}", word, result);
        numbers
            .entry(result)
            .or_insert(Vec::new())
            .push(word.clone());
    }

    let keys = numbers.keys().cloned().sorted().collect::<Vec<usize>>();
    println!("Keys: {:?}", keys);

    let sum = keys.iter().sum::<usize>();
    println!("Sum: {}", sum);
}

mod tests {
    use super::*;

    #[test]
    fn no_button() {
        assert_eq!(calculate(&Vec::new()), 0);
    }

    #[test]
    fn one_button() {
        assert_eq!(calculate(&vec![Operation::NUMBER(9)]), 9);
    }

    #[test]
    fn calulcations() {
        let tests = vec![
            (
                1,
                vec![Operation::NUMBER(9), Operation::OCTAL, Operation::BACKSPACE],
            ),
            (
                2,
                vec![
                    Operation::NUMBER(9),
                    Operation::DIVIDE(2),
                    Operation::DIVIDE(2),
                ],
            ),
            (4, vec![Operation::NUMBER(9), Operation::DIVIDE(2)]),
            (
                5,
                vec![Operation::NUMBER(9), Operation::OCTAL, Operation::DIVIDE(2)],
            ),
            (
                8,
                vec![
                    Operation::NUMBER(9),
                    Operation::MULTIPLY(9),
                    Operation::BACKSPACE,
                ],
            ),
            (9, vec![Operation::NUMBER(9)]),
            (11, vec![Operation::NUMBER(9), Operation::OCTAL]),
            (
                13,
                vec![Operation::NUMBER(9), Operation::OCTAL, Operation::OCTAL],
            ),
            (
                36,
                vec![
                    Operation::NUMBER(9),
                    Operation::DIVIDE(2),
                    Operation::MULTIPLY(9),
                ],
            ),
            (
                40,
                vec![
                    Operation::NUMBER(9),
                    Operation::MULTIPLY(9),
                    Operation::DIVIDE(2),
                ],
            ),
            (
                49,
                vec![
                    Operation::NUMBER(9),
                    Operation::NUMBER(9),
                    Operation::DIVIDE(2),
                ],
            ),
            (81, vec![Operation::NUMBER(9), Operation::MULTIPLY(9)]),
            (
                89,
                vec![
                    Operation::NUMBER(9),
                    Operation::MULTIPLY(9),
                    Operation::REPLACE(1, 9),
                ],
            ),
            (99, vec![Operation::NUMBER(9), Operation::NUMBER(9)]),
            (
                119,
                vec![Operation::NUMBER(9), Operation::OCTAL, Operation::NUMBER(9)],
            ),
            (
                121,
                vec![
                    Operation::NUMBER(9),
                    Operation::MULTIPLY(9),
                    Operation::OCTAL,
                ],
            ),
            (
                143,
                vec![Operation::NUMBER(9), Operation::NUMBER(9), Operation::OCTAL],
            ),
            (
                729,
                vec![
                    Operation::NUMBER(9),
                    Operation::MULTIPLY(9),
                    Operation::MULTIPLY(9),
                ],
            ),
            (
                819,
                vec![
                    Operation::NUMBER(9),
                    Operation::MULTIPLY(9),
                    Operation::NUMBER(9),
                ],
            ),
            (
                891,
                vec![
                    Operation::NUMBER(9),
                    Operation::NUMBER(9),
                    Operation::MULTIPLY(9),
                ],
            ),
            (
                999,
                vec![
                    Operation::NUMBER(9),
                    Operation::NUMBER(9),
                    Operation::NUMBER(9),
                ],
            ),
        ];
        for (expected, ops) in tests {
            assert_eq!(calculate(&ops), expected);
        }
    }
}
