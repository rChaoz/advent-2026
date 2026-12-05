use crate::Part::{Both, One};
use crate::RunType::{Examples, Full};
use crate::days::DAYS;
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
    #[error("invalid input at line {line}:{column}: {message}\n\n{line_content}\n{indicator}", indicator = " ".repeat(*.column as usize) + "^")]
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
    InvalidResultCount { call_count: u8, part: Part },

    #[error("internal error: {self:?}")]
    IoError(String),

    #[error("internal error: {self:?}")]
    ImplementationFault(String),

    #[error("internal control flow: part one finished")]
    PartOneFinished,
}

pub struct Context<'a> {
    /// Problem input
    pub input: &'a str,
    /// Optional second example input, only populated in examples mode
    pub example2: Option<&'a str>,
    /// Whether running just part 1 or both parts
    pub part: Part,
    /// Whether running an example or the full input.
    /// Should generally not be used, unless the problem statement clearly differs between the two.
    pub run_type: RunType,

    day: &'a DayInfo,
    result_count: u8,
    output: &'a mut dyn Write,
}

#[derive(Debug, Error)]
pub enum RunError {
    #[error("Invalid day {day}: must be between 1 and {day_count}")]
    InvalidDay { day: u8, day_count: u8 },

    #[error("Execution error: {0}")]
    ExecutionError(#[source] DayError),

    #[error("Data error: {0}")]
    DataError(String),

    #[error(
        "Implementation fault: day function called context.result() {count} when running {expected}",
        count = if *.call_count == 1 {
            "once".to_owned()
        } else {
            format!("{} times", call_count)
        },
        expected = match .part {
            One => "part 1, expected one call",
            Both => "both parts, expected two calls",
        },
    )]
    InvalidResultCount { call_count: u8, part: Part },

    #[error("Implementation fault: {0}")]
    ImplementationFault(String),
}

impl From<DayError> for RunError {
    fn from(error: DayError) -> Self {
        match error.0 {
            DayErrorKind::InvalidResultCount { call_count, part } => Self::InvalidResultCount { call_count, part },
            DayErrorKind::IoError(error) => Self::DataError(error),
            DayErrorKind::ImplementationFault(message) => Self::ImplementationFault(message),
            DayErrorKind::PartOneFinished => panic!("part-one completion signal escaped the runner"),
            other => Self::ExecutionError(DayError(other)),
        }
    }
}

impl Context<'_> {
    /// Provide the final result, must be called twice by the day function (once for each part).
    /// In [part](self.part) one mode, propagate the first call with `?` to stop before part two runs.
    pub fn result<T: Display>(&mut self, result: T) -> Result<(), DayError> {
        self.result_count += 1;
        if self.result_count > 2 {
            return Err(DayError(DayErrorKind::InvalidResultCount {
                call_count: self.result_count,
                part: self.part,
            }));
        }
        // Avoid printing in case the PartOneFinished error is swallowed
        if self.part != One || self.result_count != 2 {
            writeln!(self.output, "Part {} result: {}", self.result_count, result)
                .map_err(|error| DayError(DayErrorKind::IoError(format!("could not write output: {error}"))))?;
        }
        if self.part == One && self.result_count == 1 {
            Err(DayError(DayErrorKind::PartOneFinished))
        } else {
            Ok(())
        }
    }

    /// Marks invalid input found at given 0-indexed line and column.
    ///
    /// Considers `self.input` to be the input, _except_ if `self.example2` is `Some`
    /// and `context.result()` has been called, allowing to report errors in the second example.
    pub fn err_invalid_input(&self, line: usize, column: usize, message: impl Into<String>) -> DayError {
        let input = if self.result_count > 0 {
            self.example2.unwrap_or(self.input)
        } else {
            self.input
        };
        let lines = input.lines().collect::<Vec<_>>();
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

/// Runs the solution for the given 1-indexed day number (1-12).
/// * `day` - day number (1-12)
/// * `part` - which part to run (1, 2 or both - 3)
/// * `run_type` - whether to run on the example code or full input
///
/// Returns `OK` if successful, a plain string error message if `day` is invalid (0 or out of range).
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
/// Stops if a day fails, meaning does not call [`Context.result()`](Context::result)
pub fn run_all(run_type: RunType) -> Result<(), RunError> {
    println!("\nRunning all days\n\n");
    for (day, day_info) in DAYS.iter().enumerate() {
        let day = (day + 1) as u8;
        println!("# Day {}: {}", day, day_info.name);
        run_day(day, day_info, Both, run_type)?;
    }
    Ok(())
}

fn run_day(day_num: u8, day: &DayInfo, part: Part, run_type: RunType) -> Result<(), RunError> {
    let path = Path::new("data").join(day_num.to_string());
    let example_path = path.join("example.txt");
    let example2_path = path.join("example2.txt");
    let input_path = path.join("input.txt");
    let input_path = match run_type {
        Examples => example_path,
        Full => input_path,
    };
    let input = read_input(&input_path)?;
    if input.trim().is_empty() {
        return Err(RunError::DataError(format!("input file {input_path:?} is blank")));
    }
    let example2 = match run_type {
        Examples => read_input_optional(&example2_path)?,
        Full => None,
    };
    if let Some(content) = &example2
        && content.trim().is_empty()
    {
        return Err(RunError::DataError(format!("input file {example2_path:?} is blank")));
    }

    let mut output: Box<dyn Write> = match run_type {
        Examples => Box::new(stdout()),
        Full => {
            let output_path = path.join("output.txt");
            let output_file = File::create(&output_path)
                .map_err(|err| RunError::DataError(format!("could not create output file {output_path:?}: {err}")))?;
            Box::new(TeeWriter::new(output_file, stdout()))
        }
    };
    let mut context = Context {
        input: &input,
        example2: example2.as_deref(),
        part,
        run_type,
        day,
        result_count: 0,
        output: &mut output,
    };

    match context.part {
        One => println!("## Running part 1"),
        Both => println!("## Running both parts"),
    }
    let time = Instant::now();
    let result = (context.day.run)(&mut context);
    // Marker error to prevent part 2 from running in part 1 mode, ignore it
    if let Err(DayError(DayErrorKind::PartOneFinished)) = result {
    } else {
        result?;
    }
    match context.part {
        One | Both if context.result_count == 0 || context.result_count > 2 => Err(RunError::InvalidResultCount {
            call_count: context.result_count,
            part: context.part,
        }),
        Both if context.result_count == 1 => Err(RunError::InvalidResultCount {
            call_count: context.result_count,
            part: context.part,
        }),
        _ => {
            println!("### done in {:?}\n", time.elapsed());
            Ok(())
        }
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
