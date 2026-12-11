//! This runner has been created fully by LLM.
//! The code for each days hasn't AT ALL. I'm doing everything by hand.
//! (or at least I tried, some small parts may come from LLMs because I
//! dont have as much time to spend on those problems as I would like)

use std::env;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::fs;
use std::hint::black_box;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
// mod day12;

// ============================================================================
// 1. Core Solution Abstraction
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Solution {
    None,
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(i128),
    Isize(isize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
    Usize(usize),
    Str(String),
}

impl Display for Solution {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Solution::None => write!(f, "—"),
            Solution::I8(x) => x.fmt(f),
            Solution::I16(x) => x.fmt(f),
            Solution::I32(x) => x.fmt(f),
            Solution::I64(x) => x.fmt(f),
            Solution::I128(x) => x.fmt(f),
            Solution::Isize(x) => x.fmt(f),
            Solution::U8(x) => x.fmt(f),
            Solution::U16(x) => x.fmt(f),
            Solution::U32(x) => x.fmt(f),
            Solution::U64(x) => x.fmt(f),
            Solution::U128(x) => x.fmt(f),
            Solution::Usize(x) => x.fmt(f),
            Solution::Str(x) => x.fmt(f),
        }
    }
}

macro_rules! impl_from_num {
    ($($type_:ident => $kind_:ident),*) => {
        $(
            impl From<$type_> for Solution {
                #[inline]
                fn from(val: $type_) -> Self {
                    Solution::$kind_(val)
                }
            }
        )*
    };
}

impl_from_num!(
    i8 => I8, i16 => I16, i32 => I32, i64 => I64, i128 => I128, isize => Isize,
    u8 => U8, u16 => U16, u32 => U32, u64 => U64, u128 => U128, usize => Usize
);

impl From<String> for Solution {
    #[inline]
    fn from(s: String) -> Self {
        Solution::Str(s)
    }
}

impl From<&str> for Solution {
    #[inline]
    fn from(s: &str) -> Self {
        Solution::Str(s.to_owned())
    }
}

impl<T: Into<Solution>> From<Option<T>> for Solution {
    #[inline]
    fn from(opt: Option<T>) -> Self {
        match opt {
            Some(val) => val.into(),
            None => Solution::None,
        }
    }
}

// ============================================================================
// 2. Benchmarking Engine & Trait Abstraction
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub struct TimingStats {
    pub min: Duration,
    pub median: Duration,
    pub mean: Duration,
}

pub struct BenchmarkResult {
    pub day: u8,
    pub p1: Solution,
    pub p2: Solution,
    pub parse_stats: TimingStats,
    pub p1_stats: TimingStats,
    pub p2_stats: Option<TimingStats>,
    pub compute_median: Duration,
    pub total_median: Duration,
}

pub trait DayRunner {
    fn run(&self, input: &str, warmup: usize, samples: usize) -> BenchmarkResult;
}

struct DaySolver<T, C, P, F1, F2, S1, S2>
where
    P: Fn(&str) -> T,
    F1: Fn(&T) -> (S1, C),
    F2: Fn(&T, &C) -> S2,
    S1: Into<Solution>,
    S2: Into<Solution>,
{
    day: u8,
    parse: P,
    part1: F1,
    part2: F2,
}

