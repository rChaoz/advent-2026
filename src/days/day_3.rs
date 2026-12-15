use crate::{Context, DayError, DayResult};
use std::cmp::min;

pub const NAME: &str = "Foggy Forest";

fn parse(context: &Context) -> Result<Vec<Vec<bool>>, DayError> {
    let map = context
        .input
        .lines()
        .enumerate()
        .map(|(i, line)| {
            line.chars()
                .enumerate()
                .map(|(j, c)| match c {
                    '.' => Ok(false),
                    '#' => Ok(true),
                    _ => Err(context.err_invalid_input(i, j, "unknown character, should be '.' or '#'")),
                })
                .collect()
        })
        .collect::<Result<Vec<Vec<_>>, _>>()?;
    let len = map[0].len();
    for (i, row) in map.iter().enumerate() {
        if row.len() != len {
            return Err(context.err_invalid_input(i, row.len(), "all rows should have the same length"));
        }
    }
    Ok(map)
}

pub fn run(context: &mut Context) -> DayResult {
    // Shared parsing
    let map = parse(context)?;

    // Part 1
    if context.should_run_part1() {
        let mut squares = 0u32;
        for (i, row) in map.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate() {
                if !cell {
                    continue;
                }
                for (d, &cell) in row.iter().skip(j + 1).enumerate() {
                    let j2 = j + d + 1;
                    if !cell {
                        continue;
                    }
                    if let Some(row) = map.get(i + j2 - j) {
                        if row[j] && row[j2] {
                            squares += 1;
                        }
                    }
                }
            }
        }
        context.result(squares)?;
    }

    // Part 2
    if context.should_run_part2() {
        let mut squares = 0u32;
        // Example for d1 = 5, d2 = 1:
        //   0 1 2 3 4 5 6 j
        // 0 . # . . . . .   <- p1
        // 1 . . . . . . #   <- p2
        // 2 . . . . . . .
        // 3 . . . . . . .
        // 4 . . . . . . .
        // 5 # . . . . . .   <- p4
        // 6 . . . . . # .   <- p3
        // i
        //
        // p1:  j           ; i
        // p2:  j + d1      ; i + d2
        // p3:  j + d1 - d2 ; i + d2 + d1
        // p4:  j - d2      ; i + d1
        //
        // We pick d1/d2 so that none of the equations above for p2/p3/p4 can be outside map.
        // Considering that each coordinate must be >= 0:
        // p3: d2 <= j + d1
        // p4: d2 <= j
        // Considering that each coordinate must be < max_j / max_i (`row.len()` / `map.len()`):
        // p2:  d1 < max_j - j      ; d2 < max_i - i
        // p3:  d2 > j + d1 - max_j ; d2 < max_i - i - d1
        // p4:  d2 > j - max_j      ; d1 < max_i - i
        for (i, row) in map.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate() {
                // p1
                if !cell {
                    continue;
                }
                for d1 in 1..min(row.len() - j, map.len() - i) {
                    for d2 in (j + d1).saturating_sub(row.len())..min(map.len() - i - d1, j + 1) {
                        if map[i + d2][j + d1] && map[i + d2 + d1][j + d1 - d2] && map[i + d1][j - d2] {
                            squares += 1;
                        }
                    }
                }
            }
        }
        context.result(squares)?;
    }

    Ok(())
}
