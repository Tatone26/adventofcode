pub struct ParsedData {
    pub numbers: Vec<i64>,
    pub target: i64,
}

pub fn parse(input: &str) -> ParsedData {
    let numbers: Vec<i64> = input
        .lines()
        .filter_map(|line| line.trim().parse::<i64>().ok())
        .collect();

    ParsedData {
        numbers,
        target: 2020,
    }
}

pub fn part1(data: &ParsedData) -> (i64, ()) {
    let mut p1_val = 0;

    (p1_val, ())
}

pub fn part2(data: &ParsedData, _ctx: &()) -> Option<i64> {
    None
}
