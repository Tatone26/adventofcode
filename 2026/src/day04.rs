pub struct ParsedData {
    pub lines: Vec<String>,
}

pub fn parse(input: &str) -> ParsedData {
    let lines = input.lines().map(|s| s.trim().to_string()).collect();
    ParsedData { lines }
}

fn find_best_program_len(line: &str) -> usize {
    let n = line.len();
    let mut min_size = 1;
    let mut correct_program = false;
    while !correct_program && min_size < n {
        correct_program = true;
        for i in 0..min_size {
            let mut char_to_check = line.chars().nth(i).unwrap_or('?');
            for c in line
                .chars()
                .skip(i + min_size)
                .step_by(min_size)
                .filter(|&c| c != '?')
            {
                if char_to_check == '?' {
                    char_to_check = c;
                } else if c != char_to_check {
                    correct_program = false;
                    min_size += 1;
                    break;
                } // else correct.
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
    let line: String = data.lines.iter().flat_map(|s| s.chars()).collect();
    let p2_val = find_best_program_len(&line).max(1);
    Some(p2_val)
}

// 8205 : too high
