use std::{collections::HashSet, fs::read_to_string};

use crate::Operations::Octal;

const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

const EXPECTED_PART1: usize = 4268;
const EXPECTED_PART2: usize = 35332647;

fn read_input_file(file_path: &str) -> String {
    let contents = read_to_string(file_path).expect("Exected valid input to file path");
    contents
}

enum Operations {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    RightShift,
}

fn append(value: i32, x: i32) -> i32 {
    if value == 0 {
        x
    } else {
        let new_value: String = value.to_string() + "" + x.to_string().as_str();
        new_value
            .parse::<i32>()
            .expect("Failed parsing string to int")
    }
}

fn multiply(value: i32, x: i32) -> i32 {
    value * x
}

fn divide(value: i32, x: i32) -> i32 {
    value.div_euclid(x)
}

fn to_replace(value: i32, x: (i32, i32)) -> i32 {
    let value_str = value
        .to_string()
        .replace(&x.0.to_string(), &x.1.to_string());
    value_str.parse::<i32>().expect("Failed replacing")
}

fn to_octal(value: i32) -> i32 {
    let octal_val: String = format!("{:o}", value);
    octal_val
        .parse::<i32>()
        .expect("Failing to convert octal to integer")
}

fn shift_right(value: i32) -> i32 {
    value / 10
}

fn part1(contents: &str) -> i32 {
    // BFS
    // Parse input into operations
    let operations: Vec<Operations> = contents
        .split_ascii_whitespace()
        .map(|x| {
            let x = x.trim_start_matches('[').trim_end_matches(']');
            match x {
                "oct" => Operations::Octal,
                "bksp" => Operations::RightShift,
                _ => {
                    if let Some((a, b)) = x.split_once("->") {
                        Operations::Replace(a.parse().unwrap(), b.parse().unwrap())
                    } else if let Some(a) = x.strip_prefix('*') {
                        Operations::Multiply(a.parse().unwrap())
                    } else if let Some(a) = x.strip_prefix('/') {
                        Operations::Divide(a.parse().unwrap())
                    } else {
                        Operations::Append(x.parse().unwrap())
                    }
                }
            }
        })
        .collect();
    let mut visited: HashSet<i32> = HashSet::new();
    visited.insert(0);
    let mut candidates: Vec<i32> = Vec::new();
    candidates.push(0);

    // Repeat 3 times and apply all operations each iteration
    for _ in 1..=3 {
        let mut next_candidates: Vec<i32> = Vec::new();

        for display in candidates {
            for op in operations.iter() {
                let res = match op {
                    Operations::Append(x) => append(display, *x),
                    Operations::Multiply(x) => multiply(display, *x),
                    Operations::Divide(x) => divide(display, *x),
                    Operations::Octal => to_octal(display),
                    Operations::Replace(x, y) => to_replace(display, (*x, *y)),
                    Operations::RightShift => shift_right(display),
                };

                if visited.insert(res) {
                    next_candidates.push(res);
                }
            }
        }

        candidates = next_candidates;
    }

    visited.iter().sum()
}

fn part2(contents: &str) -> i32 {
    // Parse input into operations
    let operations: Vec<Operations> = contents
        .split_ascii_whitespace()
        .map(|x| {
            let x = x.trim_start_matches('[').trim_end_matches(']');
            match x {
                "oct" => Operations::Octal,
                "bksp" => Operations::RightShift,
                _ => {
                    if let Some((a, b)) = x.split_once("->") {
                        Operations::Replace(a.parse().unwrap(), b.parse().unwrap())
                    } else if let Some(a) = x.strip_prefix('*') {
                        Operations::Multiply(a.parse().unwrap())
                    } else if let Some(a) = x.strip_prefix('/') {
                        Operations::Divide(a.parse().unwrap())
                    } else {
                        Operations::Append(x.parse().unwrap())
                    }
                }
            }
        })
        .collect();
    let mut visited: HashSet<i32> = HashSet::new();
    visited.insert(0);
    let mut candidates: Vec<i32> = Vec::new();
    candidates.push(0);

    // Repeat until exhausation and apply all operations each iteration
    while !candidates.is_empty() {
        let mut next_candidates: Vec<i32> = Vec::new();

        for display in candidates {
            for op in operations.iter() {
                let res = match op {
                    Operations::Append(x) => append(display, *x),
                    Operations::Multiply(x) => multiply(display, *x),
                    Operations::Divide(x) => divide(display, *x),
                    Operations::Octal => to_octal(display),
                    Operations::Replace(x, y) => to_replace(display, (*x, *y)),
                    Operations::RightShift => shift_right(display),
                };

                // Restrict display only to 4 digits and we don't visit it
                if res <= 9999 && visited.insert(res) {
                    next_candidates.push(res);
                }
            }
        }

        candidates = next_candidates;
    }

    visited.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let got = part1(TEST_INPUT);
        assert_eq!(got, EXPECTED_PART1 as i32);
    }

    #[test]
    fn test_part2() {
        let got = part2(TEST_INPUT);
        assert_eq!(got, EXPECTED_PART2 as i32);
    }
}

fn main() {
    let contents = read_input_file("input");

    let answer = part1(&contents.trim());
    println!("{answer}");

    let answer = part2(&contents.trim());
    println!("{answer}");
}
