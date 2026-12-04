use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let mut result_part1 = 0;

    let mut seq = Vec::new();
    let mut find_seq_len = move |barcode: &[u8]| {
        let mut seq_len = 1;
        'seq: while seq_len < barcode.len() {
            seq.clear();
            seq.extend_from_slice(&barcode[..seq_len]);
            for chunk in barcode[seq_len..].chunks(seq_len) {
                for (slot, c) in std::iter::zip(&mut seq, chunk) {
                    match (slot, c) {
                        (slot @ 0, c @ 1..) => *slot = *c,
                        (slot @ 1.., c @ 1..) if *slot != *c => {
                            seq_len += 1;
                            continue 'seq;
                        }
                        _ => {}
                    }
                }
            }
            break;
        }
        seq_len
    };

    let mut barcode = Vec::new();
    let mut long_barcode = Vec::new();
    for line in INPUT.lines() {
        barcode.clear();
        barcode.reserve(line.len());
        for &char in line.as_bytes() {
            barcode.push(if char == b'?' { 0 } else { char });
        }
        long_barcode.extend_from_slice(&barcode);

        result_part1 += find_seq_len(&barcode);
    }

    let result_part2 = find_seq_len(&long_barcode);

    println!("part1: {result_part1}");
    println!("part2: {result_part2}");
    Ok(())
}
