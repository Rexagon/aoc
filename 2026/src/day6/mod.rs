use ahash::{HashMap, HashSet};
use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let mut lights = HashMap::<u32, HashSet<u32>>::default();
    for line in INPUT.lines() {
        let (light, connections) = line.split_once('-').unwrap();
        let light = light.parse::<u32>()?;
        assert_ne!(light, 0);

        lights.entry(light).or_default();
        for connection in connections.split(',') {
            let connection = connection.parse::<u32>()?;
            assert_ne!(connection, 0);

            lights.get_mut(&light).unwrap().insert(connection);
            lights.entry(connection).or_default().insert(light);
        }
    }

    let side = lights.len().isqrt();
    assert_eq!(side * side, lights.len(), "not a square");
    assert!(!side.is_multiple_of(2));

    // Part 1
    let mut pivot = None;
    for (key, value) in &lights {
        if value.len() == 2 {
            pivot = Some(*key);
            break;
        }
    }

    let mut grid = vec![0u32; side * side];
    grid[0] = pivot.unwrap();

    for (connection, slot) in std::iter::zip(&lights[&grid[0]], [1, side]) {
        grid[slot] = *connection;
    }

    for x in 1..side {
        let light = grid[x];
        assert_ne!(light, 0);
        let connections = &lights[&light];

        let left = grid[x - 1];
        let bottom_left = grid[side + x - 1];

        let mut bottom = None;
        for &slot in connections.intersection(&lights[&bottom_left]) {
            if slot != left {
                grid[side + x] = slot;
                bottom = Some(slot);
            }
        }
        let bottom = bottom.unwrap();

        for &slot in connections {
            if slot != left && slot != bottom {
                grid[x + 1] = slot;
            }
        }
    }

    for y in 1..(side - 1) {
        let base = y * side;
        for x in 0..side {
            let light = grid[base + x];
            assert_ne!(light, 0);
            let connections = &lights[&light];

            let top = grid[base + x - side];
            let left = if x == 0 { 0 } else { grid[base + x - 1] };
            let right = if x + 1 == side { 0 } else { grid[base + x + 1] };
            for &slot in connections {
                if slot != top && slot != left && slot != right {
                    grid[base + x + side] = slot;
                }
            }
        }
    }

    let result_part1 = grid[lights.len() / 2];

    // Part 2
    let mut base_coords = [None; 4];
    for y in 0..side {
        for x in 0..side {
            let target = match grid[y * side + x] {
                1 => 0,
                2 => 1,
                3 => 2,
                2026 => 3,
                _ => continue,
            };
            base_coords[target] = Some((x as i32, y as i32));
        }
    }
    let mut base_coords = base_coords.map(|item| item.unwrap());

    let target_coords = [(47, 30), (29, 59), (56, 35)];
    let diff = |(ax, ay): (i32, i32), (bx, by): (i32, i32)| (bx - ax, by - ay);
    let target_diff_12 = diff(target_coords[0], target_coords[1]);
    let mut base_diff_12 = diff(base_coords[0], base_coords[1]);

    if base_diff_12.0.abs() == target_diff_12.1.abs() {
        base_coords = base_coords.map(|(x, y)| (y, x));
        base_diff_12 = (base_diff_12.1, base_diff_12.0);
    }
    let flip_x = base_diff_12.0.signum() * target_diff_12.0.signum();
    let flip_y = base_diff_12.1.signum() * target_diff_12.1.signum();
    base_coords = base_coords.map(|(x, y)| (x * flip_x, y * flip_y));

    let offset = diff(base_coords[0], target_coords[0]);
    let result_part2 = (base_coords[3].0 + offset.0, base_coords[3].1 + offset.1);

    // Done
    println!("part1: {result_part1}");
    println!("part2: {},{}", result_part2.0, result_part2.1);
    Ok(())
}
