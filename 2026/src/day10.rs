use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fmt::Display,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trace {
    Empty,
    Cristal,
    Robot,
    Shelter,
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Trace::Empty => '.',
                Trace::Shelter => 'S',
                Trace::Robot => '@',
                Trace::Cristal => '#',
            }
        )
    }
}

pub struct Grid {
    pub grid: Vec<Trace>,
    pub width: usize,
    pub starts: Vec<usize>,
    pub ends: Vec<usize>,
}

pub struct ParsedData {
    pub data: Vec<Grid>,
}

pub fn parse(input: &str) -> ParsedData {
    let lines: Vec<&str> = input.lines().map(|s| s.trim()).collect();
    let data: Vec<Grid> = lines
        .split(|x| x.is_empty())
        .map(|grp_lines| {
            println!("{}", grp_lines.len());
            let width: usize = grp_lines.iter().next().unwrap().len();
            let data: Vec<Trace> = grp_lines
                .iter()
                .flat_map(|s| s.as_bytes())
                .map(|c| match c {
                    b'.' => Trace::Empty,
                    b'S' => Trace::Shelter,
                    b'@' => Trace::Robot,
                    _ => Trace::Cristal,
                })
                .collect();
            let starts: Vec<usize> = data
                .iter()
                .enumerate()
                .filter(|(_, g)| matches!(g, Trace::Robot))
                .map(|(i, _)| i)
                .collect();
            println!("{:?}", starts);
            let ends: Vec<usize> = data
                .iter()
                .enumerate()
                .filter(|(_, g)| matches!(g, Trace::Shelter))
                .map(|(i, _)| i)
                .collect();
            println!("{:?}", ends);
            println!();
            Grid {
                grid: data,
                width,
                starts,
                ends,
            }
        })
        .collect();

    ParsedData { data }
}

fn distance_to_end(grid: &Grid, start: usize, end: &Trace) -> Option<usize> {
    if &grid.grid[start] == end {
        return Some(0);
    }

    let mut queue = VecDeque::with_capacity(grid.grid.len());
    let mut visited = vec![false; grid.grid.len()];

    queue.push_back((start, 0));
    visited[start] = true;

    const TO_TEST: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

    while let Some((next, steps)) = queue.pop_front() {
        let x = (next % grid.width) as i64;
        let y = (next / grid.width) as i64;

        for (dx, dy) in TO_TEST {
            let nx = x + dx;
            let ny = y + dy;
            let j = (nx + ny * grid.width as i64) as usize;
            if visited[j] {
                continue;
            }

            let nei = &grid.grid[j];
            if nei == end {
                // found a cristal
                return Some(steps + 1);
            }
            if matches!(nei, Trace::Empty | Trace::Robot | Trace::Shelter) {
                visited[j] = true;
                queue.push_back((j, steps + 1));
            }
        }
    }

    None
}

pub fn part1(data: &ParsedData) -> (usize, ()) {
    let mut p1_val = 1;

    for grid in data.data.iter() {
        assert!(grid.starts.len() == grid.ends.len());
        let mut distances: Vec<usize> = Vec::with_capacity(grid.starts.len());
        for p in grid.starts.iter() {
            distances.push(distance_to_end(grid, *p, &Trace::Shelter).unwrap());
        }
        // All distances should be % 2 == 0.
        // just take the maximum...
        p1_val *= distances.iter().sum::<usize>();
    }
    (p1_val, ())
}
fn simultaneous_distance_to_end(grid: &Grid, starts: &Vec<usize>, end: &Trace) -> Option<usize> {
    if starts.iter().all(|&p| &grid.grid[p] == end) {
        return Some(0);
    }

    // Exact distance from every walkable cell to its reachable `end` using Part 1's BFS
    let exact_dist: Vec<usize> = (0..grid.grid.len())
        .map(|cell| match grid.grid[cell] {
            Trace::Empty | Trace::Robot | Trace::Shelter => {
                distance_to_end(grid, cell, end).unwrap_or(usize::MAX)
            }
            Trace::Cristal => usize::MAX,
        })
        .collect();

    let heuristic = |positions: &[usize]| -> usize {
        positions.iter().map(|&p| exact_dist[p]).max().unwrap_or(0)
    };

    let mut initial = starts.clone();
    initial.sort_unstable();

    let mut queue: BinaryHeap<Reverse<(usize, usize, Vec<usize>)>> = BinaryHeap::new();
    let mut distances: HashMap<Vec<usize>, usize> = HashMap::new();

    distances.insert(initial.clone(), 0);
    queue.push(Reverse((heuristic(&initial), 0, initial)));

    let width = grid.width as i64;
    const TO_TEST: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

    while let Some(Reverse((_score, steps, positions))) = queue.pop() {
        if positions.iter().all(|&p| &grid.grid[p] == end) {
            return Some(steps);
        }

        if let Some(&best) = distances.get(&positions)
            && steps > best {
                continue;
            }

        for (dx, dy) in TO_TEST {
            let mut moved = false;
            let mut next_positions = Vec::with_capacity(positions.len());

            for &pos in &positions {
                let x = (pos % grid.width) as i64;
                let y = (pos / grid.width) as i64;
                let nx = x + dx;
                let ny = y + dy;

                let j = (nx + ny * width) as usize;
                let next_pos = match grid.grid[j] {
                    Trace::Empty | Trace::Robot | Trace::Shelter => j,
                    Trace::Cristal => pos,
                };

                if next_pos != pos {
                    moved = true;
                }
                next_positions.push(next_pos);
            }

            if !moved {
                continue;
            }

            next_positions.sort_unstable();

            let next_steps = steps + 1;
            let is_better = match distances.get(&next_positions) {
                Some(&prev) => next_steps < prev,
                None => true,
            };

            if is_better {
                let score = next_steps.saturating_add(heuristic(&next_positions));
                distances.insert(next_positions.clone(), next_steps);
                queue.push(Reverse((score, next_steps, next_positions)));
            }
        }
    }

    None
}

pub fn part2(data: &ParsedData, _ctx: &()) -> Option<usize> {
    let mut p2_val = 1;
    for grid in data.data.iter() {
        let d = simultaneous_distance_to_end(grid, &grid.starts, &Trace::Shelter).unwrap();
        println!("{}", d);
        // All distances should be % 2 == 0.
        // just take the maximum...
        p2_val *= d;
    }
    Some(p2_val)
}
