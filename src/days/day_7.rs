use crate::{Context, DayError, DayResult};
use regex::Regex;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Formatter};
use std::hash::{Hash, Hasher};
use std::ops::{Add, Mul, Neg, Sub};
use std::sync::LazyLock;

pub const NAME: &str = "Lava Flows";

static PATTERN_EXACT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\w+) is at (\d{1,8}),(\d{1,8})$").unwrap());
static PATTERN_DELTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+) is ([+-]\d{1,8}),([+-]\d{1,8}) from (\w+)$").unwrap());
static PATTERN_BETWEEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap());

#[derive(Debug, Clone, Eq, PartialEq)]
struct Instruction<'a> {
    loc: &'a str,
    body: InstructionBody<'a>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum InstructionBody<'a> {
    Exact { x: i32, y: i32 },
    Delta { dx: i32, dy: i32, other: &'a str },
    Between { first: &'a str, second: &'a str },
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Equation<'a> {
    /// LHS: variables in the equation - pairs of variable name to coefficient
    vars: HashMap<&'a str, i32>,
    /// RHS: value
    value: (i32, i32),
}

impl Equation<'_> {
    fn simplify(&mut self) {
        let div = self.vars.iter().fold(
            largest_divisor(self.value.0.unsigned_abs(), self.value.1.unsigned_abs()),
            |acc, (&_, &c)| largest_divisor(acc, c.unsigned_abs()),
        ) as i32;
        self.value.0 /= div;
        self.value.1 /= div;
        for (_, c) in self.vars.iter_mut() {
            *c /= div;
        }
    }
}

impl<'a> Add for &Equation<'a> {
    type Output = Equation<'a>;

    fn add(self, rhs: Self) -> Self::Output {
        let mut vars = self.vars.clone();
        for (&var, &c) in &rhs.vars {
            match vars.entry(var) {
                Entry::Occupied(mut entry) => {
                    *entry.get_mut() += c;
                    if *entry.get() == 0 {
                        entry.remove();
                    }
                }
                Entry::Vacant(entry) => {
                    entry.insert(c);
                }
            }
        }
        Equation {
            vars,
            value: (self.value.0 + rhs.value.0, self.value.1 + rhs.value.1),
        }
    }
}

impl<'a> Sub for &Equation<'a> {
    type Output = Equation<'a>;

    fn sub(self, rhs: Self) -> Self::Output {
        self + &-rhs
    }
}

impl<'a> Mul<i32> for &Equation<'a> {
    type Output = Equation<'a>;

    fn mul(self, rhs: i32) -> Self::Output {
        if rhs == 0 {
            panic!("cannot multiply equation by zero");
        }
        Equation {
            vars: self.vars.iter().map(|(&var, &c)| (var, c * rhs)).collect(),
            value: (self.value.0 * rhs, self.value.1 * rhs),
        }
    }
}

impl<'a> Neg for &Equation<'a> {
    type Output = Equation<'a>;

    fn neg(self) -> Self::Output {
        self * -1
    }
}

impl<'a> From<Instruction<'a>> for Equation<'a> {
    fn from(value: Instruction<'a>) -> Self {
        match value.body {
            InstructionBody::Exact { x, y } => Equation {
                vars: HashMap::from([(value.loc, 1)]),
                value: (x, y),
            },
            InstructionBody::Delta { dx, dy, other } => Equation {
                vars: HashMap::from([(value.loc, 1), (other, -1)]),
                value: (dx, dy),
            },
            InstructionBody::Between { first, second } => Equation {
                vars: HashMap::from([(value.loc, 2), (first, -1), (second, -1)]),
                value: (0, 0),
            },
        }
    }
}

impl Display for Equation<'_> {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        for (index, (&var, &mul)) in self.vars.iter().enumerate() {
            if index != 0 {
                write!(f, " + ")?;
            }
            write!(f, "{}*{}", mul, var)?;
        }
        write!(f, " = {},{}", self.value.0, self.value.1)
    }
}

impl Hash for Equation<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
        for pair in &self.vars {
            pair.hash(state);
        }
    }
}

fn largest_divisor(a: u32, b: u32) -> u32 {
    let mut a = a;
    let mut b = b;
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

fn least_multiple(a: u32, b: u32) -> u32 {
    (a * b) / largest_divisor(a, b)
}

fn parse<'a>(context: &Context<'a>) -> Result<Vec<Instruction<'a>>, DayError> {
    context
        .input
        .lines()
        .enumerate()
        .map(|(i, line)| {
            if let Some(c) = PATTERN_EXACT.captures(line) {
                Ok(Instruction {
                    loc: c.get(1).unwrap().as_str(),
                    body: InstructionBody::Exact {
                        x: c[2].parse().unwrap(),
                        y: c[3].parse().unwrap(),
                    },
                })
            } else if let Some(c) = PATTERN_DELTA.captures(line) {
                Ok(Instruction {
                    loc: c.get(1).unwrap().as_str(),
                    body: InstructionBody::Delta {
                        dx: c[2].parse().unwrap(),
                        dy: c[3].parse().unwrap(),
                        other: c.get(4).unwrap().as_str(),
                    },
                })
            } else if let Some(c) = PATTERN_BETWEEN.captures(line) {
                Ok(Instruction {
                    loc: c.get(1).unwrap().as_str(),
                    body: InstructionBody::Between {
                        first: c.get(2).unwrap().as_str(),
                        second: c.get(3).unwrap().as_str(),
                    },
                })
            } else {
                Err(context.err_invalid_input(i, 0, "invalid instruction"))
            }
        })
        .collect()
}

