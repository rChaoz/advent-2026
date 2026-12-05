use crate::{Context, DayError};

pub trait ContextUtils {
    /// Iterates over the `Context.input` lines, also yielding the line number,
    /// useful for reporting invalid input errors.
    ///
    /// Returns an error if the input is empty.
    fn input_lines(&self) -> Result<impl Iterator<Item = (u32, &str)>, DayError>;

    /// Iterates over the `Context.example2` lines if present, also yielding the line number,
    /// useful for reporting invalid input errors in the second example.
    ///
    /// Returns an error if `example2` is empty.
    fn input_lines2(&self) -> Result<Option<impl Iterator<Item = (u32, &str)>>, DayError>;
}

impl ContextUtils for Context<'_> {
    fn input_lines(&self) -> Result<impl Iterator<Item = (u32, &str)>, DayError> {
        lines(self, self.input)
    }

    fn input_lines2(&self) -> Result<Option<impl Iterator<Item = (u32, &str)>>, DayError> {
        if let Some(example2) = self.example2 {
            lines(self, example2).map(Some)
        } else {
            Ok(None)
        }
    }
}

fn lines<'a>(context: &Context, input: &'a str) -> Result<impl Iterator<Item = (u32, &'a str)>, DayError> {
    if input.is_empty() {
        Err(context.err_generic("input is empty".to_string()))
    } else {
        Ok(input.lines().enumerate().map(|(index, line)| (index as u32 + 1, line)))
    }
}