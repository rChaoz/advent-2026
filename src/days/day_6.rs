use crate::{Context, DayError, DayResult, RunType};
#[cfg_attr(not(debug_assertions), allow(unused))]
use itertools::Itertools;
use std::collections::HashMap;
use std::mem::swap;

pub const NAME: &str = "Obscured Airfield";

type Coords = (i32, i32);
type Coords3 = [Coords; 4];

fn parse(context: &Context) -> Result<HashMap<u32, Vec<u32>>, DayError> {
    let mut adj: HashMap<u32, Vec<u32>> = HashMap::new();
    for (i, line) in context.input.lines().enumerate() {
        let col = |s: &str| s.as_ptr() as usize - line.as_ptr() as usize;
        let mut add_connection = |from: u32, to: u32| {
            let vec = adj.entry(from).or_default();
            if vec.contains(&to) {
                Err(context.err_invalid_input(i, 0, format!("duplicate connection found: {from}-{to}")))
            } else {
                vec.push(to);
                Ok(())
            }
        };
        let parse_num = |s: &str| {
            let num = s
                .parse::<u32>()
                .map_err(|err| context.err_invalid_input(i, col(s), format!("could not parse as number: {err}")))?;
            if num == 0 {
                Err(context.err_invalid_input(i, col(s), "light number must be > 0"))
            } else {
                Ok(num)
            }
        };

        let (from, to) = line
            .split_once('-')
            .ok_or_else(|| context.err_invalid_input(i, 0, "line does not contain '-'"))?;
        let from = parse_num(from)?;
        if to.is_empty() {
            return Err(context.err_invalid_input(i, col(to), "no connections specified"));
        }

        for to in to.split(',').map(parse_num) {
            let to = to?;
            add_connection(from, to)?;
            add_connection(to, from)?;
        }
    }
    Ok(adj)
}

fn create_grid(context: &Context, adj: &HashMap<u32, Vec<u32>>) -> Result<Vec<Vec<u32>>, DayError> {
    // Grid is always a square
    let size = adj.len().isqrt();
    if size * size != adj.len() {
        return Err(context.err_generic(format!("light grid is not a square, has {} lights", adj.len())));
    }
    let mut grid = vec![vec![0; size]; size];

    // Figure out the grid like a puzzle: corner lights have 2 connections, sides have 3, middles have 4.
    // 1. Start from any corner and consider it top-left (rotation is irrelevant).
    // 2. Pick a connection from the corner - it is a side, consider it the top side (transposition is also irrelevant).
    // 3. Walk right along the side by picking the connected light with 3 connections, until reaching the top-right corner.
    // 4. Same algorithm, walk down from the top-left corner. Top and left sides are now known:
    //     X X X X
    //     X
    //     X
    //     X
    // 5. Go through the rest of the grid, left-to-right, top-to-bottom. The correct light is the one connected to both
    //    its left and top neighbours, for example:
    //     1 2 3 4                                    1 2 3 4
    //     5 x <-- look for 2's neighbour       =>    5 8 x <-- look for 3's neighbour
    //     6       that's also 5's neighbour          6         that's also 8's neighbour
    //     7       (but not 1)                        7         (but not 2)

    // 1 - Pick corner
    grid[0][0] = adj
        .iter()
        .find_map(|(&light, connections)| if connections.len() == 2 { Some(light) } else { None })
        .ok_or_else(|| context.err_generic("(1) no light with 2 connections found"))?;

    // false = right ; true = down
    let mut walk_side = |direction: bool| {
        let mut previous = grid[0][0];
        let mut current = adj[&previous][match direction {
            false => 0,
            true => 1,
        }];
        let mut index = 1usize;
        loop {
            match direction {
                false => grid[0][index] = current,
                true => grid[index][0] = current,
            };
            index += 1;
            let connections = &adj[&current];
            if index == grid.len() {
                if connections.len() != 2 {
                    return Err(context.err_generic(format!(
                        "expected {current} (after {previous}) to be corner with 2 connections, but has {}",
                        connections.len()
                    )));
                }
                break;
            } else {
                if connections.len() != 3 {
                    return Err(context.err_generic(format!(
                        "expected {current} (after {previous}) to be side with 3 connections, but has {}",
                        connections.len()
                    )));
                }
                if let Some(next) = connections
                    .iter()
                    .copied()
                    .find(|&light| light != previous && adj[&light].len() < 4)
                {
                    previous = current;
                    current = next;
                } else {
                    return Err(context.err_generic(format!("could not find next side light after {current}")));
                }
            }
        }
        Ok(())
    };

    // 2/3
    walk_side(false)?;
    // 4
    walk_side(true)?;
    // 5
    for i in 1..grid.len() {
        for j in 1..grid.len() {
            grid[i][j] = adj[&grid[i][j - 1]]
                .iter()
                .copied()
                .find(|&light| light != grid[i - 1][j - 1] && adj[&grid[i - 1][j]].contains(&light))
                .ok_or_else(|| {
                    context.err_generic(format!(
                        "could not find common connected light between {} and {}",
                        grid[i][j - 1],
                        grid[i - 1][j]
                    ))
                })?;
        }
    }

    // Print grid
    #[cfg(debug_assertions)]
    if context.run_type == RunType::Examples {
        let sep = "|  ".repeat(grid.len() - 1) + "|";
        for (i, row) in grid.iter().enumerate() {
            if i > 0 {
                println!("{sep}");
            }
            println!("{}", row.iter().join("--"));
        }
    }
    Ok(grid)
}

