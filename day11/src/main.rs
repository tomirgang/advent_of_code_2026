use num_bigint::BigInt;
use regex::Regex;
use std::env;
use std::fmt::Display;

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
enum Condition {
    LARGER(BigInt),
    SMALLER(BigInt),
}

impl Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Condition::LARGER(v) => write!(f, "LARGER({})", v),
            Condition::SMALLER(v) => write!(f, "SMALLER({})", v),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
enum Instruction {
    PLUS(BigInt, Option<Condition>),
    MINUS(BigInt, Option<Condition>),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::PLUS(v, Some(cond)) => write!(f, "PLUS({}, if {})", v, cond),
            Instruction::PLUS(v, None) => write!(f, "PLUS({})", v),
            Instruction::MINUS(v, Some(cond)) => write!(f, "MINUS({}, if {})", v, cond),
            Instruction::MINUS(v, None) => write!(f, "MINUS({})", v),
        }
    }
}

fn parse_instructions(lines: Vec<&str>) -> Vec<Instruction> {
    let re_plus = Regex::new(r"acc = acc \+ (?P<value>[+-]?\d+)").unwrap();
    let re_minus = Regex::new(r"acc = (?P<value>[+-]?\d+) - acc").unwrap();
    let re_condition_larger = Regex::new(r"\s*acc > (?P<value>[+-]?\d+)\s*").unwrap();
    let re_condition_smaller = Regex::new(r"\s*acc < (?P<value>[+-]?\d+)\s*").unwrap();

    let instructions = lines
        .into_iter()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let parts = l.split("if").collect::<Vec<&str>>();

            println!("Parsing line: {}", l);

            let mut instruction = if let Some(caps) = re_plus.captures(parts[0].trim()) {
                let value: BigInt = caps["value"].parse().unwrap();
                Instruction::PLUS(value, None)
            } else if let Some(caps) = re_minus.captures(parts[0].trim()) {
                let value: BigInt = caps["value"].parse().unwrap();
                Instruction::MINUS(value, None)
            } else {
                panic!("Unrecognized instruction format: {}", l);
            };

            if parts.len() > 1 {
                let condition_str = parts[1].trim();
                if let Some(caps) = re_condition_larger.captures(condition_str) {
                    let value: BigInt = caps["value"].parse().unwrap();
                    instruction = match instruction {
                        Instruction::PLUS(v, _) => {
                            Instruction::PLUS(v, Some(Condition::LARGER(value)))
                        }
                        Instruction::MINUS(v, _) => {
                            Instruction::MINUS(v, Some(Condition::LARGER(value)))
                        }
                    };
                } else if let Some(caps) = re_condition_smaller.captures(condition_str) {
                    let value: BigInt = caps["value"].parse().unwrap();
                    instruction = match instruction {
                        Instruction::PLUS(v, _) => {
                            Instruction::PLUS(v, Some(Condition::SMALLER(value)))
                        }
                        Instruction::MINUS(v, _) => {
                            Instruction::MINUS(v, Some(Condition::SMALLER(value)))
                        }
                    };
                }
            }

            println!("Parsed instruction: {}", instruction);

            instruction
        })
        .collect::<Vec<Instruction>>();
    instructions
}

fn execute(instruction: &Instruction, acc: &mut BigInt) {
    match instruction {
        Instruction::PLUS(v, Some(Condition::LARGER(c))) => {
            if &*acc > c {
                *acc += v;
            }
        }
        Instruction::PLUS(v, Some(Condition::SMALLER(c))) => {
            if &*acc < c {
                *acc += v;
            }
        }
        Instruction::PLUS(v, None) => {
            *acc += v;
        }
        Instruction::MINUS(v, Some(Condition::LARGER(c))) => {
            if &*acc > c {
                *acc = v - &*acc;
            }
        }
        Instruction::MINUS(v, Some(Condition::SMALLER(c))) => {
            if &*acc < c {
                *acc = v - &*acc;
            }
        }
        Instruction::MINUS(v, None) => {
            *acc = v - &*acc;
        }
    }
}

fn compute(instructions: &[Instruction], initial_acc: BigInt) -> BigInt {
    let mut acc = initial_acc;
    for instruction in instructions {
        println!("Accumulator: {}", acc);
        println!("{}", instruction);
        execute(instruction, &mut acc);
    }
    acc
}

#[derive(Debug, PartialEq, Eq)]
struct Interval {
    start: BigInt,
    end: BigInt,
}

impl Interval {
    fn constrained(mut self, condition: &Condition, matches: bool) -> Option<Self> {
        match (condition, matches) {
            (Condition::LARGER(c), true) => self.start = self.start.max(c + 1),
            (Condition::LARGER(c), false) => self.end = self.end.min(c.clone()),
            (Condition::SMALLER(c), true) => self.end = self.end.min(c - 1),
            (Condition::SMALLER(c), false) => self.start = self.start.max(c.clone()),
        }
        (self.start <= self.end).then_some(self)
    }
}

fn reverse_compute(instructions: &[Instruction], target: BigInt) -> Vec<Interval> {
    let mut intervals = vec![Interval {
        start: target.clone(),
        end: target,
    }];

    for instruction in instructions.iter().rev() {
        let mut next = Vec::new();
        for interval in intervals {
            // Berechnung des Vorgängerwertes
            let (previous, condition) = match instruction {
                Instruction::PLUS(v, condition) => (
                    Interval {
                        start: &interval.start - v,
                        end: &interval.end - v,
                    },
                    condition,
                ),
                Instruction::MINUS(v, condition) => (
                    Interval {
                        start: v - &interval.end,
                        end: v - &interval.start,
                    },
                    condition,
                ),
            };

            if let Some(condition) = condition {
                // Eine bedingte Anweisung hat zwei mögliche Vorgänger:
                // 1. Übersprungen: x = y
                // 2. Ausgeführt: x liegt in previous.
                //
                // constrained schneidet den Bereich entsprechend zu
                // x < c auf hoechstens c - 1 (wahr) bzw. mindestens c (falsch).
                // Ein leerer Schnitt ergibt None und fügt durch extend nichts hinzu.
                next.extend(interval.constrained(condition, false));
                next.extend(previous.constrained(condition, true));
            } else {
                next.push(previous);
            }
        }

        // Nach dem Sortieren kann ein Bereich nur das letzte Ausgabeintervall
        // überlappen oder direkt daran anschließen.
        next.sort_unstable_by(|a, b| a.start.cmp(&b.start));
        intervals = Vec::<Interval>::new();
        for interval in next {
            if let Some(last) = intervals.last_mut() {
                if interval.start <= &last.end + 1 {
                    if interval.end > last.end {
                        last.end = interval.end;
                    }
                    continue;
                }
            }
            intervals.push(interval);
        }
    }
    // Die sortierten Intervalle sind disjunkt und nicht direkt benachbart.
    // Sie enthalten genau alle gesuchten Startwerte. Ihre Anzahl lässt sich
    // als Summe von end - start + 1 bestimmen, ohne Einzelwerte aufzuzählen.
    intervals
}

fn count_intervals(intervals: &[Interval]) -> BigInt {
    intervals.iter().fold(BigInt::from(0), |total, interval| {
        total + &interval.end - &interval.start + 1
    })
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

    let instructions = parse_instructions(lines);

    let result = compute(&instructions, 2026.into());
    println!("Result: {}", result);

    let reverse_results = reverse_compute(&instructions, 2026.into());
    println!(
        "Number of Reverse Results: {}",
        count_intervals(&reverse_results)
    );
}
