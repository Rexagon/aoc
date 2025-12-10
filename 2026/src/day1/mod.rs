use anyhow::Result;
use std::collections::HashMap;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    // let mut result_part2 = 0;

    let mut stats = HashMap::<usize, usize>::default();
    for line in INPUT.lines() {
        let value = line.parse::<usize>()?;
        *stats.entry(value).or_default() += 1;
    }

    let mut by_total = stats.into_iter().collect::<Vec<_>>();
    by_total.sort_unstable_by_key(|(_, count)| *count);

    let mut result_part1 = 1;
    for (value, _) in by_total.iter().rev().take(3) {
        result_part1 *= *value;
    }

    let mut result_part2 = 1;
    for (value, _) in &by_total[..3] {
        result_part2 *= *value;
    }

    println!("part1: {result_part1}");
    println!("part2: {result_part2}");
    Ok(())
}
