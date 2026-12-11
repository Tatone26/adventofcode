use std::hash::Hash;

#[derive(Debug)]
pub enum Cond {
    None,
    GreaterThan(i64),
    LessThan(i64),
}

#[derive(Debug)]
pub enum Instruction {
    AddToAcc(i64, Cond),
    RemoveAccFrom(i64, Cond),
}

pub struct ParsedData {
    pub program: Vec<Instruction>,
}

pub fn parse(input: &str) -> ParsedData {
    let program: Vec<Instruction> = input
        .lines()
        .map(|line| {
            let mut words = line.trim().split_ascii_whitespace().skip(2);
            let first = words.next().unwrap();
            let mut instruct = 0;
            let number: i64 = if first.contains("acc")
            // acc + ...
            {
                words.nth(1).unwrap().parse().unwrap_or(0)
            } else {
                instruct = 1;
                first.parse().unwrap_or(0)
            };

            let mut words_bis = line.trim().split_ascii_whitespace();
            let cond = if let Some(_s) = words_bis.nth(5) {
                if words_bis.nth(1).unwrap().contains('<') {
                    Cond::LessThan(words_bis.next().unwrap().parse().unwrap())
                } else {
                    Cond::GreaterThan(words_bis.next().unwrap().parse().unwrap())
                }
            } else {
                Cond::None
            };

            if instruct == 0 {
                Instruction::AddToAcc(number, cond)
            } else {
                Instruction::RemoveAccFrom(number, cond)
            }
        })
        .collect();

    ParsedData { program }
}

pub fn part1(data: &ParsedData) -> (i64, ()) {
    let mut acc = 2026;

    for inst in data.program.iter() {
        let cond = match inst {
            Instruction::AddToAcc(_, cond) => cond,
            Instruction::RemoveAccFrom(_, cond) => cond,
        };
        let okay = match cond {
            Cond::None => true,
            Cond::GreaterThan(i) => acc > *i,
            Cond::LessThan(i) => acc < *i,
        };
        if !okay {
            continue;
        }
        match inst {
            Instruction::AddToAcc(i, _) => acc += i,
            Instruction::RemoveAccFrom(i, _) => acc = i - acc,
        }
    }
    (acc, ())
}

/// Start and end included.
struct Interval {
    start: i64,
    end: i64,
}

impl PartialEq for Interval {
    fn eq(&self, other: &Self) -> bool {
        self.start == other.start && self.end == other.end
    }
}

impl Eq for Interval {}

impl Hash for Interval {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.start.hash(state);
        self.end.hash(state);
    }
}

impl Interval {
    fn new(start: i64, end: i64) -> Self {
        Interval { start, end }
    }
    // Number of... numbers in the interval
    fn len(&self) -> usize {
        if self.is_empty() {
            0
        } else {
            (self.end - self.start + 1) as usize
        }
    }

    fn is_empty(&self) -> bool {
        self.end < self.start
    }

    fn touches(&self, other: &Interval) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.end.saturating_add(1) >= other.start
            && other.end.saturating_add(1) >= self.start
    }

    fn merge(&self, other: &Interval) -> Option<Interval> {
        if !self.touches(other) {
            return None;
        }

        Some(Interval {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        })
    }

    fn add(&self, offset: i64) -> Interval {
        Interval {
            start: self.start + offset,
            end: self.end + offset,
        }
    }

    fn subtract(&self, val: i64) -> Interval {
        Interval {
            start: val - self.end,
            end: val - self.start,
        }
    }

    fn bound(&self, min: i64, max: i64) -> Interval {
        Interval {
            start: self.start.max(min),
            end: self.end.min(max),
        }
    }
}

pub fn part2(data: &ParsedData, _ctx: &()) -> Option<usize> {
    let mut candidates: Vec<Interval> = Vec::new();
    candidates.push(Interval::new(2026, 2026));

    let mut next: Vec<Interval> = Vec::new();
    for (_a, inst) in data.program.iter().enumerate().rev()
    // .rev is the most important thing ever
    {
        let cond = match inst {
            Instruction::AddToAcc(_, cond) => cond,
            Instruction::RemoveAccFrom(_, cond) => cond,
        };
        for acc in candidates.iter() {
            let future = match inst {
                Instruction::AddToAcc(i, _) => acc.add(-*i),
                Instruction::RemoveAccFrom(i, _) => acc.subtract(*i),
            };

            let mut push_valid = |iv: Interval| {
                if !iv.is_empty() {
                    next.push(iv);
                }
            };
            match cond {
                Cond::None => {
                    push_valid(future);
                }
                // Here, separate interval in the part that passes the condition,
                // and the part that doesn't.
                Cond::GreaterThan(x) => {
                    push_valid(acc.bound(acc.start, *x));
                    push_valid(future.bound(x + 1, future.end));
                }
                // Same here
                Cond::LessThan(x) => {
                    push_valid(acc.bound(*x, acc.end));
                    push_valid(future.bound(future.start, x - 1));
                }
            }
        }

        // Don't forget to merge:
        next.sort_by_key(|x| x.start);
        candidates.clear();

        for iv in &next {
            match candidates.last_mut() {
                Some(last) if last.touches(iv) => {
                    // if touches PREVIOUS (ordered) interval, merge it
                    *last = last.merge(iv).unwrap();
                }
                _ => {
                    // push if new interval
                    candidates.push(Interval::new(iv.start, iv.end));
                }
            }
        }
        next.clear();
    }

    let p2_val = candidates.iter().map(|k| k.len()).sum();
    Some(p2_val)
}
