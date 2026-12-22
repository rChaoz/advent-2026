use crate::{Context, DayError, DayResult};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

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
                return Err(context.err_invalid_input(i, 0, "inconsistent row length in region"));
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

#[derive(Debug, Eq)]
struct Entry {
    robots: Positions,
    distance: u32,
    remaining: u32,
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.distance + self.remaining == other.distance + other.remaining
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse because using max-heap, but we want the minimum distance
        (self.distance + self.remaining)
            .cmp(&(other.distance + other.remaining))
            .reverse()
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn broadcast_find_shelter(region: &Region, shelters: &Positions, starts: &Positions) -> Result<u32, ()> {
    // For every robot, start backwards from the shelter.
    // Find the distance-to-shelter for every accessible point on the region
    let mut distance_to_shelter = vec![vec![999u32; region[0].len()]; region.len()];
    // BFS - Dijkstra not needed, same reason as part 1
    let mut queue: VecDeque<_> = shelters.iter().map(|&(x, y)| (x, y, 0)).collect();
    while let Some((x, y, d)) = queue.pop_front() {
        distance_to_shelter[y][x] = d;
        for (dx, dy) in DIRS {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || ny < 0 || nx >= region[0].len() as i32 || ny >= region.len() as i32 {
                continue;
            }
            let nx = nx as usize;
            let ny = ny as usize;
            if region[ny][nx] && distance_to_shelter[ny][nx] == 999 {
                queue.push_back((nx, ny, d + 1));
            }
        }
    }

    // Backtrack over all possible moves to broadcast at every possible combination of robot positions
    // With Dijkstra-like priority queue, based on *expected* distance (current distance + minimum remaining distance)
    let mut queue = BinaryHeap::from([Entry {
        robots: starts.clone(),
        distance: 0,
        // Irrelevant because will be popped immediately
        remaining: 0,
    }]);
    let mut reached = HashMap::from([(starts.clone(), 0u32)]);
    while let Some(Entry { robots, distance, .. }) = queue.pop() {
        if let Some(&d) = reached.get(&robots)
            && d < distance
        {
            // already reached this position with a better distance
            continue;
        }
        let distance = distance + 1;
        for (dx, dy) in DIRS {
            let next = robots
                .iter()
                .map(|&(x, y)| {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= region[0].len() as i32 || ny >= region.len() as i32 {
                        return (x, y);
                    }
                    let nx = nx as usize;
                    let ny = ny as usize;
                    if region[ny][nx] { (nx, ny) } else { (x, y) }
                })
                .collect::<Vec<_>>();
            if next == *shelters {
                return Ok(distance);
            }
            if let Some(&d) = reached.get(&next)
                && d <= distance
            {
                // already queued this position with the same distance or less
                continue;
            }
            reached.insert(next.clone(), distance);
            queue.push(Entry {
                remaining: next.iter().map(|&(x, y)| distance_to_shelter[y][x]).min().ok_or(())?,
                distance,
                robots: next,
            });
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

    if context.should_run_part2() {
        context.result(
            regions
                .iter()
                .try_fold(1, |acc, (region, starts, shelters)| {
                    Ok(acc * broadcast_find_shelter(region, shelters, starts)? as u64)
                })
                .map_err(|_: ()| context.err_generic("no solution found"))?,
        )?;
    }

    Ok(())
}
