use std::{env, fs, num};
use std::collections::HashMap;

fn main() -> Result<(), &'static str> {
    let q = env::args().nth(1).map(|x| x.parse()).unwrap_or(Ok(0)).unwrap_or(0);

    let mut wires = HashMap::new();

    fs::read_to_string("input.txt").map_err(|_| "Unable to read input.txt")?
        .lines()
        .map(|line| parse_line(&mut wires, line))
        .collect::<Result<(), _>>()?;

    let Perimeter { ids: perimeter_ids, rows, cols } = get_perimeter(&wires)?;

    let mut prev_row: Vec<usize> = perimeter_ids.iter().take(cols).map(|x| *x).collect();
    let mut curr_row: Vec<usize> = vec![0; cols];

    match q {
        0 => {
            for row in 1..=rows / 2 {
                construct_next_row(&wires, &perimeter_ids, row, cols, &prev_row, &mut curr_row)?;

                (curr_row, prev_row) = (prev_row, curr_row);
            }

            Ok(println!("{}", prev_row[cols / 2]))
        },
        1 => {
            let mut coordinates = vec![(0, 0), (0, 0), (0, 0), (0, 0)];

            match_coordinates(0, cols, &prev_row, &mut coordinates)?;

            for row in 1..=rows {
                construct_next_row(&wires, &perimeter_ids, row, cols, &prev_row, &mut curr_row)?;

                (curr_row, prev_row) = (prev_row, curr_row);

                match_coordinates(row, cols, &curr_row, &mut coordinates)?;
            }

            let matrix = (0..3)
                .map(|i| vec![coordinates[i].0 as isize, coordinates[i].1 as isize, 1])
                .collect::<Vec<_>>();
            let signed_minors = (0..3)
                .map(|i| (0..3)
                    .map(|j| 
                        matrix[(i + 1) % 3][(j + 1) % 3] * matrix[(i + 2) % 3][(j + 2) % 3]
                        - matrix[(i + 1) % 3][(j + 2) % 3] * matrix[(i + 2) % 3][(j + 1) % 3])
                    .collect::<Vec<_>>())
                .collect::<Vec<_>>();
            let det = (0..3)
                .map(|i| matrix[0][i] * signed_minors[0][i])
                .fold(0, |acc, x| acc + x);

            if det == 0 {
                Err("Coordinates have zero determinant")?;
            }

            let mapped_coordinates = fs::read_to_string("input2.txt").map_err(|_| "Unable to read input.txt")?
                .lines()
                .map(|line| parse_coordinates(line))
                .collect::<Result<Vec<(usize, usize)>, _>>()?;

            let parameters = (0..3)
                .map(|i| (0..3)
                    .map(|j| 
                        (
                            signed_minors[j][i] * mapped_coordinates[j].0 as isize, 
                            signed_minors[j][i] * mapped_coordinates[j].1 as isize
                        ))
                    .fold((0, 0), |(accx, accy), (x, y)| (accx + x, accy + y)))
                .collect::<Vec<_>>();

            let x = parameters[0].0 * coordinates[3].0 as isize
                + parameters[1].0 * coordinates[3].1 as isize
                + parameters[2].0;
            let y = parameters[0].1 * coordinates[3].0 as isize
                + parameters[1].1 * coordinates[3].1 as isize
                + parameters[2].1;

            if x % det != 0 || y % det != 0 {
                Err("Final coordinate of 2026 is not an integer")?;
            }

            Ok(println!("{},{}", x / det, y / det))
        },
        _ => Err("Unknown question"),
    }
}

fn parse_line(wires: &mut HashMap<usize, Vec<usize>>, line: &str) -> Result<(), &'static str> {
    let parts: Vec<&str> = line.trim().split('-').collect();
    if parts.len() != 2 { Err("Unexpected line format")? }
    let start = parts[0].parse().map_err(|_| "Unable to parse start value")?;

    parts[1].split(',')
        .map(|num| num.parse())
        .map(|num: Result<usize, _>| {
            let end = num?;
            wires.entry(end).or_insert(vec![]).push(start);
            wires.entry(start).or_insert(vec![]).push(end);
            Ok::<(), num::ParseIntError>(())
        })
        .collect::<Result<(), _>>()
        .map_err(|_| "Unable to parse end value")?;

    Ok(())
}

