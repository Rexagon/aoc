use ahash::HashMap;
use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

#[derive(Debug, Clone, Copy)]
enum Location {
    Exact((i32, i32)),
    Relative((i32, i32), &'static str),
    Between(&'static str, &'static str),
}

pub fn run() -> Result<()> {
    let parse_coords = |s: &str| -> (i32, i32) {
        let (x, y) = s.split_once(',').unwrap();
        (x.parse().unwrap(), y.parse().unwrap())
    };

    let mut point_ids = HashMap::default();
    let mut track_point = |point: &'static str| {
        let next_id = point_ids.len();
        point_ids.entry(point).or_insert(next_id);
    };

    let mut locations = Vec::new();
    for line in INPUT.lines() {
        let (point, cmd) = line.split_once(" is ").unwrap();
        track_point(point);

        let location = if let Some(at) = cmd.strip_prefix("at ") {
            Location::Exact(parse_coords(at))
        } else if let Some(between) = cmd.strip_prefix("between ") {
            let (a, b) = between.split_once(" and ").unwrap();
            track_point(a);
            track_point(b);
            Location::Between(a, b)
        } else {
            let (delta, other) = cmd.split_once(" from ").unwrap();
            track_point(other);
            Location::Relative(parse_coords(delta), other)
        };

        locations.push((point, location));
    }

    let point_count = point_ids.len();
    let column_count = point_count + 2;
    let mut matrix = Vec::with_capacity(locations.len());
    for (point, location) in locations {
        let mut line = vec![0.0; column_count];
        match location {
            Location::Exact((x, y)) => {
                line[point_ids[point]] = 1.0;
                line[point_count] = x as f64;
                line[point_count + 1] = y as f64;
            }
            Location::Relative((dx, dy), other) => {
                line[point_ids[point]] = 1.0;
                line[point_ids[other]] = -1.0;
                line[point_count] = dx as f64;
                line[point_count + 1] = dy as f64;
            }
            Location::Between(a, b) => {
                line[point_ids[point]] = 2.0;
                line[point_ids[a]] = -1.0;
                line[point_ids[b]] = -1.0;
            }
        }
        matrix.push(line);
    }

    let mut h = 0;
    let mut k = 0;
    let mut pivots = Vec::new();
    while h < matrix.len() && k < column_count {
        let mut i_max = usize::MAX;
        let mut i_max_value = f64::MIN;
        for i in h..matrix.len() {
            let value = matrix[i][k].abs();
            if value > i_max_value {
                i_max = i;
                i_max_value = value;
            }
        }

        assert_ne!(i_max, usize::MAX);
        if i_max_value == 0.0 {
            k += 1;
        } else {
            pivots.push((h, k));
            matrix.swap(h, i_max);
            for i in h + 1..matrix.len() {
                let f = matrix[i][k] / matrix[h][k];
                matrix[i][k] = 0.0;
                for j in k + 1..column_count {
                    matrix[i][j] -= matrix[h][j] * f;
                }
            }

            h += 1;
            k += 1;
        }
    }

    for (i, p) in pivots.into_iter().rev() {
        let pivot = matrix[i][p];
        matrix[i][p] = 1.0;
        for value in &mut matrix[i][p + 1..] {
            *value /= pivot;
        }

        for k in 0..i {
            let factor = matrix[k][p];
            if factor == 0.0 {
                continue;
            }

            matrix[k][p] = 0.0;
            for j in (p + 1)..column_count {
                matrix[k][j] -= factor * matrix[i][j];
            }
        }
    }

    let resolve = |point: &str| {
        let id = point_ids[point];
        for line in &matrix {
            if line[id] == 1.0 {
                return Some((line[point_count], line[point_count + 1]));
            }
        }
        None
    };

    let result_part1 = resolve("SHOVEL").unwrap();
    let result_part2 = resolve("X").unwrap();

    println!("part1: {},{}", result_part1.0, result_part1.1);
    println!("part2: {},{}", result_part2.0, result_part2.1);
    Ok(())
}