impl<T, C, P, F1, F2, S1, S2> DayRunner for DaySolver<T, C, P, F1, F2, S1, S2>
where
    P: Fn(&str) -> T,
    F1: Fn(&T) -> (S1, C),
    F2: Fn(&T, &C) -> S2,
    S1: Into<Solution>,
    S2: Into<Solution>,
{
    fn run(&self, input: &str, warmup: usize, samples: usize) -> BenchmarkResult {
        // 1. Benchmark Parsing
        for _ in 0..warmup {
            black_box((self.parse)(black_box(input)));
        }
        let mut parse_samples = Vec::with_capacity(samples);
        let mut parsed_data = None;

        for i in 0..samples {
            let start = Instant::now();
            let parsed = (self.parse)(black_box(input));
            let elapsed = start.elapsed();
            if i == 0 {
                parsed_data = Some(parsed);
            } else {
                black_box(parsed);
            }
            parse_samples.push(elapsed);
        }
        let parse_stats = compute_stats(&mut parse_samples);
        let parsed_data = parsed_data.unwrap_or_else(|| (self.parse)(input));

        // 2. Benchmark Part 1
        for _ in 0..warmup {
            black_box((self.part1)(black_box(&parsed_data)));
        }
        let mut p1_samples = Vec::with_capacity(samples);
        let mut p1_sol = Solution::None;
        let mut context = None;

        for i in 0..samples {
            let start = Instant::now();
            let (sol, ctx) = (self.part1)(black_box(&parsed_data));
            let elapsed = start.elapsed();
            if i == 0 {
                p1_sol = sol.into();
                context = Some(ctx);
            } else {
                black_box((sol, ctx));
            }
            p1_samples.push(elapsed);
        }
        let p1_stats = compute_stats(&mut p1_samples);
        let context = context.unwrap_or_else(|| (self.part1)(&parsed_data).1);

        // 3. Benchmark Part 2 (probe first, then warm up before timed samples)
        let probe_start = Instant::now();
        let probe_p2: Solution = (self.part2)(black_box(&parsed_data), black_box(&context)).into();
        let probe_elapsed = probe_start.elapsed();

        let (p2_sol, p2_stats) = if probe_p2 == Solution::None {
            (Solution::None, None)
        } else if warmup == 0 {
            let mut p2_samples = Vec::with_capacity(samples);
            p2_samples.push(probe_elapsed);
            for _ in 1..samples {
                let start = Instant::now();
                let res = (self.part2)(black_box(&parsed_data), black_box(&context));
                let elapsed = start.elapsed();
                black_box(res);
                p2_samples.push(elapsed);
            }
            (probe_p2, Some(compute_stats(&mut p2_samples)))
        } else {
            for _ in 0..warmup {
                black_box((self.part2)(black_box(&parsed_data), black_box(&context)));
            }
            let mut p2_samples = Vec::with_capacity(samples);
            for _ in 0..samples {
                let start = Instant::now();
                let res = (self.part2)(black_box(&parsed_data), black_box(&context));
                let elapsed = start.elapsed();
                black_box(res);
                p2_samples.push(elapsed);
            }
            (probe_p2, Some(compute_stats(&mut p2_samples)))
        };

        let compute_median = p1_stats.median + p2_stats.map_or(Duration::ZERO, |s| s.median);
        let total_median = parse_stats.median + compute_median;

        BenchmarkResult {
            day: self.day,
            p1: p1_sol,
            p2: p2_sol,
            parse_stats,
            p1_stats,
            p2_stats,
            compute_median,
            total_median,
        }
    }
}

#[inline]
fn compute_stats(samples: &mut [Duration]) -> TimingStats {
    samples.sort_unstable();
    let min = samples[0];
    let median = samples[samples.len() / 2];
    let total_nanos: u128 = samples.iter().map(|d| d.as_nanos()).sum();
    let mean = Duration::from_nanos((total_nanos / samples.len() as u128) as u64);

    TimingStats { min, median, mean }
}

fn make_runner<T, C, P, F1, F2, S1, S2>(
    day: u8,
    parse: P,
    part1: F1,
    part2: F2,
) -> Box<dyn DayRunner>
where
    T: 'static,
    C: 'static,
    P: Fn(&str) -> T + 'static,
    F1: Fn(&T) -> (S1, C) + 'static,
    F2: Fn(&T, &C) -> S2 + 'static,
    S1: Into<Solution> + 'static,
    S2: Into<Solution> + 'static,
{
    Box::new(DaySolver {
        day,
        parse,
        part1,
        part2,
    })
}

