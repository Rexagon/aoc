use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let mut trees = Vec::<(usize, usize)>::new();
    let mut map = Vec::new();
    for (y, line) in INPUT.lines().enumerate() {
        let mut row = Vec::new();
        for (x, c) in line.chars().enumerate() {
            let is_tree = c == '#';
            row.push(is_tree);
            if is_tree {
                trees.push((x, y));
            }
        }
        map.push(row);
    }
    let row_count = map.len();

    let mut result_part1 = 0;
    let mut result_part2 = 0;

    for (n, &(x, y)) in trees.iter().enumerate() {
        for &(left, top) in &trees[..n] {
            if left >= x {
                continue;
            }

            let dx = x - left;
            let dy = y - top;

            if y + dx >= row_count || dy > x || (dx + dy) > x {
                continue;
            }

            let is_square = map[y + dx][x - dy] && map[top + dx][left - dy];
            result_part1 += (dy == 0 && is_square) as usize;
            result_part2 += is_square as usize;
        }
    }

    println!("part1: {result_part1}");
    println!("part2: {result_part2}");
    Ok(())
}
