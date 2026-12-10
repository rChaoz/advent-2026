use crate::{Context, DayError, DayResult, RunType};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

pub const NAME: &str = "Lava Flows";

static PATTERN_EXACT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\w+) is at (\d{1,8}),(\d{1,8})$").unwrap());
static PATTERN_DELTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+) is ([+-]\d{1,8}),([+-]\d{1,8}) from (\w+)$").unwrap());
static PATTERN_BETWEEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap());

#[derive(Debug, Clone, Eq, PartialEq)]
struct Instruction<'a> {
    loc: &'a str,
    body: InstructionBody<'a>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum InstructionBody<'a> {
    Exact { x: i32, y: i32 },
    Delta { dx: i32, dy: i32, other: &'a str },
    Between { first: &'a str, second: &'a str },
}

fn parse<'a>(context: &Context, input: &'a str) -> Result<Vec<Instruction<'a>>, DayError> {
    input
        .lines()
        .enumerate()
        .map(|(i, line)| {
            if let Some(c) = PATTERN_EXACT.captures(line) {
                Ok(Instruction {
                    loc: c.get(1).unwrap().as_str(),
                    body: InstructionBody::Exact {
                        x: c[2].parse().unwrap(),
                        y: c[3].parse().unwrap(),
                    },
                })
            } else if let Some(c) = PATTERN_DELTA.captures(line) {
                Ok(Instruction {
                    loc: c.get(1).unwrap().as_str(),
                    body: InstructionBody::Delta {
                        dx: c[2].parse().unwrap(),
                        dy: c[3].parse().unwrap(),
                        other: c.get(4).unwrap().as_str(),
                    },
                })
            } else if let Some(c) = PATTERN_BETWEEN.captures(line) {
                Ok(Instruction {
                    loc: c.get(1).unwrap().as_str(),
                    body: InstructionBody::Between {
                        first: c.get(2).unwrap().as_str(),
                        second: c.get(3).unwrap().as_str(),
                    },
                })
            } else {
                Err(context.err_invalid_input(i, 0, "invalid instruction"))
            }
        })
        .collect()
}

/// Apply instructions simply: instructions like "X is between A and B" are only used to resolve X.
/// If a dependency variable like A  is unknown, its instruction "A is ..." is processed next.
///
/// BFS-like (non-recursive) approach.
fn apply_instructions(
    context: &Context,
    instructions: &Vec<Instruction>,
    target: &str,
) -> Result<(i32, i32), DayError> {
    let instructions_map = instructions.iter().map(|i| (i.loc, &i.body)).collect::<HashMap<_, _>>();
    let mut values: HashMap<&str, (i32, i32)> = HashMap::new();
    // Stack to resolve in order, set to avoid loops
    let mut stack = vec![target];
    let mut set: HashSet<&str> = HashSet::from_iter(stack.iter().copied());

    while !stack.is_empty() {
        let current = *stack.last().unwrap();
        if !values.contains_key(current) {
            match **instructions_map
                .get(current)
                .ok_or_else(|| context.err_generic(format!("no instruction found for {current}")))?
            {
                InstructionBody::Exact { x, y } => {
                    values.insert(current, (x, y));
                }
                InstructionBody::Delta { dx, dy, other } => {
                    if let Some((other_x, other_y)) = values.get(other) {
                        values.insert(current, (other_x + dx, other_y + dy));
                    } else if set.contains(other) {
                        return Err(context
                            .err_generic(format!("loop: need already unknown {other} while resolving {current}")));
                    } else {
                        set.insert(other);
                        stack.push(other);
                        continue;
                    }
                }
                InstructionBody::Between { first, second } => {
                    if let Some((x1, y1)) = values.get(first)
                        && let Some((x2, y2)) = values.get(second)
                    {
                        values.insert(current, ((x1 + x2) / 2, (y1 + y2) / 2));
                    } else if set.contains(first) || set.contains(second) {
                        return Err(context.err_generic(format!(
                            "loop: need already unknown {first}/{second} while resolving {current}"
                        )));
                    } else {
                        set.insert(first);
                        stack.push(first);
                        set.insert(second);
                        stack.push(second);
                        continue;
                    }
                }
            }
        }
        set.remove(current);
        stack.pop();
    }
    Ok(values[target])
}

pub fn run(context: &mut Context) -> DayResult {
    let instructions = parse(context, context.input)?;

    // Part 1
    let result = apply_instructions(context, &instructions, "SHOVEL")?;
    context.result(format!("{},{}", result.0, result.1))?;

    // Part 2 - resolve instructions in any direction, e.g. "X is between A and B" can be used to resolve either
    // X, A or B, based on the other two
    if context.run_type == RunType::Examples {
        return context.result("(no solution for example)");
    }
    let instructions_map = {
        let mut map: HashMap<&str, Vec<&Instruction>> = HashMap::new();
        for instruction in &instructions {
            map.entry(instruction.loc).or_default().push(instruction);
            match instruction.body {
                InstructionBody::Exact { .. } => {}
                InstructionBody::Delta { other, .. } => {
                    map.entry(other).or_default().push(instruction);
                }
                InstructionBody::Between { first, second } => {
                    map.entry(first).or_default().push(instruction);
                    map.entry(second).or_default().push(instruction);
                }
            }
        }
        map
    };
    // let result = reduce_instructions(context, &instructions, "X")?;
    // context.result(format!("{},{}", result.0, result.1))?;

    Ok(())
}
