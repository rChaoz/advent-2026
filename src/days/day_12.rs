use crate::{Context, DayError, DayResult};
use regex::Regex;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::iter::Peekable;

pub const NAME: &str = "Unfathomable Workshop";

type RecursiveRoom = Vec<Vec<char>>;
type MundaneRoom = Vec<Vec<bool>>;
// Undirected graph
type RoomGraph = HashMap<(usize, usize), Vec<(usize, usize, u64)>>;

const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

fn parse(context: &Context) -> Result<Vec<(char, RecursiveRoom, MundaneRoom)>, DayError> {
    let title_regex = Regex::new(r#"^Room "(.)":$"#).unwrap();

    // Quickly get all known rooms so we can validate recursive rooms to ensure they don't contain unknown references
    let known_rooms: HashSet<char> = context
        .input
        .lines()
        .filter_map(|line| {
            title_regex
                .captures(line)
                .map(|captures| captures[1].chars().next().unwrap())
        })
        .collect();

    fn expect_empty<'a>(
        context: &Context,
        index: usize,
        lines: &mut impl Iterator<Item = (usize, &'a str)>,
    ) -> DayResult {
        if let Some((i, line)) = lines.next() {
            if line.is_empty() {
                Ok(())
            } else {
                Err(context.err_invalid_input(i, 0, "expected empty line"))
            }
        } else {
            Err(context.err_invalid_input(index, 0, "unexpected end of room data"))
        }
    }

    fn parse_room<'a, T>(
        context: &Context,
        index: usize,
        lines: &mut Peekable<impl Iterator<Item = (usize, &'a str)>>,
        transform: impl Fn(usize, usize, char) -> Result<T, DayError>,
    ) -> Result<Vec<Vec<T>>, DayError> {
        let mut room: Vec<Vec<T>> = Vec::new();
        while let Some(&(i, line)) = lines.peek() {
            if line.is_empty() {
                break;
            }
            lines.next();
            let row = line
                .chars()
                .enumerate()
                .map(|(j, c)| transform(i, j, c))
                .collect::<Result<Vec<_>, _>>()?;
            if let Some(first) = room.first()
                && row.len() != first.len()
            {
                return Err(context.err_invalid_input(i, 0, "inconsistent row length in room"));
            }
            room.push(row);
        }
        if room.is_empty() {
            Err(context.err_invalid_input(index, 0, "expected room content"))
        } else {
            Ok(room)
        }
    }

    let mut lines = context.input.lines().enumerate().peekable();
    let mut rooms: Vec<(char, RecursiveRoom, MundaneRoom)> = Vec::new();
    let mut last_index = 0;
    loop {
        let Some((i, title)) = lines.next() else {
            return Err(context.err_invalid_input(last_index, 0, "expected room title"));
        };

        let id = title_regex
            .captures(title)
            .ok_or_else(|| context.err_invalid_input(i, 0, "title does not match pattern"))?[1]
            .chars()
            .next()
            .unwrap();
        expect_empty(context, i, &mut lines)?;

        let recursive_room = parse_room(context, i + 1, &mut lines, |i, j, c| {
            if known_rooms.contains(&c) {
                Ok(c)
            } else {
                Err(context.err_invalid_input(i, j, "unknown room"))
            }
        })?;
        expect_empty(context, i, &mut lines)?;

        let mundane_room = parse_room(context, i + recursive_room.len() + 1, &mut lines, |i, j, c| match c {
            '#' => Ok(false),
            '.' => Ok(true),
            _ => Err(context.err_invalid_input(i, j, "mundane room should contain only '#' or '.'")),
        })?;

        if recursive_room.len() != mundane_room.len() || recursive_room[0].len() != mundane_room[0].len() {
            return Err(context.err_invalid_input(i, 0, "all rooms should have the same size"));
        }
        if let Some((_, first_recursive, first_mundane)) = rooms.first()
            && (recursive_room.len() != first_recursive.len() || recursive_room[0].len() != first_mundane[0].len())
        {
            return Err(context.err_invalid_input(i, 0, "all rooms should have the same size"));
        }

        rooms.push((id, recursive_room, mundane_room));

        // Expect 2 empty lines or end of input
        if let Some((i1, line1)) = lines.next() {
            if !line1.is_empty() {
                return Err(context.err_invalid_input(i1, 0, "expected empty line"));
            }
            if let Some((i2, line2)) = lines.next() {
                if !line2.is_empty() {
                    return Err(context.err_invalid_input(i2, 0, "expected empty line"));
                }
                last_index = i2;
            } else {
                return Err(context.err_invalid_input(i1, 0, "expected two empty lines or end of input"));
            }
        } else {
            break;
        }
    }
    Ok(rooms)
}

fn create_room_graph(room: &MundaneRoom) -> RoomGraph {
    let mut graph: RoomGraph = HashMap::new();

    fn connection(graph: &mut RoomGraph, x1: usize, y1: usize, x2: usize, y2: usize, distance: u64) {
        let v = graph.entry((x1, y1)).or_default();
        if !v.contains(&(x2, y2, distance)) {
            v.push((x2, y2, distance));
        }
        let v = graph.entry((x2, y2)).or_default();
        if !v.contains(&(x1, y1, distance)) {
            v.push((x1, y1, distance));
        }
    }

    // Dijkstra not needed as all distances are 1
    fn bfs(graph: &mut RoomGraph, room: &MundaneRoom, start_x: usize, start_y: usize) {
        let mut queue = VecDeque::from([(start_x, start_y, 0u64)]);
        let mut vis = HashSet::from([(start_x, start_y)]);
        while let Some((x, y, d)) = queue.pop_front() {
            let d = d + 1;
            for (dx, dy) in DIRS {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx < 0 || nx >= room[0].len() as i32 || ny < 0 || ny >= room.len() as i32 {
                    continue;
                }
                let nx = nx as usize;
                let ny = ny as usize;
                if vis.contains(&(nx, ny)) || !room[ny][nx] {
                    continue;
                }
                vis.insert((nx, ny));
                if nx == 0 || nx == room[0].len() - 1 || ny == 0 || ny == room.len() - 1 {
                    connection(graph, start_x, start_y, nx, ny, d);
                } else {
                    queue.push_back((nx, ny, d));
                }
            }
        }
    }

    bfs(&mut graph, room, room[0].len() / 2, 0);
    bfs(&mut graph, room, room[0].len() / 2, room.len() - 1);
    bfs(&mut graph, room, 0, room.len() / 2);
    // Since it's an undirected graph, we already know the connections from the other 3 directions,
    // the next line would just give us the connections we already have.
    // bfs(&mut graph, room, room[0].len() - 1, room.len() / 2);

    graph
}

#[derive(Debug, Eq)]
struct Entry {
    x: usize,
    y: usize,
    distance: u64,
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.distance == other.distance
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is max-heap, we want min distance
        self.distance.cmp(&other.distance).reverse()
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn expand_room_graph(graphs: &HashMap<char, RoomGraph>, room: &RecursiveRoom, expansion: u32) -> RoomGraph {
    let mut graph: RoomGraph = HashMap::new();
    // Size of inner rooms
    let sx = room[0].len().pow(expansion + 1);
    let sy = room.len().pow(expansion + 1);
    // Size of large room
    let fx = sx * room[0].len();
    let fy = sy * room.len();

    // Merge all subgraphs into one large graph
    for (i, row) in room.iter().enumerate() {
        let dy = sx * i;
        for (j, room) in row.iter().enumerate() {
            let dx = sy * j;
            for (&(start_x, start_y), adj) in &graphs[room] {
                let v = graph.entry((start_x + dx, start_y + dy)).or_default();
                for &(end_x, end_y, distance) in adj {
                    v.push((end_x + dx, end_y + dy, distance));
                }
            }
        }
    }

    // Add connections between inner rooms
    for y in 0..room.len() {
        for x in 0..room[0].len() {
            // Top-left corner of inner room
            let tx = x * sx;
            let ty = y * sy;
            // Add connection to upper room
            if y > 0 {
                // Middle-top point of room
                let mx = tx + sx / 2;
                let my = ty;
                graph.entry((mx, my)).or_default().push((mx, my - 1, 1));
                graph.entry((mx, my - 1)).or_default().push((mx, my, 1));
            }
            // Add connection to left room
            if x > 0 {
                // Middle-left point of room
                let mx = tx;
                let my = ty + sy / 2;
                graph.entry((mx, my)).or_default().push((mx - 1, my, 1));
                graph.entry((mx - 1, my)).or_default().push((mx, my, 1));
            }
        }
    }

    // Reduce graph to keep only vertices on the room's edges
    let mut reduced_graph: RoomGraph = HashMap::new();

    // Apply Dijkstra from every point on an edge, to find distance to every other point on an edge
    // Floyd–Warshall is way too slow as number of vertices is > 1000 ( O(N^3) )
    for &(x1, y1) in graph.keys() {
        if x1 != 0 && x1 != fx - 1 && y1 != 0 && y1 != fy - 1 {
            continue;
        }

        let mut queue = BinaryHeap::from([Entry {
            x: x1,
            y: y1,
            distance: 0,
        }]);
        let mut dist: HashMap<(usize, usize), u64> = HashMap::from([((x1, y1), 0)]);

        while let Some(entry) = queue.pop() {
            if let Some(&current) = dist.get(&(entry.x, entry.y))
                && current < entry.distance
            {
                continue;
            }
            let Some(adj) = graph.get(&(entry.x, entry.y)) else {
                continue;
            };
            for &(x, y, d) in adj {
                let distance = entry.distance + d;
                if let Some(&current) = dist.get(&(x, y))
                    && current <= distance
                {
                    continue;
                }
                queue.push(Entry { x, y, distance });
                dist.insert((x, y), distance);
            }
        }

        for ((x2, y2), distance) in dist {
            if (x1 != 0 && x1 != fx - 1 && y1 != 0 && y1 != fy - 1)
                || (x2 != 0 && x2 != fx - 1 && y2 != 0 && y2 != fy - 1)
                || (x1 == x2 && y1 == y2)
            {
                continue;
            }
            reduced_graph.entry((x1, y1)).or_default().push((x2, y2, distance));
        }
    }

    reduced_graph
}

pub fn run(context: &mut Context) -> DayResult {
    let rooms = parse(context)?;

    if context.should_run_part1() {
        // First, for every mundane room, create a graph of connections between different edge points
        let mut graphs = rooms
            .iter()
            .map(|(id, _, room)| (*id, create_room_graph(room)))
            .collect::<HashMap<_, _>>();

        // Recursively expand every room and create its graph of connections based on inner ones, 9 times
        // (the problem does not consider the first expansion to be recursive, hence 8 recursive = 9 total)
        for expansion in 0..9 {
            graphs = rooms
                .iter()
                .map(|(id, room, _)| (*id, { expand_room_graph(&graphs, room, expansion) }))
                .collect::<HashMap<_, _>>();
        }

        // Find the minimum distance between any node on left edge to any node on right edge
        let max_x = rooms[0].1[0].len().pow(10) - 1;

        context.result(
            graphs[&'T']
                .iter()
                .filter_map(|(&(start_x, _start_y), adj)| {
                    if start_x != 0 {
                        None
                    } else {
                        adj.iter()
                            .filter_map(
                                |&(end_x, _end_y, distance)| {
                                    if end_x != max_x { None } else { Some(distance) }
                                },
                            )
                            .min()
                    }
                })
                .min()
                .ok_or_else(|| context.err_generic("no solution found"))?,
        )?;
    }

    if context.should_run_part2() {
        context.result("Merry Christmas!")?;
    }

    Ok(())
}
