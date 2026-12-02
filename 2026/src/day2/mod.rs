use std::cmp::Reverse;

use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let distances: [[_; 6]; 6] =
        std::array::from_fn(|y| std::array::from_fn(|x| 1 + ((5 - y) + x) % 6));

    let mut result_part1 = 0;
    let mut result_part2 = 0;

    let mut commands = Vec::new();
    let mut x = 0;
    for char in INPUT.chars() {
        let cmd = match char {
            'r' => 0usize,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!(),
        };
        commands.push(cmd);

        let distance = distances[x][cmd];
        result_part1 += distance;
        x = (x + distance) % 6;
    }

    commands.sort_unstable_by_key(|&cmd| Reverse(distances[0][cmd]));
    x = 0;
    for cmd in commands {
        let distance = distances[x][cmd];
        result_part2 += distance;
        x = (x + distance) % 6;
    }

    println!("part1: {result_part1}");
    println!("part2: {result_part2}");
    Ok(())
}
