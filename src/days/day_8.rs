use crate::{Context, DayError, DayResult, debug_example};
use regex::Regex;
use std::cmp::{Ordering, min};
use std::sync::LazyLock;

pub const NAME: &str = "Word Pass";

static PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*Seed:\s+(\w+)\s+Password start:\s+(\d{1,5})\s+Password length:\s+(\d{1,5})\s*$").unwrap()
});

/// Part of the password, allows tracking down back to the original seed
#[derive(Debug)]
struct PasswordPart {
    start: usize,
    length: usize,
    target_start: Option<usize>,
}

fn parse<'a>(context: &Context<'a>) -> Result<(&'a str, usize, usize), DayError> {
    let captured = PATTERN
        .captures(context.input)
        .ok_or_else(|| context.err_invalid_input(0, 0, "input does not match expected format"))?;
    Ok((
        captured.get(1).unwrap().as_str(),
        captured[2].parse::<usize>().unwrap() - 1,
        captured[3].parse::<usize>().unwrap(),
    ))
}

/// Create the password following instructions
#[cfg_attr(not(debug_assertions), allow(unused))]
fn create_password(context: &Context, seed: &str, length: usize) -> String {
    let mut password = seed.to_owned();
    let mut n = 1;
    loop {
        if password.len() >= length {
            break password;
        }
        for char in password
            .chars()
            .skip(n - 1)
            .take(n)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            password.push(char);
        }
        debug_example!(context, "Step {n}: {password}");
        n += 1;
    }
}

/// Create the password _parts_ following instructions
fn create_password_parts(seed_length: usize, length: usize) -> Vec<PasswordPart> {
    let mut parts = vec![PasswordPart {
        start: 0,
        length: seed_length,
        target_start: None,
    }];
    let mut n = 1;
    loop {
        let last = parts.last().unwrap();
        if last.start + last.length >= length {
            break parts;
        }
        parts.push(PasswordPart {
            start: last.start + last.length,
            length: n,
            target_start: Some(n - 1),
        });
        n += 1;
    }
}

/// Resolve a part of the password by following `parts` back to the `seed`
fn resolve_password_segment(seed: &str, parts: &Vec<PasswordPart>, mut start: usize, mut length: usize) -> String {
    // Find the part(s) that contains the start index
    let mut index = parts
        .binary_search_by(|part| {
            if start < part.start {
                Ordering::Greater
            } else if start > part.start + part.length {
                Ordering::Less
            } else {
                Ordering::Equal
            }
        })
        .unwrap();

    // Resolve the parts recursively & concatenate them.
    //                           |---------| length
    //                        start
    //                           v         v       <- input
    // xxxABCDEFGHxxxxxxxxxxxxxHGFEDCBAxxxxxxxxx
    //    ^       ^      ->    ^       ^           <- original target & part
    // target_            part.start
    //  start                  |------|
    //    |------| < part.length ^
    let mut password = String::new();
    loop {
        let part = &parts[index];
        // Where start is relative to part's start
        // In `target`, this is reversed (becomes right-based rather than left-based)
        let start_index = start - part.start;
        // If `start + length` exceeds the part, we reduce actual length, rest will be processed with next part
        let actual_length = min(length, part.length - start_index);
        if let Some(target_start) = part.target_start {
            password.push_str(
                &resolve_password_segment(
                    seed,
                    parts,
                    target_start + part.length - start_index - actual_length,
                    actual_length,
                )
                .chars()
                .rev()
                .collect::<String>(),
            );
        } else {
            password.push_str(&seed[start_index..start_index + actual_length]);
        }
        // If the part was exceeded, continue with next part for what's remaining of the `start -> start + length` segment
        if length == actual_length {
            break;
        }
        index += 1;
        start += actual_length;
        length -= actual_length;
    }

    password
}

pub fn run(context: &mut Context) -> DayResult {
    let (seed, start, length) = parse(context)?;

    // Part 1
    if context.should_run_part1() {
        let password = create_password(context, seed, start + length);
        context.result(&password[start..start + length])?;
    }

    // Part 2
    if context.should_run_part2() {
        let start = start + 100000000000000;
        let parts = create_password_parts(seed.len(), start + length);
        let password = resolve_password_segment(seed, &parts, start, length);
        context.result(password)?;
    }

    Ok(())
}
