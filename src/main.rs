use aoc_2026::RunType::{Examples, Full};
use aoc_2026::*;
use std::io;
use std::io::BufRead;
use std::process::exit;

fn run() -> Result<(), String> {
    println!("Advent of Code 2026: Rust");
    println!("Enter which day/part you would like to run, and in which mode (full/examples).");
    println!("- full mode - run using input/output files");
    println!("- examples mode - validate all applicable examples in data/<day>/examples.yaml");
    println!();
    println!("Format: [<day>] [<mode>]");
    println!("  day - day number (1-9), or \"all\" (default)");
    println!("  mode - one of: f/f1/f2, e/e1/e2 (defaults to f, only f/e allowed if day is \"all\"):");
    println!("    - f/f1/f2 - run day in full mode (only run part 1/part 2 for f1/f2)");
    println!("    - e/e1/e2 - run day on example data & validate outputs (only run part 1/part 2 for e1/e2)");

    let line = io::stdin()
        .lock()
        .lines()
        .next()
        .ok_or("Failed to read input: please run in interactive terminal")?
        .map_err(|err| format!("Failed to read input: {err}"))?;

    if line.trim().is_empty() {
        run_all(Full).map_err(|err| err.to_string())?;
        return Ok(());
    }

    let mut words = line.split_whitespace();

    let day = match words.next() {
        None | Some("all") => {
            return run_all(match words.next().unwrap_or("f") {
                "f" => Full,
                "e" => Examples,
                mode => {
                    return Err(format!("Invalid mode '{mode}' for all days, must be one of 'f', 'e'"));
                }
            })
            .map_err(|err| err.to_string());
        }
        Some(day) => day
            .parse::<u8>()
            .map_err(|err| format!("Invalid day - could not parse integer: {err}"))?,
    };

    let (part, run_type) = match words.next().unwrap_or("f") {
        "f" => (Part::Both, Full),
        "f1" => (Part::One, Full),
        "f2" => (Part::Two, Full),
        "e" => (Part::Both, Examples),
        "e1" => (Part::One, Examples),
        "e2" => (Part::Two, Examples),
        mode => {
            return Err(format!(
                "Invalid mode '{mode}' for single day, must be one of 'f', 'f1', 'f2', 'e', 'e1', 'e2'"
            ));
        }
    };

    run_single(day, part, run_type).map_err(|err| err.to_string())
}

fn main() {
    if let Err(msg) = run() {
        println!();
        eprintln!("Failed to run:");
        eprintln!("{}", msg);
        exit(1);
    }
}
