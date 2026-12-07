use std::time::Instant;

pub trait Solution {
    type Parsed;
    fn parse(input: &str) -> Self::Parsed;
    fn part1(parsed: &Self::Parsed) -> String;
    fn part2(parsed: &Self::Parsed) -> String;
}

pub fn run<S: Solution>(day: u8, input: &str) {
    let total = Instant::now();
    let t = Instant::now();
    let parsed = S::parse(input);
    let parse_t = t.elapsed();

    let t = Instant::now();
    let a1 = S::part1(&parsed);
    let p1_t = t.elapsed();

    let t = Instant::now();
    let a2 = S::part2(&parsed);
    let p2_t = t.elapsed();

    let total = total.elapsed();

    println!("Day {day:02}");
    println!("  {:<7}{:<10} {:>10?}", "total", " ", total);
    println!("  {:<7}{:<10} {:>10?}", "parse", " ", parse_t);
    println!("  {:<7}{:<10} {:>10?}", "part1", a1, p1_t);
    println!("  {:<7}{:<10} {:>10?}", "part2", a2, p2_t);
}
