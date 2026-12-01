pub struct ParsedData {
    pub numbers: Vec<u16>,
}

pub fn parse(input: &str) -> ParsedData {
    let numbers: Vec<u16> = input
        .lines()
        .filter_map(|line| line.parse::<u16>().ok())
        .collect();

    ParsedData { numbers }
}

pub fn part1(data: &ParsedData) -> (i64, ()) {
    let p1_val = 5;

    (p1_val, ())
}

pub fn part2(data: &ParsedData, _ctx: &()) -> Option<i64> {
    Some(15)
}
