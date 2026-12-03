use crate::solution::Solution;

pub struct Day01;

impl Solution for Day01 {
    type Parsed = Vec<i64>;

    fn parse(input: &str) -> Self::Parsed {
        input.split('\n')
        todo!()
    }

    fn part1(parsed: &Self::Parsed) -> String {
        todo!()
    }

    fn part2(parsed: &Self::Parsed) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn part1_example() {
        assert_eq!(Day01::part1(&Day01::parse(EXAMPLE)), "186276");
    }
}
