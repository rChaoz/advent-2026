use crate::days::DAYS;
use crate::examples::{Example, parse_examples};
use io_tee::TeeWriter;
use std::fmt::{Debug, Display};
use std::fs::File;
use std::io::{Read, Write, stdout};
use std::path::Path;
use std::time::Instant;
use thiserror::Error;

pub type DayRun = fn(input: &mut Context) -> DayResult;
pub type DayResult = Result<(), DayError>;

#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum RunType {
    Examples,
    Full,
}

#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum Part {
    One,
    Two,
    Both,
}

pub struct DayInfo {
    /// Name of the day, e.g. "Secret Entrance" for Day 1
    pub name: &'static str,
    /// Day solution, use `result()` to output the final result
    pub run: DayRun,
}

#[derive(Debug, Error)]
#[error(transparent)]
pub struct DayError(DayErrorKind);

#[derive(Debug, Error)]
enum DayErrorKind {
    #[error("invalid input at line {line}:{column}: {message}\n\n{line_content}\n{indicator}", indicator = " ".repeat(*.column as usize) + "^"
    )]
    InvalidInput {
        line: usize,
        column: usize,
        message: String,
        line_content: String,
    },

    #[error("{0}")]
    GenericError(String),

    // Mapped directly to RunError, display not used
    #[error("internal error: {self:?}")]
    InvalidResultCount { call_count: u32, part: Part },

    #[error("internal error: {self:?}")]
    IoError(String),

    #[error("internal error: {self:?}")]
    ImplementationFault(String),
}

pub struct Context<'a> {
    /// Problem input
    pub input: &'a str,
    /// Which part(s) are running; prefer `should_run_partX()` rather than checking this directly
    pub part: Part,
    /// Whether running an example or the full input.
    /// Should generally not be used, unless the problem statement clearly differs between the two.
    pub run_type: RunType,

    day: &'a DayInfo,
    result_count: u32,
    expected_results: [Option<&'a str>; 2],
    correct: bool,
    output: &'a mut dyn Write,
}

#[derive(Debug, Error)]
pub enum RunError {
    #[error("Invalid day {day}: must be between 1 and {day_count}")]
    InvalidDay { day: u8, day_count: u8 },

    #[error("Execution error: {0}")]
    ExecutionError(#[source] DayError),

    #[error("No examples apply to {}", match .0 {
        Part::One => "part 1",
        Part::Two => "part 2",
        Part::Both => "both parts",
    })]
    NoExamples(Part),

    #[error("Wrong answer(s) for examples")]
    IncorrectResult,

    #[error("Data error: {0}")]
    DataError(String),

    #[error(
        "Implementation fault: day function called context.result() {call_count} times when running {expected}",
        expected = match .part {
            Part::One => "part 1",
            Part::Two => "part 2",
            Part::Both => "both parts",
        },
    )]
    InvalidResultCount { call_count: u32, part: Part },

    #[error("Implementation fault: {0}")]
    ImplementationFault(String),
}

impl From<DayError> for RunError {
    fn from(error: DayError) -> Self {
        match error.0 {
            DayErrorKind::InvalidResultCount { call_count, part } => Self::InvalidResultCount { call_count, part },
            DayErrorKind::IoError(error) => Self::DataError(error),
            DayErrorKind::ImplementationFault(message) => Self::ImplementationFault(message),
            other => Self::ExecutionError(DayError(other)),
        }
    }
}

