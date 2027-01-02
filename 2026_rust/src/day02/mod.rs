use crate::utils::read_input_file;

pub fn run(input_file: &str, part: Option<&String>) {
    let input = read_input_file("day02", input_file);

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
    let mut current_color = 0;
    let mut rotations = 0;
    for char in input.chars() {
        let color = match char {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => continue,
        };
        if current_color >= color {
            rotations += 1
        }
        current_color = color
    }
    rotations * 6 + current_color
}

fn part2(input: &str) -> i64 {
    let mut counts = [0, 0, 0, 0, 0, 0];
    for char in input.chars() {
        let color = match char {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => continue,
        };
        counts[color] += 1;
    }

    let mut position = 0;
    let mut current_color = 6;
    for color in [6, 5, 4, 3, 2, 1] {
        let amount = counts[color as usize % 6];
        if amount > 0 {
            position += amount * 6 - current_color + color;
            current_color = color;
        }
    }
    position
}
