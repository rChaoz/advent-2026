# Advent of Code 2026

In Rust. Contains a framework to allow easily implementing solutions.
Focuses on idiomatic Rust, including proper error handling: invalid inputs should never panic.

# Usage

To use as a framework, simply delete `src/days/day_*.rs` and replace with your own solutions.

First, provide the input data in `data/<day-number/`:
- `input.txt` - your custom input data
- `example.txt` - the example from the day page
- `example2.txt` - example from the day page for part 2 (optional, only if it differs)

Each day file should have the format:

```rust
use std::ops::Mul;
use crate::days::util::ContextUtils;
use crate::{Context, DayResult};
use itertools::Itertools;

pub const NAME: &str = "<Day Name>";

pub fn run(context: &mut Context) -> DayResult {
    // parsing...
    // utility functions are provided on context for parsing line-by-line and reporting errors

    // implementation...
    // part 1 result
    context.result(123)?;
    // when running in part 1 mode, the rest of the code is automatically skipped

    // implementation...
    // part 2 result
    context.result(456)?;

    Ok(())
}
```

Finally, update `src/days/mod.rs`'s last line to reflect the number of days implemented.
Run the app and follow the instructions to run the solution(s). You can run all days or a specific day; for a specific day you can also choose to run part 1 only.

**Note:** For days that use a separate part 2 example, use this pattern:

```rust
// Part 1
let mut data = parse(context, context.input_lines()?)?;
// implementation...
context.result(123)?;

// Part 2
if let Some(lines) = context.input_lines2()? {
    data = parse(context, lines)?;
}
// implementation...
context.result(456)?;
```

This allows you to parse the part 2 example when running on examples, skipping reparsing for full input mode.

## File structure

```
src/
  days/
    mod.rs     - module declaring all day submodules using a macro
    day_<n>.rs - day N solution
  (framework & main files)
data/
  <n>/
    input.txt
    example.txt
    [example2.txt]
```