impl Context<'_> {
    /// Guard for running part 1 solution; returns `false` when running a part 2-only example
    pub fn should_run_part1(&self) -> bool {
        matches!(self.part, Part::One | Part::Both)
    }

    /// Guard for running part 2 solution; returns `false` when running a part 1-only example
    pub fn should_run_part2(&self) -> bool {
        matches!(self.part, Part::Two | Part::Both)
    }

    /// Provide the final result for the current part. Calls to this method should be made only once per part and guarded by
    /// [`if context.should_run_part1()`](Context::should_run_part1) or [`if context.should_run_part2()`](Context::should_run_part2).
    pub fn result<T: Display>(&mut self, result: T) -> Result<(), DayError> {
        fn to_day_err(error: std::io::Error) -> DayError {
            DayError(DayErrorKind::IoError(format!("could not write output: {error}")))
        }

        self.result_count += 1;
        let index = match self.part {
            Part::One => {
                if self.result_count > 1 {
                    Err(())
                } else {
                    Ok(0)
                }
            }
            Part::Two => {
                if self.result_count > 1 {
                    Err(())
                } else {
                    Ok(1)
                }
            }
            Part::Both => {
                if self.result_count > 2 {
                    Err(())
                } else {
                    Ok(self.result_count as usize - 1)
                }
            }
        }
        .map_err(|_| {
            DayError(DayErrorKind::InvalidResultCount {
                call_count: self.result_count,
                part: self.part,
            })
        })?;

        let result = result.to_string();
        write!(self.output, "Part {} result: {result}", index + 1).map_err(to_day_err)?;
        if self.run_type == RunType::Examples {
            if let Some(expected) = self.expected_results[index]
                && result != expected
            {
                self.correct = false;
                write!(self.output, " - incorrect, should be {expected}").map_err(to_day_err)?;
            } else {
                write!(self.output, " - correct!").map_err(to_day_err)?;
            }
        }
        writeln!(self.output).map_err(to_day_err)?;
        Ok(())
    }

    /// Marks invalid input found at given 0-indexed line and column.
    pub fn err_invalid_input(&self, line: usize, column: usize, message: impl Into<String>) -> DayError {
        let lines = self.input.lines().collect::<Vec<_>>();
        if line >= lines.len() {
            return DayError(DayErrorKind::ImplementationFault(format!(
                "context.err_invalid_input() called with line {line} out of bounds: must be between 0 and {}",
                lines.len() - 1
            )));
        }
        let line_content = lines[line];
        if column > line_content.len() {
            return DayError(DayErrorKind::ImplementationFault(format!(
                "context.err_invalid_input() called with column {column} out of bounds for line {line}: must be between 0 and {}",
                line_content.len()
            )));
        }
        DayError(DayErrorKind::InvalidInput {
            line,
            column,
            message: message.into(),
            line_content: line_content.to_string(),
        })
    }

    /// Reports a generic error, stopping execution with a message
    pub fn err_generic(&self, message: impl Into<String>) -> DayError {
        DayError(DayErrorKind::GenericError(message.into()))
    }
}

/// Runs the solution for the given 1-indexed day number.
/// * `day` - day number from 1 through the number of registered days
/// * `part` - which part to run (1, 2 or both)
/// * `run_type` - whether to run on the example code or full input
///
/// Returns `Ok` if successful, or an error if `day` is invalid or execution fails.
pub fn run_single(day: u8, part: Part, run_type: RunType) -> Result<(), RunError> {
    if day != 0
        && let Some(day_info) = DAYS.get(day as usize - 1)
    {
        println!("\nRunning single day {}: {}\n\n", day, day_info.name);
        run_day(day, day_info, part, run_type)
    } else {
        Err(RunError::InvalidDay {
            day,
            day_count: DAYS.len() as u8,
        })
    }
}

/// Runs the solution for all days.
/// * `run_type` - whether to run on the example code or full input
///
/// Stops at the first failing day.
pub fn run_all(run_type: RunType) -> Result<(), RunError> {
    println!("\nRunning all days\n\n");
    for (day, day_info) in DAYS.iter().enumerate() {
        let day = (day + 1) as u8;
        println!("# Day {}: {}", day, day_info.name);
        run_day(day, day_info, Part::Both, run_type)?;
    }
    Ok(())
}

fn run_day(day_num: u8, day: &DayInfo, part: Part, run_type: RunType) -> Result<(), RunError> {
    let path = Path::new("data").join(day_num.to_string());
    let time = Instant::now();
    let mut stdout = stdout();
    match run_type {
        RunType::Examples => {
            let yaml_path = path.join("examples.yaml");
            let examples = parse_examples(&read_input(&yaml_path)?)?;
            println!("## Running examples");

            let mut ran = false;
            let mut correct = true;
            for (index, example) in examples.into_iter().enumerate() {
                // If part is both but example only works for part 1/2, we should only run that part
                let actual_part = match part {
                    Part::One if example.part1.is_some() => Part::One,
                    Part::Two if example.part2.is_some() => Part::Two,
                    Part::Both => {
                        if example.part1.is_some() && example.part2.is_some() {
                            Part::Both
                        } else if example.part1.is_some() {
                            Part::One
                        } else if example.part2.is_some() {
                            Part::Two
                        } else {
                            continue;
                        }
                    }
                    _ => continue,
                };
                println!(
                    "### Example {}{}",
                    index + 1,
                    if part == actual_part {
                        ""
                    } else {
                        match actual_part {
                            Part::One => " - part 1",
                            Part::Two => " - part 2",
                            Part::Both => unreachable!(),
                        }
                    }
                );
                ran = true;
                correct &= execute_day(
                    day,
                    &example.input,
                    &format!("examples.yaml - example {}", index + 1),
                    actual_part,
                    Some(&example),
                    &mut stdout,
                )?;
            }

            if !ran {
                return Err(RunError::NoExamples(part));
            } else if !correct {
                return Err(RunError::IncorrectResult);
            }
        }

        RunType::Full => {
            let input_path = path.join("input.txt");
            let input = read_input(&input_path)?;
            if input.trim().is_empty() {
                return Err(RunError::DataError(format!("input file {input_path:?} is blank")));
            }
            let output_path = path.join("output.txt");
            let output_file = File::create(&output_path)
                .map_err(|err| RunError::DataError(format!("could not create output file {output_path:?}: {err}")))?;
            let mut output = TeeWriter::new(output_file, stdout);
            match part {
                Part::One => println!("## Running part 1"),
                Part::Two => println!("## Running part 2"),
                Part::Both => println!("## Running both parts"),
            }

            execute_day(day, &input, "input.txt", part, None, &mut output)?;
        }
    }
    println!("### done in {:?}\n", time.elapsed());
    Ok(())
}

