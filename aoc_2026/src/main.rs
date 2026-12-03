use std::fs;

use crate::{days::day01::Day01, solution::run};

mod days;
mod solution;

fn main() {
    run::<Day01>(1, &fs::read_to_string("inputs/day01.txt").unwrap());
}
