use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let mut lines = INPUT.lines();
    let (_, seed) = lines.next().unwrap().split_once(' ').unwrap();
    let start = {
        let (_, start) = lines.next().unwrap().split_once(": ").unwrap();
        start.parse::<usize>()?
    };
    let len = {
        let (_, len) = lines.next().unwrap().split_once(": ").unwrap();
        len.parse::<usize>()?
    };
    let seed = seed.as_bytes();
    let seed_len = seed.len();

    let compute_password = |start: usize, len: usize| {
        let mut result = Vec::with_capacity(len);
        for i in start..start + len {
            let mut offset = i;
            while offset > seed_len {
                let d = 0.25 + 2.0 * (offset as f64) - 2.0 * (seed_len as f64);
                let x = (d.sqrt() - 0.5).ceil() as usize;

                let last_pos = seed_len + x * (x + 1) / 2;
                offset = x + last_pos - offset;
            }
            result.push(seed[offset - 1]);
        }
        String::from_utf8(result).unwrap()
    };

    let result_part1 = compute_password(start, len);
    let result_part2 = compute_password(start + 100000000000000, len);

    println!("part1: {result_part1}");
    println!("part2: {result_part2}");
    Ok(())
}
