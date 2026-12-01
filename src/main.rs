mod days;
use clap::Parser;
use std::println;

use days::{day1, day10, day11, day12, day2, day3, day4, day5, day6, day7, day8, day9};

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    day: Option<u8>,
    // #[arg(short, long)]
    // part: Option<u8>,
    // #[arg(long)]
    // test: bool,
}

fn main() {
    let args = Args::parse();
    match args.day {
        Some(day) => solve_day(day),
        None => solve_all(),
    }
}

fn solve_all() {
    for day in 1..=12 {
        solve_day(day);
    }
}

fn solve_day(day: u8) {
    match day {
        1 => day1::solve(),
        2 => day2::solve(),
        3 => day3::solve(),
        4 => day4::solve(),
        5 => day5::solve(),
        6 => day6::solve(),
        7 => day7::solve(),
        8 => day8::solve(),
        9 => day9::solve(),
        10 => day10::solve(),
        11 => day11::solve(),
        12 => day12::solve(),
        _ => println!("Invalid day. Please provide a day between 1 and 12."),
    }
}
