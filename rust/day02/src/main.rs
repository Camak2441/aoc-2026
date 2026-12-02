
fn main() -> std::io::Result<()> {
    let q = std::env::args().nth(1).map(|x| x.parse()).unwrap_or(Ok(0)).unwrap_or(0);

    match q {
        0 => {
            let mut pos = 6;
            for c in std::fs::read_to_string("input.txt")?.chars() {
                match "roygbv".find(c) {
                    Some(i) => pos = (((pos - i) / 6) + 1) * 6 + i,
                    None => (),
                }
            }
            pos -= 6;

            Ok(println!("{}", pos))
        },
        1 => {
            let mut counts: [usize; 6] = [0, 0, 0, 0, 0, 0];
            for c in std::fs::read_to_string("input.txt")?.chars() {
                match "roygbv".find(c) {
                    Some(i) => counts[i] += 1,
                    None => (),
                }
            }
            let mut distance = counts[0] * 6;
            let mut change = 5;
            for i in (1..6).rev() {
                match counts[i] {
                    0 => change -= 1,
                    count => {
                        distance += change;
                        change = 5;
                        distance += (count - 1) * 6
                    },
                }
            }
            Ok(println!("{}", distance))
        },
        _ => Err(std::io::Error::other("Unknown question")),
    }
}
