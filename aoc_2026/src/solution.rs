use std::time::Instant;

pub trait Solution {
    type Parsed;
    fn parse(input: &str) -> Self::Parsed;
    fn part1(parsed: &Self::Parsed) -> String;
    fn part2(parsed: &Self::Parsed) -> String;
}

pub fn run<S: Solution>(day: u8, input: &str) {
    let t = Instant::now();
    let parsed = S::parse(input);
    let parse_t = t.elapsed();

    let t = Instant::now();
    let a1 = S::part1(&parsed);
    let p1_t = t.elapsed();

    let t = Instant::now();
    let a2 = S::part2(&parsed);
    let p2_t = t.elapsed();

    println!("Day {day:02}");
    println!("\tparse: {parse_t:?}");
    println!("\tpart1: {a1}\t({p1_t:?})");
    println!("\tpart2: {a2}\t({p2_t:?})");
}
