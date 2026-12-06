use std::fmt;

pub const EXERCISE_COUNT: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Ripasso,
    Allenamento,
    Sfida,
}

impl Difficulty {
    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Ripasso => "Ripasso",
            Difficulty::Allenamento => "Allenamento",
            Difficulty::Sfida => "Sfida",
        }
    }

    pub fn exercise_indices(self) -> &'static [usize] {
        match self {
            Difficulty::Ripasso => &[0, 1, 2, 3, 4, 5],
            Difficulty::Allenamento => &[6, 7, 8, 9, 10, 11],
            Difficulty::Sfida => &[12, 13, 14, 15, 16, 17],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinearExpr {
    pub x: i64,
    pub constant: i64,
}

impl LinearExpr {
    pub const fn new(x: i64, constant: i64) -> Self {
        Self { x, constant }
    }
}

impl fmt::Display for LinearExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let x_part = match self.x {
            0 => None,
            1 => Some("x".to_string()),
            -1 => Some("-x".to_string()),
            coefficient => Some(format!("{coefficient}x")),
        };

        match (x_part, self.constant) {
            (None, constant) => write!(formatter, "{constant}"),
            (Some(x), 0) => write!(formatter, "{x}"),
            (Some(x), constant) if constant > 0 => write!(formatter, "{x} + {constant}"),
            (Some(x), constant) => write!(formatter, "{x} - {}", constant.abs()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Equation {
    pub left: LinearExpr,
    pub right: LinearExpr,
}

impl Equation {
    pub const fn new(a: i64, b: i64, c: i64, d: i64) -> Self {
        Self {
            left: LinearExpr::new(a, b),
            right: LinearExpr::new(c, d),
        }
    }

    pub fn solution(self) -> Option<i64> {
        if self.left == LinearExpr::new(1, 0) && self.right.x == 0 {
            Some(self.right.constant)
        } else if self.right == LinearExpr::new(1, 0) && self.left.x == 0 {
            Some(self.left.constant)
        } else {
            None
        }
    }

    pub fn apply(self, operation: Operation) -> Result<Self, MathError> {
        match operation {
            Operation::AddConstant(value) => Ok(Self {
                left: LinearExpr {
                    x: self.left.x,
                    constant: self
                        .left
                        .constant
                        .checked_add(value)
                        .ok_or(MathError::Overflow)?,
                },
                right: LinearExpr {
                    x: self.right.x,
                    constant: self
                        .right
                        .constant
                        .checked_add(value)
                        .ok_or(MathError::Overflow)?,
                },
            }),
            Operation::AddX(value) => Ok(Self {
                left: LinearExpr {
                    x: self.left.x.checked_add(value).ok_or(MathError::Overflow)?,
                    constant: self.left.constant,
                },
                right: LinearExpr {
                    x: self.right.x.checked_add(value).ok_or(MathError::Overflow)?,
                    constant: self.right.constant,
                },
            }),
            Operation::ChangeSigns => self.multiply_by_minus_one(),
            Operation::Divide(divisor) => {
                if divisor == 0 || divisor == 1 || divisor == -1 {
                    return Err(MathError::InvalidDivisor);
                }

                let values = [
                    self.left.x,
                    self.left.constant,
                    self.right.x,
                    self.right.constant,
                ];
                if values.iter().any(|value| value % divisor != 0) {
                    return Err(MathError::NonExactDivision);
                }

                Ok(Self {
                    left: LinearExpr::new(self.left.x / divisor, self.left.constant / divisor),
                    right: LinearExpr::new(self.right.x / divisor, self.right.constant / divisor),
                })
            }
        }
    }

    fn multiply_by_minus_one(self) -> Result<Self, MathError> {
        Ok(Self {
            left: LinearExpr::new(
                self.left.x.checked_neg().ok_or(MathError::Overflow)?,
                self.left
                    .constant
                    .checked_neg()
                    .ok_or(MathError::Overflow)?,
            ),
            right: LinearExpr::new(
                self.right.x.checked_neg().ok_or(MathError::Overflow)?,
                self.right
                    .constant
                    .checked_neg()
                    .ok_or(MathError::Overflow)?,
            ),
        })
    }
}

impl fmt::Display for Equation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} = {}", self.left, self.right)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    AddConstant(i64),
    AddX(i64),
    Divide(i64),
    ChangeSigns,
}

impl fmt::Display for Operation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Operation::AddConstant(value) if *value >= 0 => {
                write!(formatter, "+ {value} a entrambi i membri")
            }
            Operation::AddConstant(value) => {
                write!(formatter, "- {} a entrambi i membri", value.abs())
            }
            Operation::AddX(1) => write!(formatter, "+ x a entrambi i membri"),
            Operation::AddX(-1) => write!(formatter, "- x a entrambi i membri"),
            Operation::AddX(value) if *value >= 0 => {
                write!(formatter, "+ {value}x a entrambi i membri")
            }
            Operation::AddX(value) => {
                write!(formatter, "- {}x a entrambi i membri", value.abs())
            }
            Operation::Divide(divisor) => {
                write!(
                    formatter,
                    "dividi ogni termine di entrambi i membri per {divisor}"
                )
            }
            Operation::ChangeSigns => {
                write!(formatter, "moltiplica entrambi i membri per -1")
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathError {
    InvalidDivisor,
    NonExactDivision,
    Overflow,
}

impl MathError {
    pub fn message(self) -> &'static str {
        match self {
            MathError::InvalidDivisor => "Scegli un divisore intero maggiore di 1.",
            MathError::NonExactDivision => {
                "La divisione non e' esatta per tutti i termini. Prova un altro divisore."
            }
            MathError::Overflow => "I numeri sono diventati troppo grandi. Annulla o ricomincia.",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Exercise {
    pub difficulty: Difficulty,
    pub equation: Equation,
    pub expected_solution: i64,
}

const fn exercise(
    difficulty: Difficulty,
    a: i64,
    b: i64,
    c: i64,
    d: i64,
    expected_solution: i64,
) -> Exercise {
    Exercise {
        difficulty,
        equation: Equation::new(a, b, c, d),
        expected_solution,
    }
}

pub const EXERCISES: [Exercise; EXERCISE_COUNT] = [
    exercise(Difficulty::Ripasso, 2, 4, 0, 10, 3),
    exercise(Difficulty::Ripasso, 3, 2, 0, 14, 4),
    exercise(Difficulty::Ripasso, 4, -5, 0, 11, 4),
    exercise(Difficulty::Ripasso, 5, 7, 0, 32, 5),
    exercise(Difficulty::Ripasso, 6, -8, 0, 22, 5),
    exercise(Difficulty::Ripasso, 7, 3, 0, 52, 7),
    exercise(Difficulty::Allenamento, 3, 5, 1, 13, 4),
    exercise(Difficulty::Allenamento, 4, 3, 2, 15, 6),
    exercise(Difficulty::Allenamento, 5, -4, 2, 14, 6),
    exercise(Difficulty::Allenamento, 6, 7, 3, 25, 6),
    exercise(Difficulty::Allenamento, 7, -9, 3, 19, 7),
    exercise(Difficulty::Allenamento, 8, 5, 4, 29, 6),
    exercise(Difficulty::Sfida, 6, -11, 2, 17, 7),
    exercise(Difficulty::Sfida, 7, 8, 3, 32, 6),
    exercise(Difficulty::Sfida, 9, -14, 4, 11, 5),
    exercise(Difficulty::Sfida, 5, 12, 2, -3, -5),
    exercise(Difficulty::Sfida, 10, 6, 4, 36, 5),
    exercise(Difficulty::Sfida, 12, -18, 5, 10, 4),
];

/// Costruisce un percorso valido verso `x = numero` usando soltanto
/// trasformazioni equivalenti. Serve per i suggerimenti, non per giocare
/// automaticamente al posto della studentessa o dello studente.
pub fn solution_plan(mut equation: Equation) -> Option<Vec<Operation>> {
    let mut operations = Vec::new();

    if equation.solution().is_some() {
        return Some(operations);
    }

    if equation.left.constant != 0 {
        let operation = Operation::AddConstant(-equation.left.constant);
        equation = equation.apply(operation).ok()?;
        operations.push(operation);
    }

    if equation.right.x != 0 {
        let operation = Operation::AddX(-equation.right.x);
        equation = equation.apply(operation).ok()?;
        operations.push(operation);
    }

    if equation.left.x == 0 {
        return None;
    }

    if equation.left.x < 0 {
        equation = equation.apply(Operation::ChangeSigns).ok()?;
        operations.push(Operation::ChangeSigns);
    }

    if equation.left.x != 1 {
        let operation = Operation::Divide(equation.left.x);
        equation = equation.apply(operation).ok()?;
        operations.push(operation);
    }

    equation.solution().map(|_| operations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_linear_expressions_without_redundant_terms() {
        assert_eq!(LinearExpr::new(3, -2).to_string(), "3x - 2");
        assert_eq!(LinearExpr::new(1, 0).to_string(), "x");
        assert_eq!(LinearExpr::new(0, -4).to_string(), "-4");
        assert_eq!(LinearExpr::new(0, 0).to_string(), "0");
    }

    #[test]
    fn adding_a_constant_changes_both_sides() {
        let equation = Equation::new(3, 2, 0, 14);
        let transformed = equation.apply(Operation::AddConstant(-2)).unwrap();
        assert_eq!(transformed, Equation::new(3, 0, 0, 12));
    }

    #[test]
    fn adding_an_x_term_changes_both_sides() {
        let equation = Equation::new(5, 3, 2, 18);
        let transformed = equation.apply(Operation::AddX(-2)).unwrap();
        assert_eq!(transformed, Equation::new(3, 3, 0, 18));
    }

    #[test]
    fn division_must_be_exact_for_every_term() {
        let equation = Equation::new(3, 1, 0, 12);
        assert_eq!(
            equation.apply(Operation::Divide(3)),
            Err(MathError::NonExactDivision)
        );
        assert_eq!(
            equation.apply(Operation::Divide(0)),
            Err(MathError::InvalidDivisor)
        );
        assert_eq!(
            Equation::new(3, 0, 0, 12).apply(Operation::Divide(3)),
            Ok(Equation::new(1, 0, 0, 4))
        );
    }

    #[test]
    fn changing_signs_multiplies_both_members() {
        assert_eq!(
            Equation::new(-2, 4, 0, -10).apply(Operation::ChangeSigns),
            Ok(Equation::new(2, -4, 0, 10))
        );
    }

    #[test]
    fn every_curated_exercise_has_the_declared_integer_solution() {
        for exercise in EXERCISES {
            let equation = exercise.equation;
            let expected = exercise.expected_solution;
            let x_coefficient = equation.left.x - equation.right.x;
            let constant = equation.right.constant - equation.left.constant;

            assert_ne!(x_coefficient, 0, "Soluzione non unica per {equation}");
            assert_eq!(
                constant % x_coefficient,
                0,
                "La soluzione di {equation} non e' intera"
            );
            assert_eq!(
                constant / x_coefficient,
                expected,
                "Soluzione dichiarata errata per {equation}"
            );
            assert_eq!(
                equation.left.x * expected + equation.left.constant,
                equation.right.x * expected + equation.right.constant,
                "x = {expected} non verifica {equation}"
            );
        }
    }

    #[test]
    fn every_curated_exercise_has_a_verified_solution_plan() {
        for exercise in EXERCISES {
            let mut equation = exercise.equation;
            let plan =
                solution_plan(equation).unwrap_or_else(|| panic!("Nessun piano per {equation}"));

            for operation in plan {
                equation = equation.apply(operation).unwrap_or_else(|error| {
                    panic!("Passaggio non valido per {equation}: {error:?}")
                });
            }

            assert_eq!(
                equation.solution(),
                Some(exercise.expected_solution),
                "Soluzione errata per {}",
                exercise.equation
            );
        }
    }
}