/// Apply instructions simply: instructions like "X is between A and B" are only used to resolve X.
/// If a dependency variable like A  is unknown, its instruction "A is ..." is processed next.
///
/// BFS-like (non-recursive) approach.
fn apply_instructions(
    context: &Context,
    instructions: &Vec<Instruction>,
    target: &str,
) -> Result<(i32, i32), DayError> {
    let instructions_map = instructions.iter().map(|i| (i.loc, &i.body)).collect::<HashMap<_, _>>();
    let mut values: HashMap<&str, (i32, i32)> = HashMap::new();
    // Stack to resolve in order, set to avoid loops
    let mut stack = vec![target];
    let mut set: HashSet<&str> = HashSet::from_iter(stack.iter().copied());

    while !stack.is_empty() {
        let current = *stack.last().unwrap();
        if !values.contains_key(current) {
            match **instructions_map
                .get(current)
                .ok_or_else(|| context.err_generic(format!("no instruction found for {current}")))?
            {
                InstructionBody::Exact { x, y } => {
                    values.insert(current, (x, y));
                }
                InstructionBody::Delta { dx, dy, other } => {
                    if let Some((other_x, other_y)) = values.get(other) {
                        values.insert(current, (other_x + dx, other_y + dy));
                    } else if set.contains(other) {
                        return Err(context
                            .err_generic(format!("loop: need already unknown {other} while resolving {current}")));
                    } else {
                        set.insert(other);
                        stack.push(other);
                        continue;
                    }
                }
                InstructionBody::Between { first, second } => {
                    if let Some((x1, y1)) = values.get(first)
                        && let Some((x2, y2)) = values.get(second)
                    {
                        values.insert(current, ((x1 + x2) / 2, (y1 + y2) / 2));
                    } else if set.contains(first) || set.contains(second) {
                        return Err(context.err_generic(format!(
                            "loop: need already unknown {first}/{second} while resolving {current}"
                        )));
                    } else {
                        set.insert(first);
                        stack.push(first);
                        set.insert(second);
                        stack.push(second);
                        continue;
                    }
                }
            }
        }
        set.remove(current);
        stack.pop();
    }
    Ok(values[target])
}

// Convert the instructions to a system of equations and try to solve for `target`
fn solve_system(equations: Vec<Equation>, target: &str) -> Option<(i32, i32)> {
    // Map to quickly find equations by component variables
    let equations_map = {
        let mut map: HashMap<&str, Vec<&Equation>> = HashMap::new();
        for equation in &equations {
            for (var, _) in &equation.vars {
                map.entry(var).or_default().push(equation);
            }
        }
        map
    };

    fn solve<'a>(
        equations_map: &HashMap<&'a str, Vec<&'a Equation<'a>>>,
        used: &mut HashSet<&'a Equation<'a>>,
        eq: &Equation,
        target: &'a str,
    ) -> Option<(i32, i32)> {
        let mut vars = eq.vars.iter().filter(|&(&var, _)| var != target);
        if let Some((&var, &c1)) = vars.next() {
            // Find another equation to add/subtract to current to get rid of var
            equations_map.get(var).iter().copied().flatten().find_map(|&eq2| {
                if used.contains(eq2) {
                    return None;
                }
                let c2 = eq2.vars[var];
                let m = least_multiple(c1.unsigned_abs(), c2.unsigned_abs()) as i32;
                let mut new_eq = &(eq * (m / c1)) - &(eq2 * (m / c2));
                new_eq.simplify();
                used.insert(eq2);
                let result = solve(equations_map, used, &new_eq, target);
                used.remove(eq2);
                result
            })
        } else {
            Some((eq.value.0 / eq.vars[target], eq.value.1 / eq.vars[target]))
        }
    }

    equations_map
        .get(target)
        .iter()
        .copied()
        .flatten()
        .find_map(|&eq| solve(&equations_map, &mut HashSet::from([eq]), eq, target))
}

pub fn run(context: &mut Context) -> DayResult {
    let instructions = parse(context)?;

    // Part 1
    if context.should_run_part1() {
        let result = apply_instructions(context, &instructions, "SHOVEL")?;
        context.result(format!("{},{}", result.0, result.1))?;
    }

    // Part 2 - convert instructions to a system of equations
    if context.should_run_part2() {
        let result = solve_system(instructions.into_iter().map(Equation::from).collect(), "X")
            .ok_or_else(|| context.err_generic("no solution found"))?;
        context.result(format!("{},{}", result.0, result.1))?;
    }

    Ok(())
}
