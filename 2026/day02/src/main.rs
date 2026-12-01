use std::{collections::HashMap, fs::read_to_string, num};

const TEST_INPUTS: [&str; 4] = ["obbvb", "roygbv", "vbgyor", "vvvvvv"];
const EXPECTED_PART1: [usize; 4] = [16, 11, 30, 35];

const TEST_INPUTS_PART2: [&str; 4] = ["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];
const EXPECTED_PART2: [usize; 4] = [32, 33, 55, 103];

fn read_input_file(file_path: &str) -> String {
    let contents = read_to_string(file_path).expect("Exected valid input to file path");
    contents
}

fn part1(contents: &str) -> usize {
    let colors: [&str; 6] = ["r", "o", "y", "g", "b", "v"];
    let mut color_map = HashMap::new();
    for i in 0..6 {
        color_map.insert(colors[i], i);
    }

    let mut color_distances = [[0; 6]; 6];
    let mut initial: [usize; 6] = [6, 1, 2, 3, 4, 5];

    for row in color_distances.iter_mut() {
        *row = initial;
        initial = initial.map(|x| {
            if x.saturating_sub(1) != 0 {
                x.saturating_sub(1)
            } else {
                6
            }
        });
    }

    let mut distance = 0;
    // Start position is "r"
    let contents = String::from("r") + &String::from(contents);
    // TODO: A good way to split input into individual chars
    let input_colors: Vec<&str> = contents.split_terminator("").skip(1).collect();
    let mut color_iter = input_colors.windows(2);
    while let Some(colors) = color_iter.next() {
        let ind = color_map.get(&colors[0]).unwrap().clone();
        let next_ind = color_map.get(&colors[1]).unwrap().clone();
        distance += color_distances[ind][next_ind];
    }

    distance
}

fn part2(contents: &str) -> usize {
    let colors: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut color_map = HashMap::new();
    for i in 0..6 {
        color_map.insert(colors[i], i);
    }

    let mut color_distances = [[0; 6]; 6];
    let mut initial: [usize; 6] = [6, 1, 2, 3, 4, 5];

    for row in color_distances.iter_mut() {
        *row = initial;
        initial = initial.map(|x| {
            if x.saturating_sub(1) != 0 {
                x.saturating_sub(1)
            } else {
                6
            }
        });
    }

    let mut longest_colors: String = String::from("");
    let mut color_counter = HashMap::new();
    for c in contents.chars() {
        color_counter
            .entry(c)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    while longest_colors.len() != contents.len() {
        let mut last_color: Option<char> = longest_colors.pop();
        match last_color {
            Some(_) => longest_colors.push(last_color.unwrap()),
            None => last_color = Some('r'),
        }

        let nums = color_counter
            .get(&last_color.unwrap())
            .expect("Expected at least one r to get started")
            .clone();

        if nums != 0 || longest_colors.is_empty() {
            for _ in 1..=nums {
                longest_colors.push(last_color.unwrap());
                *color_counter.get_mut(&last_color.unwrap()).unwrap() -= 1;
            }
        } else {
            let available_candidates: Vec<_> = color_counter
                .iter()
                .filter(|(_, v)| **v != 0)
                .map(|(k, _)| k)
                .collect();

            let last_color = longest_colors.pop().expect("Did not expect empty").clone();
            longest_colors.push(last_color);
            let curr_index: usize = color_map.get(&last_color).unwrap().clone();
            let curr_distances = color_distances.get(curr_index).unwrap();

            // Use available candidates and current distance to find the maximum distance and use it's index to find correct next color
            let (mut next_color, mut max_distance) = (' ', 0);
            for candidate in available_candidates {
                let candidate_index = color_map.get(candidate).unwrap().clone();
                let candidate_distance = curr_distances[candidate_index];
                if max_distance < candidate_distance {
                    max_distance = candidate_distance;
                    next_color = candidate.clone();
                }
            }
            // Push the new color
            longest_colors.push(next_color);
            *color_counter.get_mut(&next_color).unwrap() -= 1;
        }
    }

    let distance = part1(longest_colors.as_str());
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        for (content, expected) in TEST_INPUTS.into_iter().zip(EXPECTED_PART1) {
            let got = part1(content);
            assert_eq!(got, expected);
        }
    }

    #[test]
    fn test_part2() {
        for (content, expected) in TEST_INPUTS_PART2.into_iter().zip(EXPECTED_PART2) {
            let got = part2(content);
            assert_eq!(got, expected);
        }
    }
}

fn main() {
    let contents = read_input_file("input");

    let answer = part1(&contents.trim());
    println!("{answer}");

    let answer = part2(&contents.trim());
    println!("{answer}");
}
