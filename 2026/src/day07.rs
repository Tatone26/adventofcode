use std::{collections::HashMap, fmt::Display};

type Pos = (i64, i64);
type Name = [u8; 6];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RelativePosition {
    Fixed(Pos),
    Relative(Pos, Name),
    Middle(Name, Name),
    After(Name, Name),
}

impl Display for RelativePosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RelativePosition::Fixed((x, y)) => write!(f, "Fixed({},{})", x, y),
            RelativePosition::Relative((x, y), name) => {
                write!(f, "Relative({},{}-{:?})", x, y, name)
            }
            RelativePosition::Middle(name1, name2) => write!(f, "Middle({:?}, {:?})", name1, name2),
            RelativePosition::After(name1, name2) => write!(f, "After({:?}, {:?})", name1, name2),
        }
    }
}

pub struct ParsedData {
    pub input: Vec<(Name, RelativePosition)>,
}

fn name_from_word(word: &str) -> Name {
    let mut name: [u8; 6] = [0u8; 6];
    let name_bytes = word.as_bytes();
    let len = name_bytes.len().min(6);
    name[..len].copy_from_slice(&name_bytes[..len]);
    name
}

pub fn parse(input: &str) -> ParsedData {
    let numbers: Vec<(Name, RelativePosition)> = input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut words = line.split_ascii_whitespace();
            let name = name_from_word(words.clone().next().unwrap_or("A"));
            match words.clone().nth(2).unwrap_or("0") {
                "at" => {
                    let pos: (i64, i64) = words
                        .nth(3)
                        .unwrap_or("0,0")
                        .split_once(',')
                        .map(|(x, y)| (x.parse().unwrap_or(0), y.parse().unwrap_or(0)))
                        .unwrap_or((0, 0));
                    (name, RelativePosition::Fixed(pos))
                }
                "between" => {
                    let name1 = name_from_word(words.nth(3).unwrap_or("A"));
                    let name2 = name_from_word(words.nth(1).unwrap_or("A"));
                    (name, RelativePosition::Middle(name1, name2))
                }
                _ => {
                    let pos: (i64, i64) = words
                        .nth(2)
                        .unwrap_or("0,0")
                        .split_once(',')
                        .map(|(x, y)| (x.parse().unwrap_or(0), y.parse().unwrap_or(0)))
                        .unwrap_or((0, 0));
                    let name_other = name_from_word(words.nth(1).unwrap_or("A"));
                    (name, RelativePosition::Relative(pos, name_other))
                }
            }
        })
        .collect();

    ParsedData { input: numbers }
}

fn find_next_steps_direct(data: &ParsedData, name: &Name) -> Vec<RelativePosition> {
    data.input
        .iter()
        .filter(|(n, _)| n == name)
        .map(|(_, ac)| *ac)
        .collect()
}

pub fn part1(data: &ParsedData) -> (String, ()) {
    const OBJECTIVE: Name = *b"SHOVEL";
    let mut coordos: HashMap<Name, Pos> = HashMap::new();
    let mut queue: Vec<(Name, RelativePosition)> = find_next_steps_direct(data, &OBJECTIVE)
        .into_iter()
        .map(|p| (OBJECTIVE, p))
        .collect();

    while let Some((name, action)) = queue.pop() {
        if coordos.contains_key(&name) {
            // if already computed, don't need to again.
            continue;
        }
        // else look at how to compute it :
        match action {
            RelativePosition::Fixed((a, b)) => {
                // easy case, already computed.
                coordos.insert(name, (a, b));
            }
            RelativePosition::Relative((dx, dy), other) => {
                if let Some((a, b)) = coordos.get(&other) {
                    // can compute
                    coordos.insert(name, (a + dx, b + dy));
                } else {
                    // can not compute, need to find the next one before:
                    let steps = find_next_steps_direct(data, &other);
                    if !steps.is_empty() {
                        // may be an impossible branch.
                        queue.push((name, action)); // will try again
                        for step in steps {
                            queue.push((
                                // for this part, the next one is necessarily easy to compute:
                                other, step,
                            ));
                        }
                    }
                }
            }
            RelativePosition::Middle(other1, other2) => {
                let test1 = coordos.get(&other1);
                let test2 = coordos.get(&other2);
                if let Some((x1, y1)) = test1
                    && let Some((x2, y2)) = test2
                {
                    // can compute
                    coordos.insert(name, ((x1 + x2) / 2, (y1 + y2) / 2));
                    continue;
                }
                let steps1 = if test1.is_none() {
                    find_next_steps_direct(data, &other1)
                } else {
                    vec![]
                };
                let steps2 = if test2.is_none() {
                    find_next_steps_direct(data, &other2)
                } else {
                    vec![]
                };

                if (test1.is_some() || !steps1.is_empty())
                    && (test2.is_some() || !steps2.is_empty())
                {
                    // can not compute, will try again
                    queue.push((name, action));
                    for step in steps1 {
                        // push all possible branches.
                        queue.push((other1, step));
                    }
                    for step in steps2 {
                        queue.push((other2, step));
                    }
                }
            }
            RelativePosition::After(_, _) => panic!("SHOULD NOT HAVE THAT IN PART 1"),
        }
    }

    let (x, y) = coordos.get(&OBJECTIVE).unwrap();
    (format!("{},{}", x, y), ())
}

