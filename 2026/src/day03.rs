// use rayon::prelude::*;

use itertools::Itertools;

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
        .flat_map(|s| s.bytes().map(|c| c == b'#'))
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
    // For each tree, we need to check all the next ones.
    // Lets pre-compute some helper data, which is looking at trees line by line:
    let trees_per_line: Vec<(usize, Vec<(usize, usize)>)> = data // (y, &[(pos, x)])
        .trees
        .iter()
        .map(|&pos| (pos, pos % data.width, pos / data.width))
        .chunk_by(|a| a.2)
        .into_iter()
        .map(|(y, row)| (y, row.map(|(pos, x, _)| (pos, x)).collect()))
        .collect();

    let p2_val: u64 = trees_per_line // iterate on all trees
        .iter()
        .enumerate()
        // .flat_map_iter(|(line_idx, (y, line))| {
        .flat_map(|(line_idx, (y, line))| {
            let below_lines = &trees_per_line[line_idx + 1..]; // we will look at the next lines only
            line.iter().map(move |&(pos, x)| {
                // for all the trees in this line
                // ^ outer loop ^
                // v inner loop v
                below_lines
                    .iter() // iter on all trees of below lines
                    .take_while(|(ay, _)| ay - y <= x) // stop when left corner - dependant on ay - would leave the grid (negative)
                    .flat_map(|(ay, row)| {
                        let dy = ay - y;
                        row.iter()
                            .skip_while(|&&(_, ax)| ax <= x)
                            .take_while(move |&&(_, ax)| {
                                // inside a given row, dx only grows. So when too big, just stop.
                                // Also here, we ensure all 4 corners are within grid bounds
                                let dx = ax - x;
                                y + dx + dy < data.height && x - dy + dx < data.width
                            })
                            .filter(move |&&(_, ax)| {
                                // check if the two last corners are actual trees or not
                                let dx = ax - x;
                                data.grid[pos + dx * data.width - dy]
                                    && data.grid[pos + dx * data.width - dy + dx + dy * data.width]
                            })
                    })
                    .count() as u64
            })
        })
        .sum();

    Some(p2_val + ctx)
}
