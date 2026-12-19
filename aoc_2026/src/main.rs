use std::fs;

use crate::{
    days::{day01::Day01, day02::Day02, day03::Day03, day04::Day04, day05::Day05},
    solution::run,
};

mod days;
mod solution;

fn main() {
    run::<Day01>(1, &fs::read_to_string("inputs/day01.txt").unwrap());
    run::<Day02>(2, &fs::read_to_string("inputs/day02.txt").unwrap());
    run::<Day03>(3, &fs::read_to_string("inputs/day03.txt").unwrap());
    run::<Day04>(4, &fs::read_to_string("inputs/day04.txt").unwrap());
    run::<Day05>(5, &fs::read_to_string("inputs/day05.txt").unwrap());
}