fn find_next_steps_convoluted(data: &ParsedData, name: &Name) -> Vec<RelativePosition> {
    data.input
        .iter()
        .filter_map(|(n, ac)| {
            if n == name {
                // direct logic, can just return it
                match ac {
                    RelativePosition::Relative(_, other) if other == name => None,
                    _ => Some(*ac),
                }
            } else {
                // still check for reverse actions
                match ac {
                    RelativePosition::Fixed(_) => None,
                    RelativePosition::Relative((dx, dy), other) if other == name => {
                        // inverse relative action (easy)
                        Some(RelativePosition::Relative((-*dx, -*dy), *n))
                    }
                    // case if is part of a "middle" action:
                    RelativePosition::Middle(other1, other2) if other1 == name => {
                        // we create an "after" action, meaning being aligned.
                        Some(RelativePosition::After(*n, *other2))
                    }
                    // same here
                    RelativePosition::Middle(other1, other2) if other2 == name => {
                        Some(RelativePosition::After(*n, *other1))
                    }
                    _ => None,
                }
            }
        })
        .collect()
}

// Part 2 was EVIL.
// We needed to - I have to admit I didn't find it myself by lack of time -
// kinda recreate the full linear system...
// so store everything as offset from the original X
// and solve at the end.

#[derive(Debug, Clone)]
struct Offset {
    vars: HashMap<Name, f64>,
    x: f64,
    y: f64,
}

