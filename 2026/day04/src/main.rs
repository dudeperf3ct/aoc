use std::fs::read_to_string;

const TEST_INPUT: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

const TEST_INPUT_PART2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

const EXPECTED_PART1: usize = 16;
const EXPECTED_PART2: usize = 16;

fn read_input_file(file_path: &str) -> String {
    let contents = read_to_string(file_path).expect("Exected valid input to file path");
    contents
}

fn shortest_pattern_len(pattern: &str) -> usize {
    // Increment the pattern length until there are no collisions in the pattern
    let mut pattern_len: usize = 1;
    loop {
        let mut matched_pattern: Vec<Option<char>> = vec![None; pattern_len];
        let mut collision: bool = false;
        for (i, c) in pattern.chars().enumerate() {
            if c != '?' {
                let index = i % pattern_len;
                // See if there's a collision with expected vs current index
                // 2 possibilities
                match matched_pattern[index] {
                    Some(x) => {
                        // If no match with the expected pattern a collision occured
                        if x != c {
                            collision = true;
                            break;
                        }
                    }
                    None => matched_pattern[index] = Some(c),
                }
            }
        }

        if !collision {
            return pattern_len;
        } else {
            pattern_len += 1;
        }
    }

    // Labelled loop approach eliminates the need for extra boolean
    // 'candidate: loop {
    //     let mut matched_pattern: Vec<Option<char>> = vec![None; pattern_len];

    //     for (i, c) in pattern.chars().enumerate() {
    //         if c == '?' {
    //             continue;
    //         }
    //         let index = i % pattern_len;
    //         match matched_pattern[index] {
    //             Some(x) if x != c => {
    //                 pattern_len += 1;
    //                 continue 'candidate;
    //             }
    //             Some(_) => {}
    //             None => matched_pattern[index] = Some(c),
    //         }
    //     }
    //     return pattern_len;
    // }
}

fn part2(contents: &str) -> usize {
    let barcode = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("");
    return shortest_pattern_len(&barcode);
}

fn part1(contents: &str) -> usize {
    let mut res: usize = 0;
    for pattern in contents.lines() {
        res += shortest_pattern_len(pattern)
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
