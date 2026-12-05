// use rayon::prelude::*;

pub struct ParsedData {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<bool>,
    pub trees: Vec<usize>,
}

pub fn parse(input: &str) -> ParsedData {
    let lines: Vec<&str> = input
        .lines()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let height = lines.len();
    let width = lines[0].len();

    let grid: Vec<bool> = lines
        .iter()
        .flat_map(|s| s.chars().map(|c| c == '#'))
        .collect();

    let trees: Vec<usize> = grid
        .iter()
        .enumerate()
        .filter_map(|(i, &is_tree)| is_tree.then_some(i))
        .collect();

    ParsedData {
        width,
        height,
        grid,
        trees,
    }
}

pub fn part1(data: &ParsedData) -> (u64, u64) {
    let p1_val = data
        .trees
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            let row = x / data.width;
            data.trees[i + 1..]
                .iter()
                .take_while(|&&a| a / data.width == row) // iterate on the trees that are on the same line
                .filter(|&&a| {
                    // for each pair, check if the two other corners exist
                    let d = a - x;
                    x + d * data.width < data.grid.len()
                        && data.grid[x + d * data.width]
                        && data.grid[x + d * data.width + d]
                })
                .count() as u64
        })
        .sum();
    (p1_val, p1_val)
}

pub fn part2(data: &ParsedData, ctx: &u64) -> Option<u64> {
    let p2_val: u64 = data
        .trees
        // .par_iter()
        .iter()
        .enumerate()
        .map(|(i, &pos)| {
            let x = pos % data.width;
            let y = pos / data.width;

            data.trees[i + 1..] // take all the next trees
                .iter()
                .skip_while(|&&a| a / data.width == y)
                .take_while(|&&a| a / data.width - y <= x) // bc by construction i > j => y_i > y_j
                .filter(|&&a| {
                    let ax = a % data.width;
                    let ay = a / data.width;

                    if ax <= x {
                        return false;
                    }

                    let dx = ax - x;
                    let dy = ay - y; // necessarily >= 0 by construction, will grow too

                    // we do have dy + y <= x here
                    // Ensure the other two rotated potential corners stay within grid bounds
                    y + dx + dy < data.height
                        && x - dy + dx < data.width
                        && data.grid[pos + dx * data.width - dy]
                        && data.grid[pos + dx * data.width - dy + dx + dy * data.width]
                })
                .count() as u64
        })
        .sum();

    Some(p2_val + ctx)
}
