use std::range::Range;

use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let mut commands = Vec::new();
    for mut line in INPUT.lines() {
        line = line.strip_prefix("acc = ").unwrap();

        let condition = if let Some((cmd, condition)) = line.split_once(" if acc ") {
            line = cmd;
            let (sign, value) = condition.split_once(' ').unwrap();
            let value = value.parse::<i64>()?;
            Some(match sign {
                "<" => Condition::Less(value),
                ">" => Condition::Greater(value),
                _ => panic!(),
            })
        } else {
            None
        };

        let op = if let Some(value) = line.strip_prefix("acc + ") {
            Op::Add(value.parse::<i64>()?)
        } else if let Some(value) = line.strip_suffix(" - acc") {
            Op::Sub(value.parse::<i64>()?)
        } else {
            panic!()
        };

        commands.push(Cmd { op, condition });
    }

    // Part 1
    let mut acc = 2026;
    for cmd in &commands {
        acc = cmd.apply_forward(acc);
    }
    let result_part1 = acc;

    // Part 2
    let mut res = vec![Range::from(2026..2026)];
    let mut stack = Vec::new();
    for cmd in commands.iter().rev() {
        for range in res.drain(..) {
            let (changed, unchanged) = cmd.apply_backward(range);
            stack.extend(changed);
            stack.extend(unchanged);
        }

        stack.sort_unstable_by_key(|item| (item.start, item.end));
        for range in stack.drain(..) {
            match res.last_mut() {
                None => res.push(range),
                Some(last) if range.start > last.end + 1 => res.push(range),
                Some(last) => last.end = last.end.max(range.end),
            }
        }
    }

    let mut result_part2 = 0;
    for range in res {
        result_part2 += range.end - range.start + 1;
    }

    // Done
    println!("part1: {result_part1}");
    println!("part2: {result_part2}");
    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct Cmd {
    op: Op,
    condition: Option<Condition>,
}

impl Cmd {
    fn apply_forward(&self, value: i64) -> i64 {
        if let Some(condition) = self.condition {
            let satisfies = match condition {
                Condition::Less(x) => value < x,
                Condition::Greater(x) => value > x,
            };

            if !satisfies {
                return value;
            }
        }

        match self.op {
            Op::Add(x) => value + x,
            Op::Sub(x) => x - value,
        }
    }

    fn apply_backward(&self, range: Range<i64>) -> (Option<Range<i64>>, Option<Range<i64>>) {
        let op = |value| match self.op {
            Op::Add(x) => value - x,
            Op::Sub(x) => x - value,
        };
        let mut prev_range = Range {
            start: op(range.start),
            end: op(range.end),
        };
        if prev_range.end < prev_range.start {
            std::mem::swap(&mut prev_range.end, &mut prev_range.start);
        }

        let Some(condition) = self.condition else {
            return (Some(prev_range), None);
        };

        let (changed_range, unchanged_range) = match condition {
            Condition::Less(x) => (Range::from(i64::MIN..x - 1), Range::from(x..i64::MAX)),
            Condition::Greater(x) => (Range::from(x + 1..i64::MAX), Range::from(i64::MIN..x)),
        };
        let changed_range = Range {
            start: prev_range.start.max(changed_range.start),
            end: prev_range.end.min(changed_range.end),
        };
        let changed_range_exists = changed_range.start <= changed_range.end;

        let unchanged_range = Range {
            start: range.start.max(unchanged_range.start),
            end: range.end.min(unchanged_range.end),
        };
        let unchanged_range_exists = unchanged_range.start <= unchanged_range.end;

        (
            changed_range_exists.then_some(changed_range),
            unchanged_range_exists.then_some(unchanged_range),
        )
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(i64),
    Sub(i64),
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    Less(i64),
    Greater(i64),
}
