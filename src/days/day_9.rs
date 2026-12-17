use crate::{Context, DayError, DayResult};
use displaythis::Display;
use itertools::Itertools;
use std::ops::Not;

pub const NAME: &str = "Peaceful Parlor";

#[derive(Debug, Copy, Clone, Eq, PartialEq, Display)]
enum Tile {
    #[display("#")]
    Obstruction,
    #[display(".")]
    Damaged,
    #[display("{}", match (.0, .1) {
        (Direction::Up, Direction::Down) | (Direction::Down, Direction::Up) => "│",
        (Direction::Left, Direction::Right) | (Direction::Right, Direction::Left) => "─",
        (Direction::Down, Direction::Right) | (Direction::Right, Direction::Down) => "┌",
        (Direction::Down, Direction::Left) | (Direction::Left, Direction::Down) => "┐",
        (Direction::Up, Direction::Right) | (Direction::Right, Direction::Up) => "└",
        (Direction::Up, Direction::Left) | (Direction::Left, Direction::Up) => "┘",
        _ => unreachable!(),
    })]
    Trace(Direction, Direction),
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Tile {
    fn time_to_print(&self) -> u64 {
        match self {
            Tile::Obstruction => 0,
            Tile::Damaged => 0,
            &Tile::Trace(d1, d2) => match (d1, d2) {
                (Direction::Up, Direction::Down) | (Direction::Down, Direction::Up) => 2,
                (Direction::Left, Direction::Right) | (Direction::Right, Direction::Left) => 3,
                (Direction::Down, Direction::Right) | (Direction::Right, Direction::Down) => 5,
                (Direction::Down, Direction::Left) | (Direction::Left, Direction::Down) => 7,
                (Direction::Up, Direction::Right) | (Direction::Right, Direction::Up) => 11,
                (Direction::Up, Direction::Left) | (Direction::Left, Direction::Up) => 13,
                _ => unreachable!(),
            },
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Tile::Obstruction),
            '.' => Ok(Tile::Damaged),
            '|' => Ok(Tile::Trace(Direction::Up, Direction::Down)),
            '-' => Ok(Tile::Trace(Direction::Left, Direction::Right)),
            'F' => Ok(Tile::Trace(Direction::Down, Direction::Right)),
            '7' => Ok(Tile::Trace(Direction::Down, Direction::Left)),
            'L' => Ok(Tile::Trace(Direction::Up, Direction::Right)),
            'J' => Ok(Tile::Trace(Direction::Up, Direction::Left)),
            _ => Err(()),
        }
    }
}

impl Direction {
    const ALL: [Direction; 4] = [Direction::Up, Direction::Right, Direction::Down, Direction::Left];

    fn value(self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Right => (1, 0),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
        }
    }

    fn apply(self, x: i32, y: i32) -> (i32, i32) {
        let (dx, dy) = self.value();
        (x + dx, y + dy)
    }

    fn opposite(self) -> Direction {
        let (dx, dy) = self.value();
        (-dx, -dy).try_into().unwrap()
    }
}

impl TryFrom<(i32, i32)> for Direction {
    type Error = ();

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        match value {
            (0, -1) => Ok(Direction::Up),
            (1, 0) => Ok(Direction::Right),
            (0, 1) => Ok(Direction::Down),
            (-1, 0) => Ok(Direction::Left),
            _ => Err(()),
        }
    }
}

fn parse(context: &Context) -> Result<Vec<Vec<Tile>>, DayError> {
    context
        .input
        .lines()
        .enumerate()
        .map(|(i, line)| {
            line.chars()
                .enumerate()
                .map(|(j, c)| {
                    c.try_into()
                        .map_err(|_| context.err_invalid_input(i, j, "unknown tile"))
                })
                .collect()
        })
        .collect()
}

/// For a given tile T on the board, returns:
/// - directions where a connection is required, because the neighboring tile is a trace pointing towards T, and
/// - directions where a connection is forbidden, because the neighboring tile is outside the board or is an obstruction.
fn get_connections(board: &Vec<Vec<Tile>>, tx: usize, ty: usize) -> (Vec<Direction>, Vec<Direction>) {
    // For every direction: Some(false) = no connection can be made, Some(true) = connection exists, None = unknown
    let connecting_neighbours = Direction::ALL.map(|dir| {
        let (x, y) = dir.apply(tx as i32, ty as i32);
        (
            dir,
            if x < 0 || x >= board[0].len() as i32 || y < 0 || y >= board.len() as i32 {
                // No connection can be made outside board
                Some(false)
            } else {
                match board[y as usize][x as usize] {
                    // Or to obstructions
                    Tile::Obstruction => Some(false),
                    // Could be connected to damaged traces - unknown for now
                    Tile::Damaged => None,
                    // Definitely to good traces already connecting to this tile
                    Tile::Trace(d1, d2) => Some(d1 == dir.opposite() || d2 == dir.opposite()),
                }
            },
        )
    });
    // Directions in which the neighbouring tile connects to this tile
    let connections = connecting_neighbours
        .iter()
        .copied()
        .filter_map(|(dir, connected)| connected.unwrap_or(false).then_some(dir))
        .collect::<Vec<_>>();
    // Directions in which connections are forbidden
    let no_connections = connecting_neighbours
        .iter()
        .copied()
        .filter_map(|(dir, connected)| connected.unwrap_or(true).not().then_some(dir))
        .collect::<Vec<_>>();
    (connections, no_connections)
}

