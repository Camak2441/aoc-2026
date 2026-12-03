
fn main() -> std::io::Result<()> {
    let q = std::env::args().nth(1).map(|x| x.parse()).unwrap_or(Ok(0)).unwrap_or(0);

    let grid = parse_grid(std::fs::read_to_string("input.txt")?);
    let rows = grid.rows;
    let cols = grid.cols;

    let min_dim = std::cmp::min(rows, cols);

    match q {
        0 => {
            let mut squares = 0;

            for size in 1..min_dim {
                for row in 0..(rows - size) {
                    for col in 0..(cols - size) {
                        if grid.elements[row][col] 
                        && grid.elements[row + size][col] 
                        && grid.elements[row + size][col + size] 
                        && grid.elements[row][col + size] {
                            squares += 1
                        }
                    }
                }
            }

            Ok(println!("{}", squares))
        },
        1 => {
            let mut squares = 0;

            for size in 1..min_dim {
                for angle_offset in 0..size {
                    for row in 0..(rows - size) {
                        for col in 0..(cols - size) {
                            if grid.elements[row + angle_offset][col] 
                            && grid.elements[row + size][col + angle_offset] 
                            && grid.elements[row + size - angle_offset][col + size] 
                            && grid.elements[row][col + size - angle_offset] {
                                squares += 1
                            }
                        }
                    }
                }
            }

            Ok(println!("{}", squares))
        },
        2 => {
            let mut point_queue = vec![];

            for row in 0..rows {
                for col in 0..cols {
                    if grid.elements[row][col] {
                        point_queue.push((row, col))
                    }
                }
            }

            let mut squares = 0;

            for ipoint in 0..point_queue.len() {
                for jpoint in ipoint..point_queue.len() {
                    let pointi = point_queue[ipoint];
                    let pointj = point_queue[jpoint];
                    if pointj.0 < pointi.0 || pointj.1 <= pointi.1 {
                        continue
                    }
                    let (dr, dc) = (pointj.0 - pointi.0, pointj.1 - pointi.1);
                    if pointi.1 < dr || pointj.1 < dr {
                        continue
                    }
                    let (pointkr, pointkc) = (pointi.0 + dc, pointi.1 - dr);
                    let (pointlr, pointlc) = (pointj.0 + dc, pointj.1 - dr);

                    if pointlr < rows && grid.elements[pointkr][pointkc] && grid.elements[pointlr][pointlc] {
                        squares += 1;
                    }
                }
            }

            Ok(println!("{}", squares))
        },
        _ => Err(std::io::Error::other("Unknown question")),
    }
}

fn parse_grid(s: String) -> Grid {
    let mut grid = vec![vec![]];

    let mut rows = 1;
    let mut cols = 0;

    for c in s.trim().chars() {
        match c {
            '\n' => { 
                if cols == 0 {
                    cols = grid.last().unwrap().len()
                }
                else {
                    assert!(cols == grid.last().unwrap().len())
                }
                grid.push(vec![]);
                rows += 1;
            },
            '.' => grid.last_mut().unwrap().push(false),
            '#' => grid.last_mut().unwrap().push(true),
            _ => (),
        }
    }

    Grid {
        elements: grid,
        rows,
        cols,
    }
}

struct Grid {
    elements: Vec<Vec<bool>>,
    rows: usize,
    cols: usize,
}