pub fn run(context: &mut Context) -> DayResult {
    let adj = parse(context)?;
    let grid = create_grid(context, &adj)?;
    if context.should_run_part1() {
        if grid.len() % 2 == 0 {
            return Err(context.err_generic(format!(
                "light grid has even side length {}, does not have center",
                grid.len()
            )));
        }
        context.result(grid[grid.len() / 2][grid.len() / 2])?;
    }

    // Part 2
    if context.should_run_part2() {
        let len = grid.len() as i32;
        let coords_of = |light: u32| {
            grid.iter()
                .enumerate()
                .find_map(|(i, row)| {
                    row.iter()
                        .enumerate()
                        .find_map(|(j, &l)| (l == light).then_some((i as i32, j as i32)))
                })
                .ok_or_else(|| context.err_generic(format!("light {} not found", light)))
        };
        let coordinates: Coords3 = [(0, 0), coords_of(1)?, coords_of(2)?, coords_of(3)?];
        let target_coordinates: Coords3 = match context.run_type {
            RunType::Examples => [(0, 0), (11, 20), (10, 22), (12, 20)],
            RunType::Full => [(0, 0), (47, 30), (29, 59), (56, 35)],
        };
        let target: u32 = match context.run_type {
            RunType::Examples => 7,
            RunType::Full => 2026,
        };
        // Try all possible combinations of rotation (0/90/180/270 deg) and transposition (true/false)
        // Since it's our grid that's wrong, the transformations are always applied in order, from map coords to real coords:
        //   transpose -> rotate -> translate
        for rotation in 0..4 {
            for transposed in [false, true] {
                let transform = |mut coords: Coords, translate: Coords| {
                    if transposed {
                        swap(&mut coords.0, &mut coords.1);
                    }
                    match rotation {
                        0 => {}
                        1 => {
                            swap(&mut coords.0, &mut coords.1);
                            coords.1 = len - coords.1 - 1;
                        }
                        2 => {
                            coords.0 = len - coords.0 - 1;
                            coords.1 = len - coords.1 - 1;
                        }
                        3 => {
                            swap(&mut coords.0, &mut coords.1);
                            coords.0 = len - coords.0 - 1;
                        }
                        _ => panic!("unknown rotation {rotation}"),
                    };
                    coords.0 += translate.0;
                    coords.1 += translate.1;
                    coords
                };

                // Align anchor (light 1) by translation for the current rotation/transposition
                let anchor = transform(coordinates[1], (0, 0));
                let translation = (target_coordinates[1].0 - anchor.0, target_coordinates[1].1 - anchor.1);
                // Check if the other 2 lights, with the same transformation applied, line up
                if transform(coordinates[2], translation) == target_coordinates[2]
                    && transform(coordinates[3], translation) == target_coordinates[3]
                {
                    let result = transform(coords_of(target)?, translation);
                    context.result(format!("{},{}", result.0, result.1))?;
                    return Ok(());
                }
            }
        }

        Err(context.err_generic("no solution found"))
    } else {
        Ok(())
    }
}