fn fill_board(board: &mut Vec<Vec<Tile>>) -> Result<(), ()> {
    loop {
        let mut changed = false;
        for i in 0..board.len() {
            for j in 0..board[0].len() {
                if board[i][j] != Tile::Damaged {
                    continue;
                }
                let (connections, no_connections) = get_connections(board, j, i);

                // All traces must have exactly two connections
                if connections.len() > 2 || no_connections.len() > 2 {
                    return Err(());
                }
                // If there are exactly two connections, the tile is known - must connect back to them
                if connections.len() == 2 {
                    changed = true;
                    board[i][j] = Tile::Trace(connections[0], connections[1]);
                } else if no_connections.len() == 2 {
                    // If there are 2 sides with forbidden connections, the tile must connect to the remaining two sides
                    changed = true;
                    let mut iter = Direction::ALL.into_iter().filter(|dir| !no_connections.contains(dir));
                    board[i][j] = Tile::Trace(iter.next().unwrap(), iter.next().unwrap());
                    assert!(iter.next().is_none());
                }
            }
        }
        if !changed {
            break Ok(());
        }
    }
}

/// For unknown damaged traces, recursively try every possible trace.
/// Practical complexity is actually close to O(1) because wrong choices very quickly run into a dead end.
fn backtrack_fill_board(board: Vec<Vec<Tile>>) -> Option<Vec<Vec<Tile>>> {
    // Check if any small loops formed; if there are any, the entire board can't be a single large loop
    let mut vis = vec![vec![false; board[0].len()]; board.len()];
    for i in 0..board.len() {
        for j in 0..board[0].len() {
            if vis[i][j] || !matches!(board[i][j], Tile::Trace(..)) {
                continue;
            }
            let mut x = j;
            let mut y = i;
            let mut prev_x = x;
            let mut prev_y = y;
            // Follow the trace until reaching it again
            let has_loop = loop {
                vis[y][x] = true;
                let Tile::Trace(d1, d2) = board[y][x] else { break false };
                // Find a connecting trace that's not the trace we just came for
                let Some((next_x, next_y)) = [d1, d2].into_iter().find_map(|d| {
                    let (next_x, next_y) = d.apply(x as i32, y as i32);
                    if next_x < 0 || next_x >= board[0].len() as i32 || next_y < 0 || next_y >= board.len() as i32 {
                        return None;
                    }
                    let next_x = next_x as usize;
                    let next_y = next_y as usize;
                    if (next_x != prev_x || next_y != prev_y)
                        && let Tile::Trace(..) = board[next_y][next_x]
                    {
                        Some((next_x, next_y))
                    } else {
                        None
                    }
                }) else {
                    break false;
                };
                if next_x == j && next_y == i {
                    // Reached starting point - found a loop
                    break true;
                }
                prev_x = x;
                prev_y = y;
                x = next_x;
                y = next_y;
            };
            if has_loop {
                // Check if loop covers entire board - if yes, solved
                // If not, board cannot be solved
                return board
                    .iter()
                    .enumerate()
                    .all(|(y, row)| {
                        row.iter()
                            .enumerate()
                            .all(|(x, &tile)| tile == Tile::Obstruction || vis[y][x])
                    })
                    .then_some(board);
            }
        }
    }

    // Find the fist unsolved tile
    if let Some((i, j)) = board.iter().enumerate().find_map(|(i, row)| {
        row.iter()
            .enumerate()
            .find_map(|(j, tile)| if let Tile::Damaged = tile { Some((i, j)) } else { None })
    }) {
        let (connections, no_connections) = get_connections(&board, j, i);
        // Try every possible trace
        for [d1, d2] in Direction::ALL.into_iter().array_combinations::<2>() {
            // Chosen trace must connect to neighbour traces if they connect back to this tile
            if connections.iter().find(|&&dir| dir != d1 && dir != d2).is_some() {
                continue;
            }
            // Chosen trace must not connect outside the board/to obstructions
            if no_connections.iter().find(|&&dir| dir == d1 || dir == d2).is_some() {
                continue;
            }
            // Try the chosen trace
            let mut copy = board.clone();
            copy[i][j] = Tile::Trace(d1, d2);
            if let Err(_) = fill_board(&mut copy) {
                // Leads to contradiction - wrong choice
                continue;
            }

            // Valid trace - continue with the next trace
            if let Some(solved) = backtrack_fill_board(copy) {
                return Some(solved);
            }
        }
        // Dead end - no trace can solve this board
        None
    } else {
        // No unsolved tiles left and no loops? Only possible if entire board is obstructions
        println!("what??");
        None
    }
}

fn calc_print_time(board: &Vec<Vec<Tile>>) -> u64 {
    board.iter().enumerate().fold(0, |acc, (i, row)| {
        acc + row.iter().enumerate().fold(0, |acc, (j, tile)| {
            acc + tile.time_to_print() * (1 + i as u64 + j as u64 * 1000)
        })
    })
}

pub fn run(context: &mut Context) -> DayResult {
    let mut board = parse(context)?;

    // Part 1
    if context.should_run_part1() {
        fill_board(&mut board).map_err(|_| context.err_generic("no solution found"))?;
        context.result(calc_print_time(&board))?;
    }

    // Part 2
    if context.should_run_part2() {
        board = backtrack_fill_board(board).ok_or_else(|| context.err_generic("no solution found"))?;
        context.result(calc_print_time(&board))?;
    }

    Ok(())
}
