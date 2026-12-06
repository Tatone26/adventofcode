use itertools::Itertools;

pub struct ParsedData {
    pub lines: Vec<Vec<u8>>,
}

pub fn parse(input: &str) -> ParsedData {
    let lines: Vec<Vec<u8>> = input
        .lines()
        .map(|s| s.trim().as_bytes().to_vec())
        .collect();
    ParsedData { lines }
}

fn find_best_program_len(line: &[u8]) -> usize {
    let n = line.len();
    let mut min_size = 1;
    let mut correct_program = false;
    while !correct_program && min_size < n {
        correct_program = true;
        let size_to_test = min_size;
        for i in 0..size_to_test {
            let ok = line[i..]
                .iter()
                .step_by(min_size)
                .filter(|&&c| c != b'?')
                .all_equal();
            if !ok {
                min_size += 1;
                correct_program = false;
                break;
            }
        }
    }

    min_size
}

pub fn part1(data: &ParsedData) -> (usize, ()) {
    let p1_val = data
        .lines
        .iter()
        .map(|s| find_best_program_len(s).max(1))
        .sum();

    (p1_val, ())
}

pub fn part2(data: &ParsedData, _ctx: &()) -> Option<usize> {
    let line = data.lines.concat();
    let p2_val = find_best_program_len(&line).max(1);
    Some(p2_val)
}
