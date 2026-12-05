use crate::{Context, DayError};

pub trait ContextUtils {
    /// Iterates over the given text lines, also yielding the line number,
    /// useful for reporting invalid input errors in `examples2` input.
    ///
    /// Returns an error if the input is empty.
    fn lines<'a>(&self, input: &'a str) -> Result<impl Iterator<Item = (u32, &'a str)>, DayError>;

    /// Iterates over the `Context.input` lines, also yielding the line number,
    /// useful for reporting invalid input errors.
    ///
    /// Returns an error if the input is empty.
    fn input_lines(&self) -> Result<impl Iterator<Item = (u32, &str)>, DayError>;
}

impl ContextUtils for Context<'_> {
    fn lines<'a>(&self, input: &'a str) -> Result<impl Iterator<Item = (u32, &'a str)>, DayError> {
        if input.is_empty() {
            Err(self.err_generic("input is empty".to_string()))
        } else {
            Ok(input.lines().enumerate().map(|(index, line)| (index as u32 + 1, line)))
        }
    }

    fn input_lines(&self) -> Result<impl Iterator<Item = (u32, &str)>, DayError> {
        self.lines(self.input)
    }
}