use crate::{Context, DayError, DayResult};
use itertools::Itertools;
use std::ops::Add;

pub const NAME: &str = "Perilous Pier";

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const UNKNOWN: char = '?';

fn parse(context: &Context) -> Result<Vec<Vec<char>>, DayError> {
    context
        .input
        .lines()
        .enumerate()
        .map(|(i, line)| {
            line.chars()
                .enumerate()
                .map(|(j, char)| {
                    if char == UNKNOWN || COLORS.contains(&char) {
                        Ok(char)
                    } else {
                        Err(context.err_invalid_input(
                            i,
                            j,
                            format!(
                                "unknown color, should be one of: {} or {}",
                                COLORS.iter().join(", "),
                                UNKNOWN
                            ),
                        ))
                    }
                })
                .collect()
        })
        .collect()
}

/// Brute-force - try all instruction combinations of increasing length
fn find_shortest_instructions(barcode: &Vec<char>) -> u32 {
    fn has_match(barcode: &Vec<char>, instruction: &mut Vec<char>, len: usize) -> bool {
        if instruction.len() == len {
            return barcode
                .iter()
                .copied()
                .enumerate()
                .all(|(i, char)| char == UNKNOWN || char == instruction[i % instruction.len()]);
        }

        let current = barcode[instruction.len()];
        instruction.push(current);
        if current == UNKNOWN {
            for color in COLORS {
                *instruction.last_mut().unwrap() = color;
                if has_match(barcode, instruction, len) {
                    return true;
                }
            }
        } else {
            if has_match(barcode, instruction, len) {
                return true;
            }
        }
        instruction.pop();
        false
    }

    for len in 1..=barcode.len() {
        if has_match(barcode, &mut Vec::new(), len) {
            return len as u32;
        }
    }
    panic!("no solution found")
}

/// Brute-force by length
fn find_shortest_instructions_2(barcode: &Vec<char>) -> u32 {
    for len in 1..=barcode.len() {
        // Example: if the instructions have length 3 then we can loop over the barcode, with step 3,
        // and check that every character is the same (or '?'):
        // e.g. r__?__r__b...
        //      ^  ^  ^  ^ stop - length-3 instructions cannot satisfy the barcode
        // Accumulator represents the char that is allowed, initially '?', meaning any color is allowed initially
        if (0..len).all(|index| {
            barcode
                .iter()
                .skip(index)
                .step_by(len)
                .try_fold(UNKNOWN, |current, &char| {
                    if current == UNKNOWN || char == current {
                        Some(char)
                    } else if char == UNKNOWN {
                        Some(current)
                    } else {
                        None
                    }
                })
                .is_some()
        }) {
            return len as u32;
        }
    }
    panic!("no solution found")
}

pub fn run(context: &mut Context) -> DayResult {
    // Shared parsing
    let barcodes = parse(context)?;
    if context.should_run_part1() {
        context.result(
            barcodes
                .iter()
                .map(|barcode| find_shortest_instructions(barcode))
                .reduce(u32::add)
                .unwrap(),
        )?;
    }

    // Part 2
    if context.should_run_part2() {
        context.result(find_shortest_instructions_2(&barcodes.concat()))?;
    }

    Ok(())
}