pub fn part2(data: &ParsedData, _ctw: &()) -> Option<String> {
    const OBJECTIVE: Name = *b"X\0\0\0\0\0";
    let mut coordos: HashMap<Name, Offset> = HashMap::new();
    let mut visited: std::collections::HashSet<(Name, RelativePosition)> =
        std::collections::HashSet::new();

    let mut queue: Vec<(Name, RelativePosition)> = find_next_steps_convoluted(data, &OBJECTIVE)
        .into_iter()
        .map(|p| {
            visited.insert((OBJECTIVE, p));
            (OBJECTIVE, p)
        })
        .collect();

    while let Some((name, action)) = queue.pop() {
        // else look at how to compute it :
        let resolved: Option<Offset> = match action {
            RelativePosition::Fixed((a, b)) => {
                // easy case, already computed.
                Some(Offset {
                    vars: HashMap::new(),
                    x: a as f64,
                    y: b as f64,
                })
            }
            RelativePosition::Relative((dx, dy), other) => {
                if let Some(o) = coordos.get(&other) {
                    // can compute
                    Some(Offset {
                        vars: o.vars.clone(),
                        x: o.x + dx as f64,
                        y: o.y + dy as f64,
                    })
                } else {
                    // can not compute, need to find the next one before:
                    queue.push((name, action)); // will try again
                    let steps: Vec<_> = find_next_steps_convoluted(data, &other)
                        .into_iter()
                        .filter(|step| visited.insert((other, *step)))
                        .collect();
                    if steps.is_empty() {
                        // no new rules left, treat as a variable
                        let mut vars = HashMap::new();
                        vars.insert(other, 1.0);
                        coordos.entry(other).or_insert(Offset {
                            vars,
                            x: 0.0,
                            y: 0.0,
                        });
                    } else {
                        for step in steps {
                            queue.push((other, step));
                        }
                    }
                    None
                }
            }
            RelativePosition::Middle(other1, other2) => {
                let test1 = coordos.get(&other1).cloned();
                let test2 = coordos.get(&other2).cloned();
                if let Some(e1) = test1
                    && let Some(e2) = test2
                {
                    // can compute
                    let mut vars = e1.vars;
                    for (k, v) in e2.vars {
                        *vars.entry(k).or_insert(0.0) += v;
                    }
                    for v in vars.values_mut() {
                        *v /= 2.0;
                    }
                    vars.retain(|_, v| v.abs() > 1e-12);
                    Some(Offset {
                        vars,
                        x: (e1.x + e2.x) / 2.0,
                        y: (e1.y + e2.y) / 2.0,
                    })
                } else {
                    // can not compute, will try again
                    queue.push((name, action));
                    if let std::collections::hash_map::Entry::Vacant(e) = coordos.entry(other1) {
                        let steps1: Vec<_> = find_next_steps_convoluted(data, &other1)
                            .into_iter()
                            .filter(|step| visited.insert((other1, *step)))
                            .collect();
                        if steps1.is_empty() {
                            let mut vars = HashMap::new();
                            vars.insert(other1, 1.0);
                            e.insert(Offset {
                                    vars,
                                    x: 0.0,
                                    y: 0.0,
                                });
                        } else {
                            for step in steps1 {
                                queue.push((other1, step));
                            }
                        }
                    }
                    if let std::collections::hash_map::Entry::Vacant(e) = coordos.entry(other2) {
                        let steps2: Vec<_> = find_next_steps_convoluted(data, &other2)
                            .into_iter()
                            .filter(|step| visited.insert((other2, *step)))
                            .collect();
                        if steps2.is_empty() {
                            let mut vars = HashMap::new();
                            vars.insert(other2, 1.0);
                            e.insert(Offset {
                                    vars,
                                    x: 0.0,
                                    y: 0.0,
                                });
                        } else {
                            for step in steps2 {
                                queue.push((other2, step));
                            }
                        }
                    }
                    None
                }
            }
            RelativePosition::After(mid, far) => {
                let test1 = coordos.get(&mid).cloned();
                let test2 = coordos.get(&far).cloned();
                if let Some(e1) = test1
                    && let Some(e2) = test2
                {
                    // can compute
                    let mut vars: HashMap<Name, f64> = HashMap::new();
                    for (k, v) in e1.vars {
                        *vars.entry(k).or_insert(0.0) += 2.0 * v;
                    }
                    for (k, v) in e2.vars {
                        *vars.entry(k).or_insert(0.0) -= v;
                    }
                    vars.retain(|_, v| v.abs() > 1e-12);
                    Some(Offset {
                        vars,
                        x: 2.0 * e1.x - e2.x,
                        y: 2.0 * e1.y - e2.y,
                    })
                } else {
                    // can not compute, will try again
                    queue.push((name, action));
                    if let std::collections::hash_map::Entry::Vacant(e) = coordos.entry(mid) {
                        let steps1: Vec<_> = find_next_steps_convoluted(data, &mid)
                            .into_iter()
                            .filter(|step| visited.insert((mid, *step)))
                            .collect();
                        if steps1.is_empty() {
                            let mut vars = HashMap::new();
                            vars.insert(mid, 1.0);
                            e.insert(Offset {
                                    vars,
                                    x: 0.0,
                                    y: 0.0,
                                });
                        } else {
                            for step in steps1 {
                                queue.push((mid, step));
                            }
                        }
                    }
                    if let std::collections::hash_map::Entry::Vacant(e) = coordos.entry(far) {
                        let steps2: Vec<_> = find_next_steps_convoluted(data, &far)
                            .into_iter()
                            .filter(|step| visited.insert((far, *step)))
                            .collect();
                        if steps2.is_empty() {
                            let mut vars = HashMap::new();
                            vars.insert(far, 1.0);
                            e.insert(Offset {
                                    vars,
                                    x: 0.0,
                                    y: 0.0,
                                });
                        } else {
                            for step in steps2 {
                                queue.push((far, step));
                            }
                        }
                    }
                    None
                }
            }
        };

        // Try to solve the system :
        if let Some(expr) = resolved {
            if let Some(existing) = coordos.get(&name).cloned() {
                // two ways to compute the same point: eliminate one variable
                let mut diff_vars = existing.vars;
                for (k, v) in expr.vars {
                    *diff_vars.entry(k).or_insert(0.0) -= v;
                }
                diff_vars.retain(|_, v| v.abs() > 1e-12);

                let pivot = diff_vars
                    .keys()
                    .find(|&&k| k != OBJECTIVE)
                    .or_else(|| diff_vars.keys().next())
                    .copied();

                if let Some(pivot_var) = pivot {
                    let c_pivot = diff_vars.remove(&pivot_var).unwrap();
                    let rep_x = -(existing.x - expr.x) / c_pivot;
                    let rep_y = -(existing.y - expr.y) / c_pivot;
                    let rep_vars: Vec<(Name, f64)> = diff_vars
                        .into_iter()
                        .map(|(k, v)| (k, -v / c_pivot))
                        .collect();

                    for val in coordos.values_mut() {
                        if let Some(coeff) = val.vars.remove(&pivot_var) {
                            for &(k, v) in &rep_vars {
                                *val.vars.entry(k).or_insert(0.0) += coeff * v;
                            }
                            val.vars.retain(|_, v| v.abs() > 1e-12);
                            val.x += coeff * rep_x;
                            val.y += coeff * rep_y;
                        }
                    }
                }
            } else {
                coordos.insert(name, expr);
            }

            if let Some(obj) = coordos.get(&OBJECTIVE)
                && obj.vars.is_empty()
            {
                return Some(format!("{},{}", obj.x.round() as i64, obj.y.round() as i64));
            }
        }
    }

    None
}
