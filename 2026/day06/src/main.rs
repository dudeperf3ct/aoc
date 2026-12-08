use petgraph::{algo::dijkstra, graph::UnGraph, graphmap::UnGraphMap};
use std::fs::read_to_string;

const TEST_INPUT: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
const EXPECTED_PART1: usize = 6;

fn read_input_file(file_path: &str) -> String {
    let contents = read_to_string(file_path).expect("Exected valid input to file path");
    contents
}
fn part1(contents: &str) -> usize {
    let edges: Vec<(i32, i32)> = contents
        .lines()
        .map(|line| {
            let (left, right) = line
                .split_once("-")
                .expect("Expected only of format A-B or A-B,C");
            let left = left.parse::<i32>().unwrap();
            let out: Vec<(i32, i32)> = right
                .split(",")
                .map(|r| (left, r.parse::<i32>().unwrap()))
                .collect();
            out
        })
        .flatten()
        .collect();
    // dbg!(&edges);
    let g = UnGraphMap::<i32, ()>::from_edges(edges);
    // println!("Graph Map: {:?}", g);

    // Graph center - the node(s) with the minimum eccentricity (the shortest maximum distance to all other nodes).
    let middle_node = g.nodes().min_by_key(|&node| {
        let distances = dijkstra(&g, node, None, |_| 1);
        *distances.values().max().unwrap_or(&usize::MAX)
    });

    middle_node.expect("Hmm expected a output") as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let got = part1(TEST_INPUT);
        assert_eq!(got, EXPECTED_PART1);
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
    println!("{answer}");

    // let answer = part2(&contents.trim());
    // println!("{answer}");
}
