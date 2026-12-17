use crate::{Context, DayError, DayResult};
use std::collections::{HashSet, VecDeque};

pub const NAME: &str = "Icy Expanse";

const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

type Region = Vec<Vec<bool>>;
type Positions = Vec<(usize, usize)>;

fn parse(context: &Context) -> Result<Vec<(Region, Positions, Positions)>, DayError> {
    let mut lines = context.input.lines().enumerate().peekable();
    let mut regions = Vec::new();
    let mut start_i = 0;
    loop {
        let mut region: Vec<Vec<bool>> = Vec::new();
        let mut starts: Vec<(usize, usize)> = Vec::new();
        let mut shelters: Vec<(usize, usize)> = Vec::new();
        while let Some(&(i, line)) = lines.peek() {
            if line.is_empty() {
                break;
            }
            lines.next();
            let row = line
                .chars()
                .enumerate()
                .map(|(j, c)| match c {
                    '#' => Ok(false),
                    '.' => Ok(true),
                    '@' => {
                        starts.push((j, i - start_i));
                        Ok(true)
                    }
                    'S' => {
                        shelters.push((j, i - start_i));
                        Ok(true)
                    }
                    _ => Err(context.err_invalid_input(i, j, "unknown character in region")),
                })
                .collect::<Result<Vec<_>, _>>()?;
            if let Some(existing) = region.first()
                && row.len() != existing.len()
            {
                return Err(context.err_invalid_input(i, 0, "inconsistent row width in region"));
            }
            region.push(row);
        }
        if region.is_empty() {
            // lines.next() guaranteed to be non-empty because we checked for empty lines above,
            // and because initial input is non-empty, and because we check that loop starts lines remaining
            return Err(context.err_invalid_input(lines.next().unwrap().0, 0, "empty region"));
        }
        regions.push((region, starts, shelters));
        // already peeked
        lines.next();
        match lines.peek() {
            Some(&(i, line)) => {
                if line.is_empty() {
                    return Err(context.err_invalid_input(i, 0, "found consecutive empty lines"));
                }
                start_i = i;
            }
            None => break,
        }
    }
    Ok(regions)
}

fn find_shelter(region: &Region, shelters: &Positions, x: usize, y: usize) -> Result<u32, ()> {
    let shelters: HashSet<_> = shelters.iter().copied().collect();
    let mut distance: Vec<Vec<Option<u32>>> = vec![vec![None; region[0].len()]; region.len()];
    // DFS is enough - Dijkstra is not needed as all distances are 1
    let mut queue = VecDeque::from([(x, y, 0u32)]);
    while let Some((x, y, d)) = queue.pop_front() {
        if shelters.contains(&(x, y)) {
            return Ok(d);
        } else if let Some(d2) = distance[y][x]
            && d2 <= d
        {
            continue;
        }
        distance[y][x] = Some(d);
        // Check all neighbours
        for (dx, dy) in DIRS {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || nx >= region[0].len() as i32 || ny < 0 || ny >= region.len() as i32 {
                continue;
            }
            let nx = nx as usize;
            let ny = ny as usize;
            if region[ny][nx] {
                queue.push_back((nx, ny, d + 1));
            }
        }
    }
    Err(())
}

pub fn run(context: &mut Context) -> DayResult {
    let regions = parse(context)?;

    if context.should_run_part1() {
        context.result(
            regions
                .iter()
                .try_fold(1, |acc, (region, starts, shelters)| {
                    Ok(acc
                        * starts
                            .iter()
                            .try_fold(0, |acc, &(x, y)| Ok(acc + find_shelter(region, shelters, x, y)?))?
                            as u64)
                })
                .map_err(|_: ()| context.err_generic("no solution found"))?,
        )?;
    }

    Ok(())
}
