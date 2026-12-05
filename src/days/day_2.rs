use std::collections::hash_map::Entry;
use crate::days::util::ContextUtils;
use crate::{Context, DayError, DayResult};
use itertools::Itertools;

pub const NAME: &str = "Fulminating Farmland";

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const WAYPOINT_COUNT: u32 = WAYPOINTS.len() as u32;

fn parse<'a>(context: &Context, mut lines: impl Iterator<Item = (u32, &'a str)>) -> Result<Vec<u32>, DayError> {
    let (_, program) = lines.next().unwrap();
    if lines.next().is_some() {
        return Err(context.err_invalid_input(2, 1, "expected single line of input"));
    }
    program
        .chars()
        .enumerate()
        .map(|(index, char)| {
            WAYPOINTS
                .iter()
                .position(|&c| c == char)
                .map(|pos| pos as u32)
                .ok_or_else(|| {
                    context.err_invalid_input(
                        1,
                        index as u32 + 1,
                        format!(
                            "unknown waypoint: {char}, should be one of: {}",
                            WAYPOINTS.iter().join(", ")
                        ),
                    )
                })
        })
        .collect::<Result<Vec<_>, _>>()
}

fn distance_between(current: u32, target: u32) -> u32 {
    if target > current {
        target - current
    } else {
        WAYPOINT_COUNT + target - current
    }
}

pub fn run(context: &mut Context) -> DayResult {
    // Part 1
    let mut program = parse(context, context.input_lines()?)?;
    context.result(
        program
            .iter()
            .fold((0u32, 0u32), |(current, distance), &next| {
                (next, distance + distance_between(current, next))
            })
            .1,
    )?;

    // Part 2
    if let Some(lines) = context.input_lines2()? {
        program = parse(context, lines)?;
    }

    let mut counts = program.into_iter().counts();
    let mut distance = 0u32;
    let mut current = 0u32;
    'outer: while !counts.is_empty() {
        for i in 0..WAYPOINT_COUNT {
            let target = if current >= i { current - i } else { WAYPOINT_COUNT + current - i };
            if let Entry::Occupied(mut entry) = counts.entry(target) {
                distance += WAYPOINT_COUNT - i;
                current = target;
                let count = entry.get_mut();
                if *count == 1 {
                    entry.remove_entry();
                } else {
                    *count -= 1;
                }
                continue 'outer;
            }
        }
        panic!("map not empty but did not find any targets");
    }
    context.result(distance)?;

    Ok(())
}
