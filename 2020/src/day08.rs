use std::fmt::Display;

#[derive(Clone, Copy)]
pub enum Oper {
    Acc,
    Jmp,
    Nop,
}

impl Display for Oper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Oper::Acc => write!(f, "Acc"),
            Oper::Jmp => write!(f, "Jmp"),
            Oper::Nop => write!(f, "Nop"),
        }
    }
}

pub struct ParsedData {
    pub ops: Vec<Oper>,
    pub arguments: Vec<i64>,
}

pub fn parse(input: &str) -> ParsedData {
    let (ops, arguments) = input
        .lines()
        .map(|s| s.split_once(' ').unwrap_or(("Nop", "0")))
        .map(|s| {
            (
                match s.0.chars().next().unwrap_or(' ') {
                    'a' => Oper::Acc,
                    'j' => Oper::Jmp,
                    _ => Oper::Nop,
                },
                s.1.parse::<i64>().unwrap_or(0),
            )
        })
        .collect();
    ParsedData { ops, arguments }
}

pub fn part1(data: &ParsedData) -> (u64, ()) {
    let mut p1_val = 0;

    let mut pointer = 0;

    let mut seen = vec![false; data.arguments.len()];

    while !seen[pointer] {
        seen[pointer] = true;
        match data.ops[pointer] {
            Oper::Acc => {
                p1_val = (p1_val as i64 + data.arguments[pointer]) as usize;
                pointer += 1
            }
            Oper::Jmp => pointer = (pointer as i64 + data.arguments[pointer]) as usize,
            Oper::Nop => pointer += 1,
        }
    }

    (p1_val as u64, ())
}

pub fn part2(data: &ParsedData, _ctx: &()) -> Option<usize> {
    for (i, op) in data
        .ops
        .iter()
        .enumerate()
        .filter(|(_, x)| matches!(x, Oper::Jmp | Oper::Nop))
    {
        let mut p2_val = 0;
        let mut pointer = 0;
        let mut seen = vec![false; data.arguments.len()];

        while pointer < data.arguments.len() {
            if seen[pointer] {
                break;
            }
            seen[pointer] = true;

            let op = if pointer == i {
                if matches!(op, Oper::Nop) {
                    Oper::Jmp
                } else {
                    Oper::Nop
                }
            } else {
                data.ops[pointer]
            };
            match op {
                Oper::Acc => {
                    p2_val = (p2_val as i64 + data.arguments[pointer]) as usize;
                    pointer += 1
                }
                Oper::Jmp => pointer = (pointer as i64 + data.arguments[pointer]) as usize,
                Oper::Nop => pointer += 1,
            }
        }

        if pointer >= data.arguments.len() {
            return Some(p2_val);
        }
    }

    None
}
