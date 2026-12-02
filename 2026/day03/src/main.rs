use rayon::prelude::*;
use std::{fmt, fs::read_to_string};

const TEST_INPUT: &str = "\
#####
#####
#####
#####
#####
";
const EXPECTED_PART1: usize = 30;
const EXPECTED_PART2: usize = 196;

#[derive(Debug)]
pub struct Vec2d<T> {
    vec: Vec<T>,
    row: usize,
    col: usize,
}

impl<T> Vec2d<T> {
    pub fn new(vec: Vec<T>, row: usize, col: usize) -> Self {
        assert!(vec.len() == row * col);
        Self { vec, row, col }
    }

    pub fn row(&self, row: usize) -> &[T] {
        let i = self.col * row;
        &self.vec[i..(i + self.col)]
    }

    pub fn index(&self, row: usize, col: usize) -> &T {
        let i = self.col * row;
        &self.vec[i + col]
    }

    pub fn index_mut(&mut self, row: usize, col: usize) -> &mut T {
        let i = self.col * row;
        &mut self.vec[i + col]
    }
}

impl<T: std::fmt::Debug> std::fmt::Display for Vec2d<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut str = String::new();
        for i in 0..self.row {
            if i != 0 {
                str.push_str(", ");
            }
            str.push_str(&format!("{:?}", &self.row(i)));
        }
        write!(f, "[{}]", str)
    }
}

fn read_input_file(file_path: &str) -> String {
    let contents = read_to_string(file_path).expect("Exected valid input to file path");
    contents
}

fn create_grid(contents: &str) -> Vec2d<&str> {
    let n_rows: usize = contents.lines().count();
    let n_cols: usize = contents
        .lines()
        .next()
        .unwrap()
        .split("")
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .count();
    let flat_vec = contents
        .split("")
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .collect();

    let grid: Vec2d<&str> = Vec2d::new(flat_vec, n_rows, n_cols);
    grid
}

fn find_square(grid: &Vec2d<&str>, start_pos: (usize, usize)) -> usize {
    let mut count: usize = 0;
    let n_cols = grid.col;
    let n_rows = grid.row;
    let square_sizes = 1..n_cols;

    for square_size in square_sizes {
        let (top_left_x, top_left_y) = start_pos;
        let (top_right_x, top_right_y) = (top_left_x, top_left_y + square_size);
        let (bottom_left_x, bottom_left_y) = (top_left_x + square_size, top_left_y);
        let (bottom_right_x, bottom_right_y) = (top_left_x + square_size, top_left_y + square_size);

        if bottom_right_y >= n_cols || top_right_y >= n_cols {
            continue;
        }
        if top_right_x >= n_rows || bottom_right_x >= n_rows {
            continue;
        }

        if *grid.index(start_pos.0, start_pos.1) != "#" {
            return 0;
        }

        // Count only when tree in all places on the square
        if grid.index(top_left_x, top_left_y).eq(&"#")
            && grid.index(top_right_x, top_right_y).eq(&"#")
            && grid.index(bottom_left_x, bottom_left_y).eq(&"#")
            && grid.index(bottom_right_x, bottom_right_y).eq(&"#")
        {
            count += 1;
        }
    }

    count
}

// O(n^3)
fn part1(contents: &str) -> usize {
    let grid = create_grid(contents);

    let mut res = 0;

    for i in 0..grid.row {
        for j in 0..grid.col {
            let start_pos: (usize, usize) = (i, j);
            let c = find_square(&grid, start_pos);
            res += c
        }
    }
    res
}

fn find_rotated(grid: &Vec2d<&str>, start_pos: (usize, usize)) -> usize {
    let (r, c) = start_pos;
    let mut count = 0;

    if *grid.index(r, c) != "#" {
        return 0;
    }

    let rows_below = grid.row - 1 - r;
    let cols_right = grid.col - 1 - c;

    for a in 0..=c.min(rows_below) {
        for b in 1..=cols_right.min(rows_below - a) {
            let corner_b = (r + a, c + b);
            let corner_c = (r + b, c - a);
            let corner_d = (r + a + b, c + b - a);

            if *grid.index(corner_b.0, corner_b.1) == "#"
                && *grid.index(corner_c.0, corner_c.1) == "#"
                && *grid.index(corner_d.0, corner_d.1) == "#"
            {
                count += 1;
            }
        }
    }

    count
}

fn part2(contents: &str) -> usize {
    let grid = create_grid(contents);

    let mut res = 0;

    for i in 0..grid.row {
        for j in 0..grid.col {
            let start_pos: (usize, usize) = (i, j);
            let c = find_rotated(&grid, start_pos);
            res += c
        }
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
