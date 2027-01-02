use itertools::{Itertools, enumerate};

use crate::utils::read_input_file;

pub fn run(input_file: &str, part: Option<&String>) {
    let input = read_input_file("day03", input_file);

    match part.map(|s| s.as_str()) {
        Some("1") => println!("Part 1: {}", part1(&input)),
        Some("2") => println!("Part 2: {}", part2(&input)),
        _ => {
            // run both if no part specified
            println!("Part 1: {}", part1(&input));
            println!("Part 2: {}", part2(&input));
        }
    }
}

fn part1(input: &str) -> i64 {
    let lines = input.lines().collect_vec();
    let mut squares = 0;

    for (x_1, line) in enumerate(lines.clone()) {
        for (y_1, char) in enumerate(line.chars()) {
            if char != '#' {
                continue;
            }
            for (y_2, char2) in enumerate(line.chars()) {
                if y_2 <= y_1 || char2 != '#' {
                    continue;
                }
                let square_size = y_2 - y_1;
                if x_1 + square_size >= lines.len() {
                    continue;
                }
                if lines[x_1 + square_size].chars().nth(y_1) == Some('#')
                    && lines[x_1 + square_size].chars().nth(y_2) == Some('#')
                {
                    squares += 1
                }
            }
        }
    }

    squares
}

fn part2(input: &str) -> i64 {
    let lines = input.lines().collect_vec();
    let mut squares = 0;

    for (x_1, line) in enumerate(lines.clone()) {
        for (y_1, char) in enumerate(line.chars()) {
            if char != '#' {
                continue;
            }
            // Found Square 1
            for (x_2, line2) in enumerate(lines.clone()) {
                if x_2 < x_1 {
                    continue;
                }
                for (y_2, char2) in enumerate(line2.chars()) {
                    if y_2 <= y_1 || char2 != '#' {
                        continue;
                    }
                    // Found Square 2
                    let square_diff_x = x_2 - x_1;
                    let square_diff_y = y_2 - y_1;
                    if x_2 + square_diff_y >= lines.len() {
                        continue;
                    }
                    if y_1 < square_diff_x {
                        continue;
                    }
                    if lines[x_2 + square_diff_y].chars().nth(y_2 - square_diff_x) == Some('#')
                        && lines[x_1 + square_diff_y].chars().nth(y_1 - square_diff_x) == Some('#')
                    {
                        squares += 1
                    }
                }
            }
        }
    }

    squares
}
