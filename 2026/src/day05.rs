use std::{collections::HashSet, fmt::Display};

use itertools::Itertools;

pub enum Op {
    Append(u8),
    Mult(u8),
    Div(u8),
    Replace((u8, u8)),
    Oct,
    Bksp,
}

impl Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Op::Append(x) => write!(f, "Append {}", x),
            Op::Mult(x) => write!(f, "Mult {}", x),
            Op::Div(x) => write!(f, "Div {}", x),
            Op::Replace((x, y)) => write!(f, "Replace {}->{}", x, y),
            Op::Oct => write!(f, "Oct"),
            Op::Bksp => write!(f, "Bksp"),
        }
    }
}

pub struct ParsedData {
    pub ops: Vec<Op>,
}

pub fn parse(input: &str) -> ParsedData {
    let ops: Vec<Op> = input
        .lines()
        .next()
        .unwrap_or("")
        .split(' ')
        .map(|s| {
            s.strip_prefix('[')
                .unwrap_or("")
                .strip_suffix(']')
                .unwrap_or(" ")
        })
        .map(|s| match s.chars().next().unwrap_or(' ') {
            '*' => Op::Mult(s.get(1..).unwrap_or("0").parse::<u8>().unwrap_or(0)),
            '/' => Op::Div(s.get(1..).unwrap_or("0").parse::<u8>().unwrap_or(0)),
            'o' => Op::Oct,
            'b' => Op::Bksp,
            _ => {
                if s.contains("->") {
                    Op::Replace(
                        s.splitn(2, "->")
                            .map(|x| x.parse::<u8>().unwrap_or(0))
                            .collect_tuple()
                            .unwrap_or((0, 0)),
                    )
                } else {
                    Op::Append(s.parse::<u8>().unwrap_or(0))
                }
            }
        })
        .collect();

    ParsedData { ops }
}

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
pub struct MyCacheEntry {
    number: u32,
    steps: u8,
}

type MyCache = HashSet<MyCacheEntry>;

fn apply_op(op: &Op, value: &u32) -> u32 {
    match op {
        Op::Append(x) => value * 10 + (*x as u32),
        Op::Mult(x) => value * (*x as u32),
        Op::Div(x) => value / (*x as u32),
        Op::Replace((x, y)) => {
            if *value == 0 && *x == 0 {
                return *y as u32;
            }
            let mut new: u32 = 0;
            let mut old: u32 = *value;
            let mut digit_place = 1;
            while old > 0 {
                let digit_to_add = if old % 10 == *x as u32 {
                    *y as u32
                } else {
                    old % 10
                };
                new += digit_place * digit_to_add;
                old /= 10;
                digit_place *= 10;
            }
            new
        }
        Op::Oct => {
            let mut oct: u32 = 0;
            let mut n: u32 = *value;
            let mut digit_place = 1;
            while n > 0 {
                oct += digit_place * (n % 8);
                digit_place *= 10;
                n /= 8;
            }
            oct
        }
        Op::Bksp => value / 10,
    }
}

pub fn part1(data: &ParsedData) -> (u64, MyCache) {
    let mut cache = MyCache::new();
    // Simple three-deep check
    for i in data.ops.iter() {
        let v = apply_op(i, &0);
        let entry = MyCacheEntry {
            number: v,
            steps: 1,
        };
        if !cache.insert(entry) {
            continue;
        }
        for j in data.ops.iter() {
            let w = apply_op(j, &v);
            let entry = MyCacheEntry {
                number: w,
                steps: 2,
            };
            if !cache.insert(entry) {
                continue;
            }
            for h in data.ops.iter() {
                let x = apply_op(h, &w);
                let entry = MyCacheEntry {
                    number: x,
                    steps: 3,
                };
                cache.insert(entry);
            }
        }
    }
    let numbers: Vec<u64> = cache.iter().map(|x| x.number as u64).unique().collect();
    let p1_val: u64 = numbers.iter().sum();
    (p1_val, cache)
}

pub fn part2(data: &ParsedData, _cache: &MyCache) -> Option<u64> {
    // Simple cache/queue method ; since we have only 10000 max number we can get to it works great.
    let mut cache = [false; 10000];
    let mut queue: Vec<u32> = Vec::new();
    cache[0] = true;
    queue.push(0);

    // an idea may be to try and cache BEFORE apply_op, but that may be too much.

    while let Some(x) = queue.pop() {
        for i in data.ops.iter() {
            let v = apply_op(i, &x);
            if v > 9999 {
                continue;
            }
            if !cache[v as usize] {
                cache[v as usize] = true;
                queue.push(v);
            }
        }
    }

    let p2_val: u64 = cache
        .iter()
        .enumerate()
        .filter_map(|(i, x)| x.then_some(i as u64))
        .sum();
    Some(p2_val)
}
