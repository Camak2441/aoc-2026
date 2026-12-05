use std::fmt;
use std::collections::HashMap;

mod number;
use crate::number::*;

fn main() -> std::io::Result<()> {
    let q = std::env::args().nth(1).map(|x| x.parse()).unwrap_or(Ok(0)).unwrap_or(0);

    let operations = parse_operations(std::fs::read_to_string("input.txt")?);
    let mut curr_reachable = HashMap::<u32, Number>::new();
    let mut prev_reachable = HashMap::<u32, Number>::new();

    prev_reachable.insert(0, 0.into());

    match q {
        0 => {
            for _ in 0..3 {
                for (_, val) in prev_reachable.iter() {
                    for operation in operations.iter() {
                        let result = operation.apply(val);
                        if !curr_reachable.contains_key(&result.value) {
                            curr_reachable.insert(result.value, result);
                        }
                    }
                }
                (prev_reachable, curr_reachable) = (curr_reachable, prev_reachable);
                curr_reachable.clear();
            }

            Ok(println!("{}", prev_reachable.keys().fold(0, |acc, x| acc + x)))
        },
        1 => {
            loop {
                let mut added = false;
                for (key, val) in prev_reachable.iter() {
                    curr_reachable.insert(*key, val.clone());
                    for operation in operations.iter() {
                        let result = operation.apply(val);
                        if result.len_digits() <= 4 && !prev_reachable.contains_key(&result.value) {
                            curr_reachable.insert(result.value, result);
                            added = true;
                        }
                    }
                }

                (prev_reachable, curr_reachable) = (curr_reachable, prev_reachable);
                curr_reachable.clear();

                if !added {
                    break
                }
            }

            Ok(println!("{}", prev_reachable.keys().fold(0, |acc, x| acc + x)))
        }
        _ => Err(std::io::Error::other("Unknown question")),
    }
}

fn parse_operations(s: String) -> Vec<Operation> {
    let mut operations = vec![];

    for operation in s.split(' ') {
        if operation.chars().nth(0) == Some('[') && operation.chars().last() == Some(']') {
            operations.push(parse_operation(&operation[1..operation.len() - 1].into()));
        }
    }

    operations
}

enum Operation {
    Append { a: Number },
    Multiply { factor: u32 },
    Divide { factor: u32 },
    Replace { a: Number, b: Number },
    Octal,
    Backspace,
}

impl Operation {
    pub fn apply(&self, operand: &Number) -> Number {
        match self {
            Self::Append { a } => operand.append(a),
            Self::Multiply { factor } => operand.multiply(factor),
            Self::Divide { factor } => operand.divide(factor),
            Self::Replace { a, b } => operand.replace(a, b),
            Self::Octal => operand.octal(),
            Self::Backspace => operand.backspace(),
        }
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[")?;
        match self {
            Operation::Append { a } => write!(f, "{}", a.value)?,
            Operation::Multiply { factor } => write!(f, "*{}", factor)?,
            Operation::Divide { factor } => write!(f, "/{}", factor)?,
            Operation::Replace { a, b } => {
                write!(f, "{}", a.value)?;
                write!(f, "->")?;
                write!(f, "{}", b.value)?
            },
            Operation::Octal => write!(f, "oct")?,
            Operation::Backspace => write!(f, "bksp")?,
        }
        write!(f, "]")
    }
}

fn parse_to_number(s: &String, start_index: usize) -> u32 {
    let mut result: u32 = 0;
    for i in start_index..s.len() {
        if let Some(c) = s.chars().nth(i) && let Some(digit) = "0123456789".find(c) {
            result = result * 10 + digit as u32;
        }
        else {
            break
        }
    }

    result
}

fn parse_to_digits(s: &String, start_index: usize) -> Vec<u8> {
    let mut result = vec![];
    for i in start_index..s.len() {
        if let Some(c) = s.chars().nth(i) && let Some(digit) = "0123456789".find(c) {
            result.push(digit as u8);
        }
        else {
            break
        }
    }

    result
}

fn parse_operation(s: &String) -> Operation {
    if s == "oct" {
        return Operation::Octal
    }
    else if s == "bksp" {
        return Operation::Backspace
    };

    assert!(s.len() > 0, "Empty string is not a valid operation");
    if s.chars().nth(0) == Some('*') {
        return Operation::Multiply { factor: parse_to_number(s, 1) }
    }
    else if s.chars().nth(0) == Some('/') {
        return Operation::Divide { factor: parse_to_number(s, 1) }
    };
    let a = parse_to_digits(s, 0);
    assert!(a.len() > 0, "Invalid operation {}", s);

    if a.len() == s.len() {
        return Operation::Append { a: a.into() }
    };
    assert!(s[a.len()..a.len() + 2] == *"->", "Invalid operation {}", s);

    let b = parse_to_digits(s, a.len() + 2);
    assert!(b.len() > 0, "Invalid operation {}", s);
    Operation::Replace { a: a.into(), b: b.into() }
}