// ============================================================================
// 3. Main CLI & Runner
// ============================================================================

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!(
            "\x1b[1;31mUsage:\x1b[0m cargo run [--release] [-- [DAYS...] [all] [--bench] [--test]]"
        );
        return;
    }

    let is_bench = args
        .iter()
        .any(|a| a == "--bench" || a == "-bench" || a == "-mean");
    let is_test = args.iter().any(|a| a == "--test" || a == "-t");

    let runs_per_day = if is_bench { 500 } else { 1 };
    let warmup_runs = if is_bench { 10 } else { 0 };

    let days_to_run = parse_selected_days(&args);
    if days_to_run.is_empty() {
        eprintln!("\x1b[1;31mError:\x1b[0m No valid day numbers (1..=12) provided.");
        return;
    }

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    let _ = write!(out, "\x1b[2J\x1b[H");
    let _ = out.flush();

    let mut total_duration = Duration::ZERO;
    let mut total_compute_duration = Duration::ZERO;
    let mut last_clipboard_str = String::new();

    for day in days_to_run {
        let (runner, input_file) = match get_day_runner(day, is_test) {
            Some(entry) => entry,
            None => {
                let _ = out.flush();
                eprintln!(
                    "\x1b[33m[Day {:02}] Solver not implemented yet. Skipping.\x1b[0m",
                    day
                );
                continue;
            }
        };

        let input_content = match load_or_create_input(day, &input_file, &mut out) {
            Some(content) => content,
            None => continue,
        };

        let res = runner.run(&input_content, warmup_runs, runs_per_day);

        let test_label = if is_test { " (TEST)" } else { "" };
        let _ = writeln!(
            out,
            "\x1b[1m=== Day {:02}{} ===\x1b[0m",
            res.day, test_label
        );
        let _ = writeln!(out, "  · Part 1: \x1b[1;32m{}\x1b[0m", res.p1);
        let _ = writeln!(out, "  · Part 2: \x1b[1;32m{}\x1b[0m", res.p2);

        if is_bench {
            let _ = writeln!(
                out,
                "Parse:  \x1b[33m{:.3?}\x1b[0m \x1b[2m[min: {:.3?}, mean: {:.3?}]\x1b[0m",
                res.parse_stats.median, res.parse_stats.min, res.parse_stats.mean
            );
            let _ = writeln!(
                out,
                "Part 1: \x1b[33m{:.3?}\x1b[0m \x1b[2m[min: {:.3?}, mean: {:.3?}]\x1b[0m",
                res.p1_stats.median, res.p1_stats.min, res.p1_stats.mean
            );
            if let Some(p2_s) = res.p2_stats {
                let _ = writeln!(
                    out,
                    "Part 2: \x1b[33m{:.3?}\x1b[0m \x1b[2m[min: {:.3?}, mean: {:.3?}]\x1b[0m",
                    p2_s.median, p2_s.min, p2_s.mean
                );
            }
        } else {
            let _ = writeln!(out, "Parse:  \x1b[33m{:.3?}\x1b[0m", res.parse_stats.median);
            let _ = writeln!(out, "Part 1: \x1b[33m{:.3?}\x1b[0m", res.p1_stats.median);
            if let Some(p2_s) = res.p2_stats {
                let _ = writeln!(out, "Part 2: \x1b[33m{:.3?}\x1b[0m", p2_s.median);
            }
        }

        let _ = writeln!(
            out,
            "Total:  \x1b[1;36m{:.3?}\x1b[0m \x1b[2m(\x1b[33m{:.3?}\x1b[0m computing)\x1b[0m\n",
            res.total_median, res.compute_median
        );

        total_duration += res.total_median;
        total_compute_duration += res.compute_median;

        last_clipboard_str = match &res.p2 {
            Solution::None => res.p1.to_string(),
            p2 => p2.to_string(),
        };
    }

    let _ = writeln!(
        out,
        "Total Execution Time: \x1b[1;36m{:.3?}\x1b[0m \x1b[2m(\x1b[33m{:.3?}\x1b[0m computing)\x1b[0m",
        total_duration, total_compute_duration
    );
    let _ = out.flush();

    if !last_clipboard_str.is_empty() && last_clipboard_str != "—" {
        copy_to_clipboard(&last_clipboard_str);
    }
}

