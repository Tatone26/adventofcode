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
    let mut array: [u8; 1000] = [0; 1000];

    for i in data.numbers.iter() {
        array[*i as usize] += 1;
    }

    let first = array
        .iter_mut()
        .enumerate()
        .max_by(|x, y| x.1.cmp(&y.1))
        .map(|(x, y)| {
            let temp = *y;
            *y = 0;
            (x, temp)
        })
        .unwrap_or((0, 0));

    let second = array
        .iter_mut()
        .enumerate()
        .max_by(|x, y| x.1.cmp(&y.1))
        .map(|(x, y)| {
            let temp = *y;
            *y = 0;
            (x, temp)
        })
        .unwrap_or((0, 0));

    let third = array
        .iter_mut()
        .enumerate()
        .max_by(|x, y| x.1.cmp(&y.1))
        .map(|(x, y)| {
            let temp = *y;
            *y = 0;
            (x, temp)
        })
        .unwrap_or((0, 0));

    let p1_val = first.0 as i64 * second.0 as i64 * third.0 as i64;

    (p1_val, ())
}

pub fn part2(data: &ParsedData, _ctx: &()) -> i64 {
    let mut array: [u8; 1000] = [0; 1000];

    for i in data.numbers.iter() {
        array[*i as usize] += 1;
    }

    let first = array
        .iter_mut()
        .enumerate()
        .filter(|(_, x)| **x > 0)
        .min_by(|x, y| x.1.cmp(&y.1))
        .map(|(x, y)| {
            let temp = *y;
            *y = 0;
            (x, temp)
        })
        .unwrap_or((0, 0));

    array[first.0] = 0;

    let second = array
        .iter_mut()
        .enumerate()
        .filter(|(_, x)| **x > 0)
        .min_by(|x, y| x.1.cmp(&y.1))
        .map(|(x, y)| {
            let temp = *y;
            *y = 0;
            (x, temp)
        })
        .unwrap_or((0, 0));

    let third = array
        .iter_mut()
        .enumerate()
        .filter(|(_, x)| **x > 0)
        .min_by(|x, y| x.1.cmp(&y.1))
        .map(|(x, y)| {
            let temp = *y;
            *y = 0;
            (x, temp)
        })
        .unwrap_or((0, 0));

    first.0 as i64 * second.0 as i64 * third.0 as i64
}
