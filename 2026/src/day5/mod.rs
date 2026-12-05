use anyhow::Result;
use std::collections::HashSet;

const INPUT: &str = include_str!("input.txt");

#[derive(Debug, Clone, Copy)]
enum Cmd {
    Digit(u64),
    Mul(u64),
    Div(u64),
    Replace(u8, u8),
    Oct,
    Del,
}

impl Cmd {
    fn apply(self, mut value: u64) -> u64 {
        match self {
            Cmd::Digit(x) => value * 10 + x,
            Cmd::Mul(x) => value * x,
            Cmd::Div(x) => value / x,
            Cmd::Replace(0, b) if value == 0 => b as u64,
            Cmd::Replace(a, b) => {
                let mut result = 0;
                let mut place = 1;
                while value > 0 {
                    let mut digit = value % 10;
                    if digit == a as u64 {
                        digit = b as u64;
                    }
                    result += digit * place;
                    place *= 10;
                    value /= 10;
                }
                result
            }
            Cmd::Oct => {
                let mut result = 0;
                let mut place = 1;
                while value > 0 {
                    let digit = value % 8;
                    result += digit * place;
                    place *= 10;
                    value /= 8;
                }
                result
            }
            Cmd::Del => value / 10,
        }
    }
}

pub fn run() -> Result<()> {
    let mut commands = Vec::new();
    for cmd in INPUT.trim().split(' ') {
        let cmd = cmd.strip_circumfix('[', ']').unwrap();
        commands.push(if let Some((a, b)) = cmd.split_once("->") {
            Cmd::Replace(a.parse()?, b.parse()?)
        } else if let Some(value) = cmd.strip_prefix('*') {
            Cmd::Mul(value.parse()?)
        } else if let Some(value) = cmd.strip_prefix('/') {
            Cmd::Div(value.parse()?)
        } else {
            match cmd {
                "oct" => Cmd::Oct,
                "bksp" => Cmd::Del,
                _ => Cmd::Digit(cmd.parse()?),
            }
        });
    }

    // Part 1
    let mut unique_numbers = HashSet::new();

    for cmd_i in commands.iter() {
        let value_i = cmd_i.apply(0);
        unique_numbers.insert(value_i);

        for cmd_j in commands.iter() {
            let value_j = cmd_j.apply(value_i);
            unique_numbers.insert(value_j);

            for cmd_k in &commands {
                let value_k = cmd_k.apply(value_j);
                if unique_numbers.insert(value_k) {}
            }
        }
    }

    let result_part1 = unique_numbers.drain().sum::<u64>();

    // Part 2

    unique_numbers.clear();
    let mut fill = |stack: &mut Vec<u64>, value: u64| {
        for cmd in &commands {
            let value = cmd.apply(value);
            if value < 10000 && unique_numbers.insert(value) {
                stack.push(value);
            }
        }
    };

    let mut stack = Vec::new();
    fill(&mut stack, 0);
    while let Some(value) = stack.pop() {
        fill(&mut stack, value);
    }

    let result_part2 = unique_numbers.drain().sum::<u64>();

    // Done
    println!("part1: {result_part1}");
    println!("part2: {result_part2}");
    Ok(())
}
