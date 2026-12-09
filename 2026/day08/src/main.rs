use std::fs::read_to_string;

const TEST_INPUT: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";
const EXPECTED_PART1: &str = "dceacbed";
const EXPECTED_PART2: &str = "edebcaac";

#[derive(Debug, Clone)]
struct Parameters {
    seed: String,
    password_start: usize,
    password_len: usize,
}

fn read_input_file(file_path: &str) -> String {
    let contents = read_to_string(file_path).expect("Exected valid input to file path");
    contents
}

fn create_seeder(seed: &str, expected_len: usize) -> String {
    let mut current: String = seed.to_string();

    // On each step N (starting with N=1),
    // find the N letters that start from the Nth letter in the string,
    // and copy those letters in the reverse order to the end of the string.
    if seed.len() >= expected_len {
        return seed.to_string();
    } else {
        let mut i = 1;
        while current.len() < expected_len {
            let pass: String = current
                .chars()
                .skip(i - 1)
                .take(i)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            current = format!("{}{}", current, pass.as_str());
            i += 1;
        }
        current
    }
}

fn part1(contents: &str) -> String {
    let lines: Vec<&str> = contents.split_terminator("\n").collect();
    let parameters: Parameters = Parameters {
        seed: lines[0].strip_prefix("Seed: ").unwrap().to_string(),
        password_start: lines[1]
            .strip_prefix("Password start: ")
            .unwrap()
            .parse::<usize>()
            .unwrap(),
        password_len: lines[2]
            .strip_prefix("Password length: ")
            .unwrap()
            .parse::<usize>()
            .unwrap(),
    };

    let start = parameters.password_start;
    let total_pass_length = start + parameters.password_len;
    let new_seed: String = create_seeder(&parameters.seed.as_str(), total_pass_length);

    let res: &str = &new_seed.clone()[start - 1..total_pass_length - 1];
    res.to_string()
}

fn length_at_step(seed_len: usize, n: usize) -> usize {
    seed_len + n * (n + 1) / 2
}

fn find_step(seed_len: usize, position: usize) -> usize {
    // Binary search: length_at_step(n - 1) < position <= length_at_step(n)
    if position <= seed_len {
        return 0;
    }

    let mut low = 1;
    let mut high = 1;

    while length_at_step(seed_len, high) < position {
        high *= 2;
    }

    while low < high {
        let mid = low + (high - low) / 2;

        if length_at_step(seed_len, mid) < position {
            low = mid + 1;
        } else {
            high = mid;
        }
    }

    low
}

fn find_char(seed: &str, mut position: usize) -> char {
    let seed_len = seed.len();

    while position > seed_len {
        let n = find_step(seed_len, position);

        let previous_len = length_at_step(seed_len, n - 1);

        let offset = position - previous_len - 1;

        position = 2 * n - 1 - offset;
    }

    seed.as_bytes()[position - 1] as char
}

// Using part1 with offest would require TB of memory to store strings
// Instead of storing long strings, we work backwards to character at position going
// back to one of the characters in the seed
fn part2(contents: &str) -> String {
    const START_OFFSET: usize = 100000000000000;
    let lines: Vec<&str> = contents.split_terminator("\n").collect();
    let parameters: Parameters = Parameters {
        seed: lines[0].strip_prefix("Seed: ").unwrap().to_string(),
        password_start: lines[1]
            .strip_prefix("Password start: ")
            .unwrap()
            .parse::<usize>()
            .unwrap(),
        password_len: lines[2]
            .strip_prefix("Password length: ")
            .unwrap()
            .parse::<usize>()
            .unwrap(),
    };

    let start = START_OFFSET + parameters.password_start;
    let mut res: String = String::with_capacity(parameters.password_len);
    for position in start..start + parameters.password_len {
        let c = find_char(&parameters.seed, position);
        res.push(c);
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let got = part1(TEST_INPUT);
        assert_eq!(got, EXPECTED_PART1);
    }

    #[test]
    fn test_part2() {
        let got = part2(TEST_INPUT);
        assert_eq!(got, EXPECTED_PART2);
    }
}

fn main() {
    let contents = read_input_file("input");

    let answer = part1(&contents.trim());
    println!("{answer}");

    let answer = part2(&contents.trim());
    println!("{answer}");
}
