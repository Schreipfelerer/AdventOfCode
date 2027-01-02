use itertools::Itertools;

use crate::utils::read_input_file;

pub fn run(input_file: &str, part: Option<&String>) {
    let input = read_input_file("day04", input_file);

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
    let mut cost = 0;
    for line in input.lines() {
        let mut sequence_length = 0;
        let mut is_possible = false;
        while !is_possible {
            is_possible = true;
            sequence_length += 1;
            for start_index in 0..sequence_length {
                let mut required_char = '?';
                for search_index in (start_index..line.len()).step_by(sequence_length) {
                    let char = line.chars().nth(search_index).unwrap();
                    if required_char == '?' {
                        required_char = char;
                        continue;
                    }
                    if required_char == char || char == '?' {
                        continue;
                    }
                    is_possible = false;
                    break;
                }
                if !is_possible{
                    break;
                }
            }
        }
        cost += sequence_length
    }
    cost as i64
}

fn part2(input: &str) -> i64 {
    part1(&input.lines().join(""))
}
