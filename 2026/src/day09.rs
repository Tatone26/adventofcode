use std::fmt::Display;

use itertools::Itertools;

#[derive(Debug, Clone, Copy)]
pub enum Trace {
    Damaged,
    Obstructed,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Trace::Damaged => '.',
                Trace::Obstructed => '#',
                Trace::Vertical => '|',
                Trace::Horizontal => '-',
                Trace::TopLeft => 'F',
                Trace::TopRight => '7',
                Trace::BottomLeft => 'L',
                Trace::BottomRight => 'J',
            }
        )
    }
}

pub struct ParsedData {
    pub grid: Vec<Trace>,
    pub width: usize,
}

pub fn parse(input: &str) -> ParsedData {
    // For code simplicity later, we add a border of Obstruction.
    let width = input.lines().next().unwrap_or(".").trim().len() + 2;

    let grid = ["#".repeat(width - 2).as_str()]
        .iter()
        .copied()
        .chain(input.lines().map(|s| s.trim()))
        .chain(["#".repeat(width - 2).as_str()].iter().copied())
        .flat_map(|line| {
            b"#".iter()
                .chain(line.as_bytes().iter())
                .chain(b"#".iter())
                .map(|c| match c {
                    b'|' => Trace::Vertical,
                    b'-' => Trace::Horizontal,
                    b'F' => Trace::TopLeft,
                    b'7' => Trace::TopRight,
                    b'L' => Trace::BottomLeft,
                    b'J' => Trace::BottomRight,
                    b'.' => Trace::Damaged,
                    _ => Trace::Obstructed,
                })
        })
        .collect();

    ParsedData { grid, width }
}

pub enum Action {
    Maybe,
    Forced,
    No,
}

fn complete_grid(grid: &mut [Trace], width: usize) -> bool {
    let mut has_changed = true;
    let mut count = 0;
    while has_changed {
        has_changed = false;
        for (i, _) in grid
            .to_owned()
            .iter()
            .enumerate()
            .filter(|(_, g)| matches!(g, Trace::Damaged))
        {
            // [top, bottom, right, left]
            let neighbors: [&Trace; 4] = [
                grid.get(i - width).unwrap(),
                grid.get(i + width).unwrap(),
                grid.get(i + 1).unwrap(),
                grid.get(i - 1).unwrap(),
            ];
            let is_linkable: Vec<Action> = neighbors
                .iter()
                .enumerate()
                .map(|(x, n)| match n {
                    Trace::Damaged => Action::Maybe,
                    Trace::Obstructed => Action::No,
                    Trace::Vertical => {
                        if x == 0 || x == 1 {
                            Action::Forced
                        } else {
                            Action::No
                        }
                    } // at the vertical of the point we test
                    Trace::Horizontal => {
                        if x == 2 || x == 3 {
                            Action::Forced
                        } else {
                            Action::No
                        }
                    } // at the horizontal of
                    Trace::TopLeft => {
                        if x == 0 || x == 3 {
                            Action::Forced
                        } else {
                            Action::No
                        }
                    }
                    Trace::TopRight => {
                        if x == 0 || x == 2 {
                            Action::Forced
                        } else {
                            Action::No
                        }
                    }
                    Trace::BottomLeft => {
                        if x == 1 || x == 3 {
                            Action::Forced
                        } else {
                            Action::No
                        }
                    }
                    Trace::BottomRight => {
                        if x == 1 || x == 2 {
                            Action::Forced
                        } else {
                            Action::No
                        }
                    }
                })
                .collect();

            let to_place = match is_linkable.as_slice() {
                [
                    Action::Forced | Action::Maybe,
                    Action::Forced | Action::Maybe,
                    Action::No,
                    Action::No,
                    ..,
                ]
                | [Action::Forced, Action::Forced, _, _] => Trace::Vertical,
                [
                    Action::Forced | Action::Maybe,
                    Action::No,
                    Action::Forced | Action::Maybe,
                    Action::No,
                    ..,
                ]
                | [Action::Forced, _, Action::Forced, _, ..] => Trace::BottomLeft,
                [
                    Action::Forced | Action::Maybe,
                    Action::No,
                    Action::No,
                    Action::Forced | Action::Maybe,
                    ..,
                ]
                | [Action::Forced, _, _, Action::Forced] => Trace::BottomRight,
                [
                    Action::No,
                    Action::Forced | Action::Maybe,
                    Action::Forced | Action::Maybe,
                    Action::No,
                    ..,
                ]
                | [_, Action::Forced, Action::Forced, _, ..] => Trace::TopLeft,
                [
                    Action::No,
                    Action::Forced | Action::Maybe,
                    Action::No,
                    Action::Forced | Action::Maybe,
                    ..,
                ]
                | [_, Action::Forced, _, Action::Forced] => Trace::TopRight,
                [
                    Action::No,
                    Action::No,
                    Action::Forced | Action::Maybe,
                    Action::Forced | Action::Maybe,
                    ..,
                ]
                | [_, _, Action::Forced, Action::Forced] => Trace::Horizontal,
                _ => Trace::Damaged,
            };
            if !matches!(to_place, Trace::Damaged) {
                grid[i] = to_place;
                has_changed = true;
                count += 1;
            }
        }
    }

    count > 0
}

