use crate::{Context, DayError, DayResult};
use displaythis::Display;
use std::collections::HashSet;
use std::ops::Add;
use std::str::FromStr;

pub const NAME: &str = "Rhythmic Factory";

#[derive(Debug, Copy, Clone, Eq, PartialEq, Display)]
enum Button {
    /// `[A]`
    #[display("[{0}]")]
    Append(u32),
    /// `[*A]`
    #[display("[*{0}]")]
    Multiply(u32),
    /// `[/A]`
    #[display("[/{0}]")]
    Divide(u32),
    /// `[A->B]`
    #[display("[{from}->{to}]")]
    Replace { from: u32, to: u32 },
    /// `[oct]`
    #[display("[oct]")]
    TransformOctal,
    /// `[bksp]`
    #[display("[bksp]")]
    Backspace,
}

impl Button {
    fn press(&self, value: u32) -> u32 {
        match self {
            &Button::Append(digit) => value * 10 + digit,
            &Button::Multiply(digit) => value * digit,
            &Button::Divide(digit) => value / digit,
            &Button::Replace { from, to } => {
                let from = char::from_digit(from, 10).unwrap();
                let to = char::from_digit(to, 10).unwrap();
                value
                    .to_string()
                    .chars()
                    .map(|c| if c == from { to } else { c }.to_digit(10).unwrap())
                    .reduce(|acc, digit| acc * 10 + digit)
                    .unwrap()
            }
            Button::TransformOctal => format!("{value:o}").parse::<u32>().unwrap(),
            Button::Backspace => value / 10,
        }
    }
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !s.starts_with('[') || !s.ends_with(']') {
            return Err(());
        }
        let s = &s[1..s.len() - 1];
        if s == "oct" {
            Ok(Button::TransformOctal)
        } else if s == "bksp" {
            Ok(Button::Backspace)
        } else if s.len() == 1
            && let Ok(digit) = s.parse::<u32>()
        {
            Ok(Button::Append(digit))
        } else if s.len() == 2
            && &s[0..1] == "*"
            && let Ok(digit) = s[1..2].parse::<u32>()
        {
            Ok(Button::Multiply(digit))
        } else if s.len() == 2
            && &s[0..1] == "/"
            && let Ok(digit) = s[1..2].parse::<u32>()
        {
            Ok(Button::Divide(digit))
        } else if s.len() == 4
            && &s[1..3] == "->"
            && let Ok(from) = s[0..1].parse::<u32>()
            && let Ok(to) = s[3..4].parse::<u32>()
        {
            Ok(Button::Replace { from, to })
        } else {
            Err(())
        }
    }
}

fn parse(context: &Context) -> Result<Vec<Button>, DayError> {
    let mut lines = context.input.lines();
    let line = lines.next().unwrap();
    if lines.next().is_some() {
        Err(context.err_invalid_input(1, 0, "expected single line of input"))
    } else {
        let start = line.as_ptr() as usize;
        line.split_ascii_whitespace()
            .map(|word| {
                word.parse()
                    .map_err(|_| context.err_invalid_input(0, word.as_ptr() as usize - start, "unknown button"))
            })
            .collect()
    }
}

fn result<'a>(context: &mut Context, collection: impl IntoIterator<Item = &'a u32>) -> DayResult {
    context.result(collection.into_iter().copied().reduce(u32::add).unwrap())
}

// Part 1
fn solve_n_presses(acc: &mut HashSet<u32>, buttons: &[Button], value: u32, presses: u32) {
    acc.insert(value);
    if presses == 0 {
        return;
    }
    for button in buttons {
        solve_n_presses(acc, buttons, button.press(value), presses - 1);
    }
}

// Part 2
fn solve_max_value(acc: &mut HashSet<u32>, buttons: &[Button], value: u32, max_value: u32) {
    if value > max_value || !acc.insert(value) {
        return;
    }
    for button in buttons {
        solve_max_value(acc, buttons, button.press(value), max_value);
    }
}

pub fn run(context: &mut Context) -> DayResult {
    // Part 1
    let buttons = parse(context)?;
    if context.should_run_part1() {
        let mut nums: HashSet<u32> = HashSet::new();
        solve_n_presses(&mut nums, &buttons, 0, 3);
        result(context, &nums)?;
    }

    // Part 2
    if context.should_run_part2() {
        let mut nums: HashSet<u32> = HashSet::new();
        solve_max_value(&mut nums, &buttons, 0, 9999);
        result(context, &nums)?;
    }

    Ok(())
}
