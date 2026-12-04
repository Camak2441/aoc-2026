fn main() -> std::io::Result<()> {
    let q = std::env::args().nth(1).map(|x| x.parse()).unwrap_or(Ok(0)).unwrap_or(0);

    match q {
        0 => {
            let barcodes = parse_barcodes(std::fs::read_to_string("input.txt")?);
            let mut total_instructions = 0;

            'outer: for barcode in barcodes.iter() {
                let mut mask = 63;
                for period in 1..barcode.size {
                    let mut instructions = barcode.bitmap & mask;
                    for r in 1..=(barcode.size / period) {
                        instructions &= barcode.bitmap >> period * r * 6 & mask;
                    }
                    instructions |= instructions >> 3;
                    for _ in 1..3 {
                        instructions |= instructions >> 1
                    }
                    if instructions & barcode.check_mask & mask == barcode.check_mask & mask {
                        total_instructions += period;
                        continue 'outer
                    }
                    mask = mask << 6 | 63;
                }
                total_instructions += barcode.size;
            }

            Ok(println!("{}", total_instructions))
        },
        1 => {
            let barcode = parse_barcode(std::fs::read_to_string("input.txt")?);
            let mut instructions = vec![];

            'outer: for period in 1..barcode.len() {
                instructions.clear();
                for i in 0..period {
                    instructions.push(barcode[i])
                }

                for i in period..barcode.len() {
                    instructions[i % period] &= barcode[i];
                    if instructions[i % period] == 0 {
                        continue 'outer
                    }
                }

                println!("{}", period);
                break
            }

            Ok(())
        },
        _ => Err(std::io::Error::other("Unknown question")),
    }

}

fn color_to_bitmap(c: char) -> Option<u8> {
    match c {
        'r' => Some(1),
        'o' => Some(2),
        'y' => Some(4),
        'g' => Some(8),
        'b' => Some(16),
        'v' => Some(32),
        '?' => Some(63),
        _ => None,
    }
}

fn parse_barcodes(s: String) -> Vec<Barcode> {
    let mut barcodes = vec![];

    for line in s.lines() {
        let mut bitmap = -1;
        let mut size = 0;
        let mut check_mask = 0;
        for c in line.trim().chars() {
            size += 1;
            bitmap = bitmap << 6 | color_to_bitmap(c).unwrap() as i64;
            check_mask = check_mask << 6 | 1;
        }
        barcodes.push(Barcode { bitmap, check_mask, size });
    }
    return barcodes;
}

struct Barcode {
    bitmap: i64,
    check_mask: i64,
    size: usize,
}

fn parse_barcode(s: String) -> Vec<u8> {
    let mut colors = vec![];

    for c in s.chars() {
        if let Some(bitmap) = color_to_bitmap(c) {
            colors.push(bitmap);
        }
    }

    colors
}