pub fn part1(data: &ParsedData) -> (usize, Vec<Trace>) {
    let mut new_grid: Vec<Trace> = data.grid.clone();
    complete_grid(&mut new_grid, data.width);

    for line in new_grid.iter().chunks(data.width).into_iter() {
        for cell in line {
            print!("{}", cell);
        }
        println!();
    }

    let p1_val: usize = new_grid
        .iter()
        .enumerate()
        .filter(|(_, g)| !matches!(g, Trace::Obstructed | Trace::Damaged))
        .map(|(i, g)| {
            let x: usize = i % data.width - 1;
            let y: usize = i / data.width - 1;
            let factor: usize = 1 + y + 1000 * x;
            (match g {
                Trace::Vertical => 2,
                Trace::Horizontal => 3,
                Trace::TopLeft => 5,
                Trace::TopRight => 7,
                Trace::BottomLeft => 11,
                Trace::BottomRight => 13,
                _ => 0,
            }) * factor
        })
        .sum();

    (p1_val, new_grid)
}

fn is_impossible_grid(grid: &[Trace], width: usize, at: Option<usize>) -> bool {
    let (local_buf, range) = match at {
        Some(i) => ([i, i - width, i + width, i + 1, i - 1], 0..0),
        None => ([0; 5], 0..grid.len()),
    };

    let indices = if at.is_some() { &local_buf[..] } else { &[] };

    for i in indices.iter().copied().chain(range) {
        if matches!(grid[i], Trace::Obstructed) {
            continue;
        }

        // [top, bottom, right, left]
        let neighbors = [grid[i - width], grid[i + width], grid[i + 1], grid[i - 1]];

        let is_linkable: Vec<Action> = neighbors
            .into_iter()
            .enumerate()
            .map(|(x, n)| match n {
                Trace::Damaged => Action::Maybe,
                Trace::Obstructed => Action::No,
                Trace::Vertical => {
                    if x == 0 || x == 1 {
                        Action::Forced
                    } else {
                        Action::No
                    }
                }
                Trace::Horizontal => {
                    if x == 2 || x == 3 {
                        Action::Forced
                    } else {
                        Action::No
                    }
                }
                Trace::TopLeft => {
                    if x == 0 || x == 3 {
                        Action::Forced
                    } else {
                        Action::No
                    }
                }
                Trace::TopRight => {
                    if x == 0 || x == 2 {
                        Action::Forced
                    } else {
                        Action::No
                    }
                }
                Trace::BottomLeft => {
                    if x == 1 || x == 3 {
                        Action::Forced
                    } else {
                        Action::No
                    }
                }
                Trace::BottomRight => {
                    if x == 1 || x == 2 {
                        Action::Forced
                    } else {
                        Action::No
                    }
                }
            })
            .collect();

        let impossible = match grid[i] {
            Trace::Obstructed => false,
            Trace::Damaged => {
                let forced = is_linkable
                    .iter()
                    .filter(|c| matches!(c, Action::Forced))
                    .count();
                let open = is_linkable
                    .iter()
                    .filter(|c| !matches!(c, Action::No))
                    .count();
                open < 2 || forced > 2
            }
            pipe => {
                // [top, bottom, right, left]
                let wants = match pipe {
                    Trace::Vertical => [true, true, false, false],
                    Trace::Horizontal => [false, false, true, true],
                    Trace::TopLeft => [false, true, true, false], // 'F'
                    Trace::TopRight => [false, true, false, true], // '7'
                    Trace::BottomLeft => [true, false, true, false], // 'L'
                    Trace::BottomRight => [true, false, false, true], // 'J'
                    _ => unreachable!(),
                };

                is_linkable.into_iter().zip(wants).any(|(act, connected)| {
                    matches!(
                        (connected, act),
                        (true, Action::No) | (false, Action::Forced)
                    )
                })
            }
        };

        if impossible {
            return true;
        }
    }

    // Premature closed-loop pruning when placing a pipe at `at`
    if let Some(start) = at
        && !matches!(grid[start], Trace::Damaged | Trace::Obstructed)
    {
        let total_non_obstructed = grid
            .iter()
            .filter(|g| !matches!(g, Trace::Obstructed))
            .count();

        let mut visited = 1;
        let mut prev = start;
        let mut curr = match grid[start] {
            Trace::Vertical | Trace::BottomLeft | Trace::BottomRight => start - width,
            Trace::TopLeft | Trace::TopRight => start + width,
            Trace::Horizontal => start + 1,
            _ => unreachable!(),
        };

        loop {
            match grid[curr] {
                Trace::Damaged | Trace::Obstructed => break,
                pipe => {
                    visited += 1;
                    if curr == start {
                        if visited - 1 < total_non_obstructed {
                            return true;
                        }
                        break;
                    }
                    let exits = match pipe {
                        Trace::Vertical => [curr - width, curr + width],
                        Trace::Horizontal => [curr + 1, curr - 1],
                        Trace::TopLeft => [curr + width, curr + 1],
                        Trace::TopRight => [curr + width, curr - 1],
                        Trace::BottomLeft => [curr - width, curr + 1],
                        Trace::BottomRight => [curr - width, curr - 1],
                        _ => unreachable!(),
                    };
                    let next = if exits[0] == prev { exits[1] } else { exits[0] };
                    prev = curr;
                    curr = next;
                }
            }
        }
    }

    // When validating the whole grid (after `complete_grid`), reject ANY premature closed loop
    if at.is_none() {
        let total_non_obstructed = grid
            .iter()
            .filter(|g| !matches!(g, Trace::Obstructed))
            .count();

        let mut seen = vec![false; grid.len()];
        for start in 0..grid.len() {
            if seen[start] || matches!(grid[start], Trace::Obstructed | Trace::Damaged) {
                continue;
            }

            let mut visited = 0;
            let mut prev = usize::MAX;
            let mut curr = start;

            loop {
                if matches!(grid[curr], Trace::Damaged | Trace::Obstructed) {
                    break; // Open chain — not a closed loop yet
                }
                seen[curr] = true;
                visited += 1;

                let exits = match grid[curr] {
                    Trace::Vertical => [curr - width, curr + width],
                    Trace::Horizontal => [curr + 1, curr - 1],
                    Trace::TopLeft => [curr + width, curr + 1],
                    Trace::TopRight => [curr + width, curr - 1],
                    Trace::BottomLeft => [curr - width, curr + 1],
                    Trace::BottomRight => [curr - width, curr - 1],
                    _ => unreachable!(),
                };
                let next = if exits[0] == prev { exits[1] } else { exits[0] };
                prev = curr;
                curr = next;

                if curr == start {
                    // Closed loop detected! Reject immediately if any cells remain outside it
                    if visited < total_non_obstructed {
                        return true;
                    }
                    break;
                }
            }
        }
    }

    false
}

