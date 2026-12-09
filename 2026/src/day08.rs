pub struct ParsedData {
    pub seed: Vec<u8>,
    pub start: usize,
    pub length: usize,
}

pub fn parse(input: &str) -> ParsedData {
    let mut lines = input.lines().map(|s| s.trim()).filter(|s| !s.is_empty());
    let seed = lines
        .next()
        .unwrap()
        .split_ascii_whitespace()
        .last()
        .unwrap()
        .as_bytes()
        .to_vec();
    let start = lines
        .next()
        .unwrap()
        .split_ascii_whitespace()
        .last()
        .unwrap()
        .parse()
        .unwrap_or(0);
    let length = lines
        .next()
        .unwrap()
        .split_ascii_whitespace()
        .last()
        .unwrap()
        .parse()
        .unwrap_or(0);

    ParsedData {
        seed,
        start,
        length,
    }
}

pub fn part1(data: &ParsedData) -> (String, ()) {
    let mut total_length = data.seed.len();
    let mut current_seed = data.seed.clone();
    let mut step = 1;
    let start = data.start;
    let end = start + data.length;
    // we can compute the step N we need to get to :
    let rough = (2 * (end - total_length)).isqrt(); // min N
    let mut n = rough;
    while end > total_length + (n * (n + 1)) / 2 {
        n += 1;
    }
    println!("N part 1: {}", n);

    while data.start + data.length > total_length {
        current_seed.clone()[(step - 1)..(step + step - 1)]
            .iter()
            .rev()
            .for_each(|c| current_seed.push(*c));
        total_length += step;
        step += 1;
    }

    (
        String::from_utf8(current_seed[(data.start - 1)..(data.start + data.length - 1)].to_vec())
            .unwrap(),
        (),
    )
}

pub fn part2(data: &ParsedData, _ctx: &()) -> Option<String> {
    let l0 = data.seed.len();
    let mut current_seed = data.seed.clone();
    let mut step = 1;
    let start = data.start + 100_000_000_000_000;
    let end = start + data.length;

    // Smallest N such that L0 + N*(N+1)/2 >= end
    let target = end.saturating_sub(l0);
    let mut n = (2 * target).isqrt();
    while n * (n + 1) / 2 < target {
        n += 1;
    }

    // Step N reads indices (N - 1)..(2 * N - 1), so we only build up to 2 * N
    let size_objective = (2 * n).max(l0);
    while current_seed.len() < size_objective {
        let rev_chunk: Vec<u8> = current_seed[(step - 1)..(2 * step - 1)]
            .iter()
            .copied()
            .rev()
            .collect();
        current_seed.extend_from_slice(&rev_chunk);
        step += 1;
    }

    // TO DO:
    let mut out = String::with_capacity(data.length);

    for pos in (start - 1)..(end - 1) {
        let mut idx = pos;
        while idx >= current_seed.len() {
            let d = idx - l0;
            // Smallest k such that k * (k + 1) / 2 > d
            let mut k = (2 * d).isqrt();
            while k * (k + 1) / 2 <= d {
                k += 1;
            }
            // Offset inside step k (0..k)
            let off = d - (k - 1) * k / 2;
            // Step k copies (k-1)..(2*k-1) in reverse
            idx = (2 * k - 2) - off;
        }
        out.push(current_seed[idx] as char);
    }

    Some(out)
}
