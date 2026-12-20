use crate::{Context, DayError, DayResult};
use displaythis::Display;
use regex::{Match, Regex};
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
        if let Some(cond) = instruction.condition {
            if !match cond.operator {
                ConditionOperator::GreaterThan => acc > cond.value,
                ConditionOperator::LessThan => acc < cond.value,
            } {
                return acc;
            }
        }
        match instruction.typ {
            InstructionType::Add => acc + instruction.value,
            InstructionType::SubtractFrom => instruction.value - acc,
        }
    })
}

pub fn run(context: &mut Context) -> DayResult {
    let instructions = parse(context)?;

    if context.should_run_part1() {
        context.result(execute(2026, &instructions))?;
    }

    Ok(())
}
