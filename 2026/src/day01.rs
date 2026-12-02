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

pub fn part1(data: &ParsedData) -> (u64, Vec<u8>) {
    let mut array = vec![0; 1000];

    for i in data.numbers.iter() {
        array[*i as usize] += 1;
    }

    let mut find_and_remove_max = || {
        array
            .iter_mut()
            .enumerate()
            .max_by(|x, y| x.1.cmp(&y.1))
            .map(|(x, y)| {
                let temp = *y;
                *y = 0;
                (x, temp)
            })
            .unwrap_or((0, 0))
    };

    let first = find_and_remove_max();
    let second = find_and_remove_max();
    let third = find_and_remove_max();

    let p1_val = (first.0 as u64) * (second.0 as u64) * (third.0 as u64);

    (p1_val, array)
}

pub fn part2(_data: &ParsedData, array: &Vec<u8>) -> u64 {
    let mut array = array.as_slice().to_owned();

    let mut find_and_remove_min = || {
        array
            .iter_mut()
            .enumerate()
            .filter(|(_, x)| **x > 0)
            .min_by(|x, y| x.1.cmp(&y.1))
            .map(|(x, y)| {
                let temp = *y;
                *y = 0;
                (x, temp)
            })
            .unwrap_or((0, 0))
    };

    let first = find_and_remove_min();
    let second = find_and_remove_min();
    let third = find_and_remove_min();

    (first.0 as u64) * (second.0 as u64) * (third.0 as u64)
}
