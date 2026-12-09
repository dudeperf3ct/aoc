use std::{collections::HashMap, fs::read_to_string, ops::Div};

const TEST_INPUT: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
const EXPECTED_PART1: &str = "10185,13797";

#[derive(Debug, Clone)]
enum LocationState {
    At(i32, i32),
    Between(String, String),
    From((i32, i32), String),
}

fn read_input_file(file_path: &str) -> String {
    let contents = read_to_string(file_path).expect("Exected valid input to file path");
    contents
}

fn parse_coordinates(input: &str) -> (i32, i32) {
    let loc: (&str, &str) = input.split_once(",").expect("Expecting coord of form x,y");
    (loc.0.parse::<i32>().unwrap(), loc.1.parse::<i32>().unwrap())
}

fn parse_instruction(instruction_map: &HashMap<&str, &str>, find_st: &str) -> LocationState {
    let candidate_line: &str = instruction_map
        .get(find_st)
        .cloned()
        .expect("Expected a instruction in the input");

    let candidates: Vec<&str> = candidate_line.split_ascii_whitespace().collect();
    match candidates.as_slice() {
        // AT
        [_, "is", "at", loc] => {
            let loc: (i32, i32) = parse_coordinates(loc);
            LocationState::At(loc.0, loc.1)
        }
        // Between
        [_, "is", "between", str1, "and", str2] => {
            LocationState::Between(str1.to_string(), str2.to_string())
        }
        // From
        [_, "is", offset, "from", str1] => {
            let loc: (i32, i32) = parse_coordinates(offset);
            LocationState::From((loc.0, loc.1), str1.to_string())
        }
        _ => {
            panic!("Unexpected pattern!")
        }
    }
}

fn part1(contents: &str) -> (i32, i32) {
    let instruction_map: HashMap<&str, &str> = contents
        .lines()
        .map(|line| {
            let mut current_line = line.split_ascii_whitespace();
            (current_line.next().unwrap(), line)
        })
        .collect();

    // create a stack starting with shovel location
    // iteratively add strings with undefined location
    // once location is complete remove them from stack
    let mut parsed_loc: HashMap<String, (i32, i32)> = HashMap::new();
    let mut loc_st: Vec<String> = Vec::new();
    loc_st.push("SHOVEL".to_string());

    while let Some(st) = loc_st.last() {
        let new_loc = parse_instruction(&instruction_map, st.as_str());
        match new_loc {
            // Easy
            LocationState::At(x, y) => {
                parsed_loc.insert(st.to_string(), (x, y));
                let _ = loc_st.pop();
            }
            // 4 possibilities
            LocationState::Between(st1, st2) => {
                let st1_loc = parsed_loc.get(&st1).copied();
                let st2_loc = parsed_loc.get(&st2).copied();
                match (st1_loc, st2_loc) {
                    (Some(loc1), Some(loc2)) => {
                        let new_loc: (i32, i32) =
                            ((loc1.0 + loc2.0).div(2), (loc1.1 + loc2.1).div(2));
                        parsed_loc.insert(st.to_string(), new_loc);
                        let _ = loc_st.pop();
                    }
                    (Some(_), None) => {
                        loc_st.push(st2);
                    }
                    (None, Some(_)) => {
                        loc_st.push(st1);
                    }
                    (None, None) => {
                        loc_st.push(st1);
                    }
                }
            }
            // 2 possibilities
            LocationState::From(offset, st1) => {
                let st1_loc = parsed_loc.get(&st1).copied();
                match st1_loc {
                    Some(_) => {
                        let loc = st1_loc.unwrap();
                        let new_loc = (offset.0 + loc.0, offset.1 + loc.1);
                        parsed_loc.insert(st.to_string(), new_loc);
                        let _ = loc_st.pop();
                    }
                    None => {
                        loc_st.push(st1);
                    }
                }
            }
        }
    }

    parsed_loc.get("SHOVEL").unwrap().clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let got = part1(TEST_INPUT);
        assert_eq!(format!("{},{}", got.0, got.1), EXPECTED_PART1);
    }

    // #[test]
    // fn test_part2() {
    //     let got = part2(TEST_INPUT);
    //     assert_eq!(got, EXPECTED_PART2);
    // }
}

fn main() {
    let contents = read_input_file("input");

    let answer = part1(&contents.trim());
    println!("{},{}", answer.0, answer.1);

    // let answer = part2(&contents.trim());
    // println!("{answer}");
}
