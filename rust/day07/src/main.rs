use std::{env, fs};
use std::collections::{HashMap};
use numr::prelude::{CpuDevice, CpuRuntime, Tensor};
use numr::runtime::Runtime;
use numr::algorithm::LinearAlgebraAlgorithms;
use numr::ops::MatmulOps;

mod vector2d;
use crate::vector2d::Vector2D;

fn main() -> Result<(), String> {
    let q = env::args().nth(1).map(|x| x.parse()).unwrap_or(Ok(0)).unwrap_or(0);

    match q {
        0 => {
            let instructions = fs::read_to_string("input.txt")
                .map_err(|_| "Unable to read input.txt".to_string())?
                .lines()
                .map(parse_instructions)
                .collect::<Result<HashMap<_, _>, _>>()?;

            let mut known_set = HashMap::<&str, Vector2D>::new();
            let mut stack = vec!["SHOVEL"];

            while stack.len() > 0 {
                let target: &str = &stack.last().unwrap();
                if !instructions.contains_key(&target as &str) {
                    Err(format!("Unable to find instruction for target {}", target))?;
                }
                match instructions[target] {
                    Instruction::At{coords} => {
                        known_set.insert(target, coords);
                        stack.pop();
                    },
                    Instruction::From{ref start, coords} => {
                        if known_set.contains_key(start as &str) {
                            let start_coords = known_set[start as &str];
                            known_set.insert(target, start_coords + coords);
                            stack.pop();
                        }
                        else {
                            stack.push(&start);
                        }
                    },
                    Instruction::Between{ref start, ref end} => {
                        if known_set.contains_key(start as &str)
                                && known_set.contains_key(end as &str) {
                            let start_coords = known_set[start as &str];
                            let end_coords = known_set[end as &str];
                            let sum_coords = start_coords + end_coords;
                            if sum_coords.x % 2 != 0 || sum_coords.y % 2 != 0 {
                                return Err(format!("Attempted to halve non-even vector ({}, {})", sum_coords.x, sum_coords.y));
                            }
                            known_set.insert(
                                target, 
                                Vector2D { x: sum_coords.x / 2, y: sum_coords.y / 2});
                            stack.pop();
                        }
                        else {
                            stack.push(&start);
                            stack.push(&end);
                        }
                    },
                }
            }

            Ok(println!("{},{}", known_set["SHOVEL"].x, known_set["SHOVEL"].y))
        },
        1 => {
            let instructions = fs::read_to_string("input.txt")
                .map_err(|_| "Unable to read input.txt".to_string())?
                .lines()
                .map(parse_instructions)
                .collect::<Result<Vec<_>, _>>()?;

            let mut point_set = HashMap::new();
            for (point, instruction) in instructions.iter() {
                if !point_set.contains_key(point) {
                    point_set.insert(point, point_set.len());
                }
                match instruction {
                    Instruction::At{..} => (),
                    Instruction::From{start, ..} => {
                        if !point_set.contains_key(start) {
                            point_set.insert(start, point_set.len());
                        }
                    },
                    Instruction::Between{start, end} => {
                        if !point_set.contains_key(start) {
                            point_set.insert(start, point_set.len());
                        }
                        if !point_set.contains_key(end) {
                            point_set.insert(end, point_set.len());
                        }
                    },
                }
            }

            let matrix_iters = instructions.iter()
                .map(|instruction| instruction_to_matrix_row(instruction, &point_set))
                .unzip::<_, _, Vec<_>, Vec<_>>();
            let a_vec = matrix_iters.0.into_iter().flatten().collect::<Vec<_>>();
            let y_vec = matrix_iters.1.into_iter().flatten().collect::<Vec<_>>();

            let device = CpuDevice::new();
            let client = CpuRuntime::default_client(&device);
            let a = Tensor::from_slice(&a_vec[..], &[instructions.len(), point_set.len()], &device).map_err(|_| format!("109"))?;
            let y = Tensor::from_slice(&y_vec[..], &[instructions.len(), 2], &device).map_err(|_| format!("110"))?;

            let at = a.transpose(0, 1).map_err(|_| format!("111"))?;
            let ata = client.matmul(&at, &a).map_err(|_| format!("112"))?;

            let iata = client.pinverse(&ata, None).map_err(|_| format!("115"))?;

            let x: Vec<f64> = client.matmul(&client.matmul(&iata, &at).map_err(|_| format!("120"))?, &y).map_err(|_| format!("120"))?.to_vec();
            let xi = point_set[&"X".to_string()];

            Ok(println!("{},{}", x[xi * 2].round() as isize, x[xi * 2 + 1].round() as isize))
        },
        _ => Err(format!("Unknown question number {}", q))?,
    }
}

#[derive(Debug)]
enum Instruction {
    At{coords: Vector2D},
    From{start: String, coords: Vector2D},
    Between{start: String, end: String},
}

fn parse_instructions(line: &str) -> Result<(String, Instruction), String> {
    let parts = line.split(" is ").collect::<Vec<_>>();
    if parts.len() != 2 {
        Err(format!("Instruction did not contain exactly one is ({})", line))?;
    }
    let name = parts[0].to_string();

    if let Some(suffix) = parts[1].strip_prefix("at ") {
        Ok((
            name,
            Instruction::At{coords: parse_coordinate(suffix)?},
        ))
    }
    else if let Some(suffix) = parts[1].strip_prefix("between ") {
        let anchors = suffix.split(" and ").collect::<Vec<_>>();
        if anchors.len() != 2 {
            Err(format!("Between instruction did not contain exactly two anchors ({})", line))?;
        }
        Ok((
            name, 
            Instruction::Between{
                start: anchors[0].to_string(),
                end: anchors[1].to_string(),
            }
        ))
    }
    else {
        let from_parts = parts[1].split(" from ").collect::<Vec<_>>();
        if from_parts.len() != 2 {
            Err(format!("From instruction did not contain exactly one from ({})", line))?;
        }
        Ok(( 
            name, 
            Instruction::From{
                start: from_parts[1].to_string(),
                coords: parse_coordinate(from_parts[0])?,
            }
        ))
    }
}

fn parse_coordinate(s: &str) -> Result<Vector2D, String> {
    let coords = s
        .split(",")
        .map(|num_s| num_s.parse::<isize>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| format!("Failed to parse coordinates ({})", s))?;
    if coords.len() != 2 {
        Err(format!("Coordinates ({}) have more than two parts", s))?;
    }
    Ok(Vector2D { x: coords[0], y: coords[1] })
}

fn instruction_to_matrix_row(instruction: &(String, Instruction), point_set: &HashMap<&String, usize>) -> (Vec<f64>, [f64; 2]) {
    let mut row = vec![0.; point_set.len()];
    match instruction.1 {
        Instruction::At{coords} => {
            row[point_set[&instruction.0]] = 1.;
            (row, [coords.x as f64, coords.y as f64])
        }
        Instruction::From{ref start, coords: delta} => {
            row[point_set[&instruction.0]] = 1.;
            row[point_set[&start]] = -1.;
            (row, [delta.x as f64, delta.y as f64])
        }
        Instruction::Between{ref start, ref end} => {
            row[point_set[&instruction.0]] = 2.;
            row[point_set[&start]] = -1.;
            row[point_set[&end]] = -1.;
            (row, [0., 0.])
        }
    }
}
