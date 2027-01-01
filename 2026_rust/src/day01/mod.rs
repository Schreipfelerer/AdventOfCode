use std::collections::HashMap;

use itertools::Itertools;

use crate::utils::read_input_file;

pub fn run(input_file: &str, part: Option<&String>) {
    let input = read_input_file("day01", input_file);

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
    let mut map: HashMap<&str, i64> = HashMap::new();
    for line in input.lines() {
        let value_option = map.get(line);
        if let Some(value) = value_option{
            map.insert(line, value + 1);
        }
        else{
            map.insert(line, 1);
        }
    }
    let biggest = map.iter().sorted_by(|a, b| b.1.cmp(a.1)).take(3);
    biggest.fold(1, |acc, v| acc * v.0.parse::<i64>().unwrap())
}

fn part2(input: &str) -> i64 {
    let mut map: HashMap<&str, i64> = HashMap::new();
    for line in input.lines() {
        let value_option = map.get(line);
        if let Some(value) = value_option{
            map.insert(line, value + 1);
        }
        else{
            map.insert(line, 1);
        }
    }
    let biggest = map.iter().sorted_by(|a, b| a.1.cmp(b.1)).take(3);
    biggest.fold(1, |acc, v| acc * v.0.parse::<i64>().unwrap())
}
