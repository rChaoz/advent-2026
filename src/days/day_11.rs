use crate::{Context, DayError, DayResult};
use displaythis::Display;
use regex::{Match, Regex};
use std::cmp::{max, min};
use std::fmt::{Display, Formatter};
use std::sync::LazyLock;

pub const NAME: &str = "Sprawling Warehouse";

// Group 1: value if Add operation
// Group 2: value if SubtractFrom operation
// Group 3: condition operator if condition is present
// Group 4: condition value if condition is present
static REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^acc = (?:acc \+ (-?\d+)|(-?\d+) - acc)(?: if acc ([<>]) (-?\d+))?$").unwrap());

#[derive(Debug)]
struct Instruction {
    typ: InstructionType,
    value: i64,
    condition: Option<InstructionCondition>,
}

#[derive(Debug, Copy, Clone)]
enum InstructionType {
    Add,
    SubtractFrom,
}

#[derive(Debug, Copy, Clone, Display)]
#[display("if acc {operator} {value}")]
struct InstructionCondition {
    operator: ConditionOperator,
    value: i64,
}

#[derive(Debug, Copy, Clone, Display)]
enum ConditionOperator {
    #[display(">")]
    GreaterThan,
    #[display("<")]
    LessThan,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        match self.typ {
            // acc2 = acc1 + value
            InstructionType::Add => acc + self.value,
            // acc2 = value - acc1
            InstructionType::SubtractFrom => self.value - acc,
        }
    }

    fn apply_reverse(&self, acc: i64) -> i64 {
        match self.typ {
            // acc2 = acc1 + value => acc1 = acc2 - value
            InstructionType::Add => acc - self.value,
            // acc2 = value - acc1 => acc1 = value - acc2 (same operation)
            InstructionType::SubtractFrom => self.value - acc,
        }
    }
}

impl InstructionCondition {
    fn applies(&self, acc: i64) -> bool {
        match self.operator {
            ConditionOperator::GreaterThan => acc > self.value,
            ConditionOperator::LessThan => acc < self.value,
        }
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "acc = ")?;
        match self.typ {
            InstructionType::Add => write!(f, "acc + {}", self.value)?,
            InstructionType::SubtractFrom => write!(f, "{} - acc", self.value)?,
        };
        if let Some(cond) = &self.condition {
            write!(f, " {}", cond)
        } else {
            Ok(())
        }
    }
}

fn parse(context: &Context) -> Result<Vec<Instruction>, DayError> {
    context
        .input
        .lines()
        .enumerate()
        .map(|(index, line)| {
            let col = |s: &str| s.as_ptr() as usize - line.as_ptr() as usize;
            let num = |m: Match| {
                m.as_str()
                    .parse()
                    .map_err(|e| context.err_invalid_input(index, col(m.as_str()), format!("invalid number: {e}")))
            };

            let groups = REGEX
                .captures(line)
                .ok_or_else(|| context.err_invalid_input(index, 0, "invalid instruction"))?;

            let condition = if let Some(operator) = groups.get(3)
                && let Some(value) = groups.get(4)
            {
                Some(InstructionCondition {
                    operator: match operator.as_str() {
                        ">" => ConditionOperator::GreaterThan,
                        "<" => ConditionOperator::LessThan,
                        _ => return Err(context.err_invalid_input(index, col(operator.as_str()), "invalid operator")),
                    },
                    value: value
                        .as_str()
                        .parse()
                        .map_err(|_| context.err_invalid_input(index, col(value.as_str()), "invalid value"))?,
                })
            } else {
                None
            };
            if let Some(m) = groups.get(1) {
                Ok(Instruction {
                    typ: InstructionType::Add,
                    value: num(m)?,
                    condition,
                })
            } else {
                Ok(Instruction {
                    typ: InstructionType::SubtractFrom,
                    value: num(groups.get(2).unwrap())?,
                    condition,
                })
            }
        })
        .collect()
}

fn execute(start: i64, instructions: &[Instruction]) -> i64 {
    instructions.iter().fold(start, |acc, instruction| {
        if let Some(cond) = instruction.condition
            && !cond.applies(acc)
        {
            acc
        } else {
            instruction.apply(acc)
        }
    })
}

// Run values through the instructions in reverse
// Instead of working with values directly, which is impossible as there's 10^14+ values, work with ranges
// All instructions are linear so we can just apply them in reverse to the range ends
fn reverse_execute_count(target: i64, instructions: &[Instruction]) -> u64 {
    instructions
        .iter()
        .rev()
        .fold(Vec::from([(target - 1, target + 1)]), |intervals, instruction| {
            let mut next = Vec::new();
            if let Some(cond) = instruction.condition {
                // Case 1 - condition does not apply.
                // Keep the interval part outside the condition
                next.extend(intervals.iter().filter_map(|&(start, end)| {
                    let int = match cond.operator {
                        ConditionOperator::GreaterThan => (start, min(end, cond.value + 1)),
                        ConditionOperator::LessThan => (max(start, cond.value - 1), end),
                    };
                    if int.1 - int.0 <= 1 { None } else { Some(int) }
                }));
                // Case 2 - condition applies.
                // Apply the inverse instruction, then keep the part of the interval that respects the condition
                next.extend(intervals.iter().filter_map(|&(mut start, mut end)| {
                    start = instruction.apply_reverse(start);
                    end = instruction.apply_reverse(end);
                    if start > end {
                        std::mem::swap(&mut start, &mut end);
                    }
                    let int = match cond.operator {
                        ConditionOperator::GreaterThan => (max(start, cond.value), end),
                        ConditionOperator::LessThan => (start, min(end, cond.value)),
                    };
                    if int.1 - int.0 <= 1 { None } else { Some(int) }
                }));
            } else {
                // Apply unconditionally on all intervals
                next.extend(intervals.into_iter().filter_map(|(mut start, mut end)| {
                    start = instruction.apply_reverse(start);
                    end = instruction.apply_reverse(end);
                    if start > end {
                        std::mem::swap(&mut start, &mut end);
                    }
                    if end - start <= 1 { None } else { Some((start, end)) }
                }))
            }

            // Sort & merge all intervals
            // E.g. (0, 3) and (1, 5) become (0, 5)
            next.sort_by_key(|&(start, _)| start);
            let mut merged = Vec::new();
            let Some(mut current) = next.get(0).copied() else {
                return next;
            };
            for &interval in next.iter().skip(1) {
                if interval.0 < current.1 {
                    current.1 = max(current.1, interval.1);
                } else {
                    merged.push(current);
                    current = interval;
                }
            }
            merged.push(current);
            next = merged;
            next
        })
        .into_iter()
        .fold(0, |acc, (start, end)| acc + (end - start - 1) as u64)
}

pub fn run(context: &mut Context) -> DayResult {
    let instructions = parse(context)?;

    if context.should_run_part1() {
        context.result(execute(2026, &instructions))?;
    }

    if context.should_run_part2() {
        context.result(reverse_execute_count(2026, &instructions))?;
    }

    Ok(())
}
