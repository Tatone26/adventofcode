pub struct ParsedData {
    pub groups: Vec<String>,
}

pub fn parse(input: &str) -> ParsedData {
    let lines = input
        .split("\n\n")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    ParsedData { groups: lines }
}

pub fn part1(data: &ParsedData) -> (u32, ()) {
    let mut p1_val = 0;

    for g in data.groups.iter() {
        let mut value: u32 = 0;
        g.chars()
            .filter(|c| c.is_ascii_lowercase())
            .for_each(|c| value |= 1 << (c as u8 - 'a' as u8));
        p1_val += value.count_ones();
    }

    (p1_val, ())
}

pub fn part2(data: &ParsedData, _ctx: &()) -> u32 {
    let mut p2_val = 0;

    for g in data.groups.iter() {
        let mut value: u32 = u32::MAX;

        g.lines().for_each(|s| {
            let mut temp = 0;
            s.chars()
                .filter(|c| c.is_ascii_lowercase())
                .for_each(|c| temp |= 1 << (c as u8 - 'a' as u8));
            value &= temp;
        });

        p2_val += value.count_ones();
    }

    p2_val
}
