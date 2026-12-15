# Advent of Code 2026

In Rust. Contains a framework to allow easily implementing solutions.
Focuses on idiomatic Rust, including proper error handling: invalid inputs should never panic.
Additionally, the solutions focus on readability and explainability.

## Running

Run the app and enter a day and mode when prompted:

- `5 e` runs day 5 on the example input(s), verifying expected results.
- `5 e1` runs only part 1 on all examples that apply, also verifying expected results.
- `5` or `5 f` runs day 5 on the full input; `5 f1` runs part 1 only.
- `all f` and `all e` run all days on the full/example inputs, respectively.

## Usage

To use as a framework, delete all `src/days/day_*.rs` files, and replace with your own solutions.
Update `src/days/mod.rs`'s last line to reflect the number of days implemented: start from 1, increment on every day file added.

Provide full input data in `data/<day>/input.txt`, when running output will be printed to console and final results will be written to `data/<day>/output.txt`.
These text files are already git-ignored.

Examples are already provided in `data/<day>/examples.yaml` - these contain example input(s), and the expected results for each part (compared as plain strings). As some example only run for part 1 or part 2, based on the example, your solution must only run the appropriate part. You should guard each part's computation with `context.should_run_part1()` or `context.should_run_part2()`. You may place code outside these guards to always run it, for example, input parsing.

A day file should look as follows:

```rust
use crate::{Context, DayResult};

pub const NAME: &str = "Dusty Shed";

pub fn run(context: &mut Context) -> DayResult {
    // Parse input as list of numbers
    let nums = context
        .input
        .lines()
        .enumerate()
        .map(|(index, line)| {
            line.parse::<i32>()
                .map_err(|err| context.err_invalid_input(index, 0, format!("not a number: {err}")))
        })
        .collect::<Result<Vec<i32>, _>>()?;

    // Part 1
    if context.should_run_part1() {
        // example - computing maximum
        context.result(nums.iter().max().unwrap())?;
    }

    // Part 2
    if context.should_run_part2() {
        // example - computing minimum
        context.result(nums.iter().min().unwrap())?;
    }

    Ok(())
}
```

> [!IMPORTANT]
> Always guard your code with `should_run_partX()`, as `context.result()` deduces which part's answer you are providing.
>
> For example, when running an example for part 2 only, `should_run_part1()` is `false`, and `should_run_part2()` is `true`.
> In this case, the framework expects `context.result()` to be called exactly once with part 2's answer.

## File structure

```text
src/
  days/
    mod.rs     - module declaring all day submodules using a macro
    day_<n>.rs - day N solution
  (framework & main files)
data/
  <n>/
    examples.yaml  - provided, contains example input and expected results, for testing
    input.txt      - add your own custom input
    output.txt     - generated on running
```
