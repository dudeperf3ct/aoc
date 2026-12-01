use std::{collections::HashMap, fs::read_to_string};

const TEST_INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

const EXPECTED_PART1: i32 = 186276;
const EXPECTED_PART2: i32 = 193050;

fn read_input_file(file_path: &str) -> String {
    let contents = read_to_string(file_path).expect("Expected valid file path");
    contents
}

fn part1(contents: &str) -> i32 {
    let ids: Vec<i32> = contents
        .trim()
        .split('\n')
        .map(|x| x.parse().unwrap())
        .collect();
    let mut ids_freq = HashMap::new();
    for id in ids {
        ids_freq
            .entry(id)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }
    let mut sorted: Vec<(i32, i32)> = ids_freq.into_iter().collect();
    sorted.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    let res = sorted
        .into_iter()
        .take(3)
        .map(|x| x.0)
        .reduce(|acc, e| acc * e)
        .unwrap();

    res
}

fn part2(contents: &str) -> i32 {
    let ids: Vec<i32> = contents
        .trim()
        .split('\n')
        .map(|x| x.parse().unwrap())
        .collect();
    let mut ids_freq = HashMap::new();
    for id in ids {
        ids_freq
            .entry(id)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }
    let mut sorted: Vec<(i32, i32)> = ids_freq.into_iter().collect();
    sorted.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    let res = sorted
        .into_iter()
        .rev()
        .take(3)
        .map(|x| x.0)
        .reduce(|acc, e| acc * e)
        .unwrap();

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let results: i32 = part1(TEST_INPUT);
        assert_eq!(results, EXPECTED_PART1)
    }

    #[test]
    fn test_part2() {
        let results: i32 = part2(TEST_INPUT);
        assert_eq!(results, EXPECTED_PART2)
    }
}

fn main() {
    let contents = read_input_file("input");

    let answer = part1(&contents);
    println!("{answer}");

    let answer = part2(&contents);
    println!("{answer}");
}
