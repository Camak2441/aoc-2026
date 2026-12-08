fn main() -> Result<(), String> {
    let q = std::env::args().nth(1).map(|x| x.parse()).unwrap_or(Ok(0)).unwrap_or(0);

    let (seed, start, length) = 
        parse_inputs(
            std::fs::read_to_string("input.txt")
            .map_err(|_| "Unable to read input.txt".to_string())?)?;
    
    match q {
        0 => {
            let mut string = seed.chars().collect::<Vec<_>>();
            let mut operation = 0;
            while string.len() < start + length {
                operation += 1;
                for i in (0..operation).rev() {
                    string.push(string[operation + i - 1]);
                }
            }

            let final_string = string[start - 1..start - 1 + length]
                .iter()
                .cloned()
                .collect::<String>();

            Ok(println!("{}", final_string))
        }
        1 => {
            let start = start + 100000000000000;
            let string = (start..start + length)
                .map(|i| get_char(i, &seed))
                .collect::<String>();

            Ok(println!("{}", string))
        }
        _ => Err(format!("Unknown question {}", q))
    }
}

fn parse_inputs(s: String) -> Result<(String, usize, usize), String> {
    let lines = s.lines().collect::<Vec<_>>();
    if let Some(seed) = lines[0].strip_prefix("Seed: ")
            && let Some(start) = lines[1].strip_prefix("Password start: ")
            && let Some(length) = lines[2].strip_prefix("Password length: ") {
        Ok((seed.trim().to_string(), start.parse().map_err(|_| format!("Failed to parse start"))?, length.parse().map_err(|_| format!("Failed to parse length"))?))
    }
    else {
        Err(format!("Incorrect input format"))
    }
}

fn to_seed_index(index: usize, seed_length: usize) -> usize {
    let mut seed_index = index;
    while seed_index > seed_length {
        let added_index = seed_index - seed_length;
        let operation = (((1.0 + 8.0 * added_index as f64).sqrt() - 1.0) / 2.0).ceil() as usize;
        seed_index = 2 * operation - (added_index - operation * (operation - 1) / 2);
    }
    seed_index
}

fn get_char(index: usize, seed: &String) -> char {
    seed.chars().nth(to_seed_index(index, seed.len()) - 1).unwrap()
}
