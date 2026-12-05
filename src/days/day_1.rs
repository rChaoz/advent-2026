use std::ops::Mul;
use crate::days::util::ContextUtils;
use crate::{Context, DayResult};
use itertools::Itertools;

pub const NAME: &str = "Dusty Shed";

pub fn run(context: &mut Context) -> DayResult {
    // Parsing
    let nums = context
        .input_lines()?
        .map(|(index, line)| {
            line.parse::<i32>()
                .map_err(|err| context.err_invalid_input(index, 1, format!("not a number: {err}")))
        })
        .collect::<Result<Vec<i32>, _>>()?;
    let nums_sorted = nums.into_iter().counts().into_iter().sorted_by_key(|&(_, count)| count).map(|(num, _)| num).collect::<Vec<_>>();

    // Part 1
    context.result(nums_sorted.iter().copied().tail(3).reduce(i32::mul).unwrap())?;

    // Part 2
    context.result(nums_sorted.iter().copied().take(3).reduce(i32::mul).unwrap())?;

    Ok(())
}