fn parse_coordinates(line: &str) -> Result<(usize, usize), &'static str> {
    let parts: Vec<&str> = line.trim().split(',').collect();
    if parts.len() != 2 { Err("Unexpected coordinate format")? }
    Ok((
        parts[0].parse().map_err(|_| "Unable to parse coordinate")?, 
        parts[1].parse().map_err(|_| "Unable to parse coordinate")?
    ))
}

struct Perimeter {
    ids: Vec<usize>,
    rows: usize,
    cols: usize,
}

fn get_perimeter(wires: &HashMap<usize, Vec<usize>>) -> Result<Perimeter, &'static str> {
    let corners = wires.iter()
        .filter(|(_, out)| out.len() == 2)
        .collect::<HashMap<_, _>>();

    let edges = wires.iter()
        .filter(|(_, out)| out.len() == 3)
        .collect::<HashMap<_, _>>();

    let start_index: usize = **corners.keys().next().ok_or("Found no corner pieces")?;
    let mut perimeter: Vec<usize> = vec![start_index];
    let mut dims = vec![1];

    let mut curr_index: usize = corners[&start_index][0];

    while curr_index != start_index {
        perimeter.push(curr_index);
        dims.last_mut().map(|dim| *dim += 1).ok_or("")?;
        if corners.contains_key(&curr_index) {
            dims.push(1);
            if corners[&curr_index][0] == perimeter[perimeter.len() - 2] {
                curr_index = corners[&curr_index][1]
            }
            else {
                curr_index = corners[&curr_index][0]
            }
        }
        else if edges.contains_key(&curr_index) {
            for next in edges[&curr_index].iter() {
                if (edges.contains_key(next) || corners.contains_key(next))
                        && *next != perimeter[perimeter.len() - 2] {
                    curr_index = *next;
                    break
                }
            }
        }
    }
    dims.last_mut().map(|dim| *dim += 1).ok_or("")?;

    if dims.len() != 4 {
        Err("Grid does not have four edges")?
    }
    else if dims[0] != dims[2] || dims[1] != dims[3] {
        Err("Grid is not rectangular")?
    }
    else if dims[0] % 2 != 1 || dims[1] % 2 != 1 {
        Err("Grid does not have a central light")?
    }

    Ok(Perimeter { ids: perimeter, rows: dims[0], cols: dims[1] })
}

fn construct_next_row(wires: &HashMap<usize, Vec<usize>>, 
        perimeter_ids: &Vec<usize>, row: usize, cols: usize, prev_row: &Vec<usize>, 
        curr_row: &mut Vec<usize>) -> Result<(), &'static str> {
    curr_row[0] = *perimeter_ids.get(perimeter_ids.len() - row).ok_or("")?;
    curr_row[cols - 1] = perimeter_ids[cols + row - 1];

    for col in 1..cols - 1 {
        'outer: for left_next in wires[&curr_row[col - 1]].iter() {
            for right_next in wires[&prev_row[col]].iter() {
                if *left_next == *right_next && *left_next != prev_row[col - 1] {
                    curr_row[col] = *left_next;
                    break 'outer;
                }
            }
        }
    }

    Ok(())
}

fn match_coordinates(row: usize, cols: usize, 
            curr_row: &Vec<usize>, 
            coordinates: &mut Vec<(usize, usize)>) -> Result<(), &'static str> {
    for col in 0..cols {
        match curr_row[col] {
            id @ 1..=3 => coordinates[id - 1] = (row, col),
            2026 => coordinates[3] = (row, col),
            _ => ()
        }
    }

    Ok(())
}