fn load_or_create_input<W: Write>(day: u8, input_file: &str, out: &mut W) -> Option<String> {
    if let Ok(content) = fs::read_to_string(input_file) {
        return Some(content);
    }

    let _ = out.flush();
    eprintln!(
        "\x1b[1;33m[Day {:02}] WARNING:\x1b[0m Input file `\x1b[1m{}\x1b[0m` was not found.",
        day, input_file
    );
    eprint!("Create an empty `{}` now? [y/N]: ", input_file);
    let _ = io::stderr().flush();

    let mut answer = String::new();
    if io::stdin().read_line(&mut answer).is_err() {
        return None;
    }

    let trimmed = answer.trim();
    if trimmed.eq_ignore_ascii_case("y") || trimmed.eq_ignore_ascii_case("yes") {
        if let Some(parent) = Path::new(input_file).parent()
            && let Err(err) = fs::create_dir_all(parent)
        {
            eprintln!(
                "\x1b[1;31m[Day {:02}] Error:\x1b[0m Could not create directory `{}`: {}",
                day,
                parent.display(),
                err
            );
            return None;
        }

        match fs::write(input_file, "") {
            Ok(()) => {
                eprintln!(
                    "\x1b[1;32m[Day {:02}] Created empty file `{}`.\x1b[0m\n",
                    day, input_file
                );
                Some(String::new())
            }
            Err(err) => {
                eprintln!(
                    "\x1b[1;31m[Day {:02}] Error:\x1b[0m Failed to create `{}`: {}",
                    day, input_file, err
                );
                None
            }
        }
    } else {
        eprintln!("\x1b[2m[Day {:02}] Skipped.\x1b[0m\n", day);
        None
    }
}

fn parse_selected_days(args: &[String]) -> Vec<u8> {
    if args.iter().any(|a| a == "all") {
        return (1..=12).collect();
    }

    args.iter()
        .filter(|a| !a.starts_with('-'))
        .filter_map(|a| a.parse::<u8>().ok())
        .filter(|&day| (1..=25).contains(&day))
        .collect()
}

fn get_day_runner(day: u8, is_test: bool) -> Option<(Box<dyn DayRunner>, String)> {
    let filename = if is_test {
        format!("input/test_day{day}.txt")
    } else {
        format!("input/day{day}.txt")
    };

    let runner: Box<dyn DayRunner> = match day {
        1 => make_runner(1, day01::parse, day01::part1, day01::part2),
        2 => make_runner(2, day02::parse, day02::part1, day02::part2),
        3 => make_runner(3, day03::parse, day03::part1, day03::part2),
        4 => make_runner(4, day04::parse, day04::part1, day04::part2),
        5 => make_runner(5, day05::parse, day05::part1, day05::part2),
        6 => make_runner(6, day06::parse, day06::part1, day06::part2),
        7 => make_runner(7, day07::parse, day07::part1, day07::part2),
        8 => make_runner(8, day08::parse, day08::part1, day08::part2),
        9 => make_runner(9, day09::parse, day09::part1, day09::part2),
        10 => make_runner(10, day10::parse, day10::part1, day10::part2),
        11 => make_runner(11, day11::parse, day11::part1, day11::part2),

        _ => return None,
    };

    Some((runner, filename))
}

fn copy_to_clipboard(text: &str) {
    let (tool, args): (&str, &[&str]) = if env::var_os("WAYLAND_DISPLAY").is_some() {
        ("wl-copy", &[])
    } else {
        ("xclip", &["-selection", "clipboard"])
    };

    let mut child = match Command::new(tool)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => return,
    };

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    let _ = child.wait();
}
