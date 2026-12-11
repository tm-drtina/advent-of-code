#[derive(Debug, Clone, Copy)]
pub(super) enum Operation {
    Add(isize),
    SubFrom(isize),
}
#[derive(Debug, Clone, Copy)]
pub(super) enum Condition {
    GT(isize),
    LT(isize),
    Any,
}

pub(super) struct Instruction {
    pub(super) op: Operation,
    pub(super) condition: Condition,
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let value = value.strip_prefix("acc = ").unwrap();
        let (value, condition) = match value.split_once(" if acc ") {
            Some((value, condition)) => {
                let condition = if let Some(gt) = condition.strip_prefix("> ") {
                    Condition::GT(gt.parse().unwrap())
                } else {
                    let lt = condition.strip_prefix("< ").unwrap();
                    Condition::LT(lt.parse().unwrap())
                };
                (value, condition)
            }
            None => (value, Condition::Any),
        };
        let op = if let Some(add) = value.strip_prefix("acc + ") {
            Operation::Add(add.parse().unwrap())
        } else {
            let sub = value.strip_suffix(" - acc").unwrap();
            Operation::SubFrom(sub.parse().unwrap())
        };

        Self { op, condition }
    }
}
impl Condition {
    pub(super) fn check(self, acc: isize) -> bool {
        match self {
            Condition::GT(n) => acc > n,
            Condition::LT(n) => acc < n,
            Condition::Any => true,
        }
    }
}
impl Operation {
    fn apply(self, acc: isize) -> isize {
        match self {
            Operation::Add(n) => acc + n,
            Operation::SubFrom(n) => n - acc,
        }
    }
}

pub fn run(input: &str) -> isize {
    input.lines().map(Instruction::from).fold(2026, |acc, i| {
        if i.condition.check(acc) {
            i.op.apply(acc)
        } else {
            acc
        }
    })
}