fn execute_day(
    day: &DayInfo,
    input: &str,
    input_source: &str,
    part: Part,
    example: Option<&Example>,
    output: &mut dyn Write,
) -> Result<bool, RunError> {
    if input.trim().is_empty() {
        return Err(RunError::DataError(format!(
            "input must not be blank in {input_source}"
        )));
    }
    let mut context = Context {
        input,
        part,
        run_type: match example {
            Some(_) => RunType::Examples,
            None => RunType::Full,
        },
        day,
        result_count: 0,
        expected_results: match example {
            Some(e) => [e.part1.as_deref(), e.part2.as_deref()],
            None => [None, None],
        },
        correct: true,
        output,
    };

    (context.day.run)(&mut context)?;

    if context.result_count
        != match part {
            Part::One | Part::Two => 1,
            Part::Both => 2,
        }
    {
        Err(RunError::InvalidResultCount {
            call_count: context.result_count,
            part,
        })
    } else {
        Ok(context.correct)
    }
}

fn read_input_optional(path: &Path) -> Result<Option<String>, RunError> {
    let mut input = String::new();
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(RunError::DataError(format!("could not open file {path:?}: {err}"))),
    };
    file.read_to_string(&mut input)
        .map_err(|err| RunError::DataError(format!("could not read file {path:?}: {err}")))?;
    Ok(Some(input))
}

fn read_input(path: &Path) -> Result<String, RunError> {
    read_input_optional(path)?.ok_or_else(|| RunError::DataError(format!("file {path:?} was not found")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    fn execute(run: DayRun, input: &str, part: Part, example: Option<&Example>) -> (Result<bool, RunError>, String) {
        let day = DayInfo { name: "test", run };
        let mut output = Vec::new();
        let result = execute_day(&day, input, "test", part, example, &mut output);
        (result, String::from_utf8(output).unwrap())
    }

    #[test]
    fn runs_and_checks_example_results() {
        fn day(context: &mut Context) -> DayResult {
            if context.should_run_part1() {
                context.result("one")?;
            }
            if context.should_run_part2() {
                context.result("two")?;
            }
            Ok(())
        }

        let both = Example {
            input: "input".to_owned(),
            part1: Some("one".to_owned()),
            part2: Some("two".to_owned()),
        };
        let (result, output) = execute(day, "input", Part::Both, Some(&both));
        assert!(result.unwrap());
        assert_eq!(output, "Part 1 result: one - correct!\nPart 2 result: two - correct!\n");

        let part2 = Example {
            input: "input".to_owned(),
            part1: None,
            part2: Some("three".to_owned()),
        };
        let (result, output) = execute(day, "input", Part::Two, Some(&part2));
        assert!(!result.unwrap());
        assert_eq!(output, "Part 2 result: two - incorrect, should be three\n");
    }

    #[test]
    fn checks_result_counts() {
        fn no_results(_: &mut Context) -> DayResult {
            Ok(())
        }

        fn too_many_results(context: &mut Context) -> DayResult {
            context.result("one")?;
            context.result("two")?;
            context.result("three")
        }

        assert_matches!(
            execute(no_results, "input", Part::One, None).0,
            Err(RunError::InvalidResultCount { call_count: 0, .. })
        );
        assert_matches!(
            execute(too_many_results, "input", Part::Both, None).0,
            Err(RunError::InvalidResultCount { call_count: 3, .. })
        );
    }

    #[test]
    fn checks_input_not_blank() {
        fn day(_: &mut Context) -> DayResult {
            unreachable!();
        }

        assert_matches!(execute(day, " \n", Part::One, None).0, Err(RunError::DataError(_)));
    }

    #[test]
    fn handles_day_errors() {
        fn err_generic(context: &mut Context) -> DayResult {
            Err(context.err_generic("failed"))
        }

        fn err_invalid_input(context: &mut Context) -> DayResult {
            Err(context.err_invalid_input(1, 5, ":("))
        }

        assert_matches!(
            execute(err_generic, "line 1\nline 2 !!!", Part::One, None).0,
            Err(RunError::ExecutionError(DayError(DayErrorKind::GenericError(_))))
        );

        assert_matches!(
            execute(err_invalid_input, "line 1\nline 2 !!!", Part::One, None).0,
            Err(RunError::ExecutionError(DayError(DayErrorKind::InvalidInput { line: 1, column: 5, message, line_content })))
            if message == ":(" && line_content == "line 2 !!!"
        );
    }
}
