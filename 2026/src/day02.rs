pub struct ParsedData {
    pub program: Vec<u8>,
}

pub fn parse(input: &str) -> ParsedData {
    let program = input.lines().next().unwrap().as_bytes().into();

    ParsedData { program }
}

#[inline(always)]
const fn char_to_number(c: &u8) -> u8 {
    match c {
        b'r' => 1,
        b'o' => 2,
        b'y' => 3,
        b'g' => 4,
        b'b' => 5,
        b'v' => 6,
        _ => 0,
    }
}

pub fn part1(data: &ParsedData) -> (u64, ()) {
    let first_n = char_to_number(&data.program[0]);
    let first_move = if first_n == 0 { 6 } else { first_n - 1 };
    let p1_val: u64 = data
        .program
        .iter()
        .map(char_to_number)
        .fold(1u64, |acc, x| {
            let y = (acc % 6) as u8;
            acc + if y > x { y - x } else { y + 6 - x } as u64 // diff between x and y, in [1, 6]
        });

    (p1_val + first_move as u64, ())
}

#[inline(always)]
const fn char_to_order(c: &u8) -> u8 {
    match c {
        b'r' => 1,
        b'o' => 6,
        b'y' => 5,
        b'g' => 4,
        b'b' => 3,
        b'v' => 2,
        _ => 0,
    }
}

pub fn part2(data: &ParsedData, _ctx: &()) -> Option<usize> {
    // Hypothesis : there are other 'r' in the program. Otherwise, it breaks.

    // 'perfect' order : r v b g y o
    let mut quick_hash: u8 = 0;

    // This is the quickest method as we can realise we just need to find the
    // 'farthest' char, which hopefully is 'o'
    for i in data.program.iter() {
        let c = char_to_order(i);
        quick_hash |= 1 << c;
        if *i == b'o' {
            break;
        }
    }

    /* data.program
    .iter()
    .map(char_to_order) // only 1-6
    .for_each(|x| quick_hash |= 1 << x); */

    let max_order = 7 - quick_hash.leading_zeros() as usize; // 'biggest' char (via char_to_order logic)

    // let uniques = quick_hash.count_ones() as usize; // number of different chars in program
    // let missing = max_order - uniques; // number of chars missing in the 'perfect' order, between r and max_order

    // magic formula : we add 6 each time a char repeats, and 5 for the changes... unless some chars are missing
    // below are the steps I took to simplify it:
    // let distance: usize = (data.program.len() - uniques + 1) * 6 + 5 * (uniques - 1) - missing;
    // let distance: usize = 6 * data.program.len() - uniques + 1 - missing;

    let distance: usize = 6 * data.program.len() + 1 - max_order;
    Some(distance)
}
