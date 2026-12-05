use crate::Context;

pub trait ContextUtils {
    fn input_lines(&self) -> impl Iterator<Item = (u32, &str)>;
}

impl ContextUtils for Context<'_> {
    /// Iterates over the input lines, also yielding the line number, useful for reporting invalid input errors
    fn input_lines(&self) -> impl Iterator<Item = (u32, &str)> {
        self.input.lines().enumerate().map(|(index, line)| (index as u32 + 1, line))
    }
}