fn is_single_loop(grid: &[Trace], width: usize) -> bool {
    let total_pipes = grid
        .iter()
        .filter(|g| !matches!(g, Trace::Obstructed | Trace::Damaged))
        .count();

    let Some(start) = grid
        .iter()
        .position(|g| !matches!(g, Trace::Obstructed | Trace::Damaged))
    else {
        return false;
    };

    let mut visited = 0;
    let mut prev = usize::MAX;
    let mut curr = start;

    loop {
        visited += 1;
        // Neighbors in [top, bottom, right, left] order matching your Display chars:
        // '|' = top/bottom, '-' = right/left, 'F' = bottom/right, '7' = bottom/left,
        // 'L' = top/right, 'J' = top/left
        let exits = match grid[curr] {
            Trace::Vertical => [curr - width, curr + width],
            Trace::Horizontal => [curr + 1, curr - 1],
            Trace::TopLeft => [curr + width, curr + 1], // 'F'
            Trace::TopRight => [curr + width, curr - 1], // '7'
            Trace::BottomLeft => [curr - width, curr + 1], // 'L'
            Trace::BottomRight => [curr - width, curr - 1], // 'J'
            _ => return false,
        };

        let next = if exits[0] == prev { exits[1] } else { exits[0] };
        prev = curr;
        curr = next;

        if curr == start {
            break;
        }
        if visited > total_pipes {
            return false;
        }
    }

    visited == total_pipes
}

