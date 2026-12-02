use std::collections::HashMap;
use itertools::Itertools;

fn main() -> std::io::Result<()> {
    let q = std::env::args().nth(1).map(|x| x.parse()).unwrap_or(Ok(0)).unwrap_or(0);
    let mut seen = HashMap::<isize, isize>::new();

    for line in std::fs::read_to_string("input.txt")?.lines() {
        let id: isize = line.parse().unwrap_or(-1);
        let count: isize = *seen.entry(id).or_insert(0) + 1;
        seen.insert(id, count);
    }

    let mut prod = 1;
    for kvp in seen.iter().map(|x| (x.1 * (if q == 0 { -1 } else { 1 }), x.0)).sorted().take(3) {
        println!("{}, {}", kvp.0, kvp.1);
        prod *= kvp.1;
    }
    Ok(println!("{}", prod))
}