const CANDIDATES: [Trace; 6] = [
    Trace::Horizontal,
    Trace::Vertical,
    Trace::TopLeft,
    Trace::TopRight,
    Trace::BottomLeft,
    Trace::BottomRight,
];
use std::collections::VecDeque;

/// Flood-fills from the first `Damaged` cell to collect all indices in that single hole.
fn get_first_hole(grid: &[Trace], width: usize) -> Vec<usize> {
    let Some(start) = grid.iter().position(|g| matches!(g, Trace::Damaged)) else {
        return Vec::new();
    };
    let mut hole = Vec::new();
    let mut seen = vec![false; grid.len()];
    let mut q = VecDeque::from([start]);
    seen[start] = true;

    while let Some(u) = q.pop_front() {
        hole.push(u);
        for v in [u - width, u + width, u + 1, u - 1] {
            if !seen[v] && matches!(grid[v], Trace::Damaged) {
                seen[v] = true;
                q.push_back(v);
            }
        }
    }
    hole
}

fn try_finish_grid(
    grid: &[Trace],
    width: usize,
    last_placed: Option<usize>,
    hole: &[usize],
) -> Option<Vec<Trace>> {
    let mut new_grid = grid.to_vec();
    complete_grid(&mut new_grid, width);

    if is_impossible_grid(&new_grid, width, None) {
        return None;
    }

    // If no active hole is passed, grab the next remaining hole on the board
    let owned_hole;
    let active_hole = if hole.is_empty() {
        owned_hole = get_first_hole(&new_grid, width);
        &owned_hole
    } else {
        hole
    };

    // Base case: no Damaged cells left anywhere on the grid
    if active_hole.is_empty() {
        return if is_single_loop(&new_grid, width) {
            Some(new_grid)
        } else {
            None
        };
    }

    // Pick next Damaged cell INSIDE the current hole only (preferring neighbor of last_placed)
    let next_idx = last_placed
        .and_then(|last| {
            [last - width, last + width, last + 1, last - 1]
                .into_iter()
                .find(|idx| active_hole.contains(idx) && matches!(new_grid[*idx], Trace::Damaged))
        })
        .or_else(|| {
            active_hole
                .iter()
                .copied()
                .find(|&idx| matches!(new_grid[idx], Trace::Damaged))
        });

    // Current hole is completely filled! Lock it in and move to the next hole.
    let Some(i) = next_idx else {
        return try_finish_grid(&new_grid, width, None, &[]);
    };

    for &t in &CANDIDATES {
        new_grid[i] = t;
        if !is_impossible_grid(&new_grid, width, Some(i))
            && let Some(solved) = try_finish_grid(&new_grid, width, Some(i), active_hole)
        {
            return Some(solved);
        }
    }

    None
}

pub fn part2(data: &ParsedData, grid: &Vec<Trace>) -> Option<usize> {
    let new_grid_test = try_finish_grid(grid, data.width, None, &[]);
    if new_grid_test.is_none() {
        println!("Failed filling grid.");
        return None;
    }
    let new_grid = new_grid_test.unwrap();

    for line in new_grid.iter().chunks(data.width).into_iter() {
        for cell in line {
            print!("{}", cell);
        }
        println!();
    }

    let p2_val: usize = new_grid
        .iter()
        .enumerate()
        .filter(|(_, g)| !matches!(g, Trace::Obstructed | Trace::Damaged))
        .map(|(i, g)| {
            let x: usize = i % data.width - 1;
            let y: usize = i / data.width - 1;
            let factor: usize = 1 + y + 1000 * x;
            (match g {
                Trace::Vertical => 2,
                Trace::Horizontal => 3,
                Trace::TopLeft => 5,
                Trace::TopRight => 7,
                Trace::BottomLeft => 11,
                Trace::BottomRight => 13,
                _ => 0,
            }) * factor
        })
        .sum();

    Some(p2_val)
}
